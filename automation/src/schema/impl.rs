use super::*;

/// Conversion and center-point helpers for `AiRect`.
impl AiRect {
    /// Converts a core `Rect` into a serializable `AiRect`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Core layout rectangle.
    ///
    /// # Returns
    ///
    /// - `Self` - Serializable rectangle.
    #[must_use]
    pub fn from_rect(rect: Rect) -> Self {
        Self::new(
            rect.get_x(),
            rect.get_y(),
            rect.get_width(),
            rect.get_height(),
        )
    }

    /// Computes the logical center point `(x + width / 2, y + height / 2)` of this rectangle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Rectangle reference.
    ///
    /// # Returns
    ///
    /// - `Point` - Center point in logical pixels.
    #[must_use]
    pub fn center(&self) -> Point {
        Point::new(
            self.get_x() + self.get_width() * 0.5,
            self.get_y() + self.get_height() * 0.5,
        )
    }

    /// Returns the right edge coordinate `x + width`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Rectangle reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Right edge coordinate.
    #[must_use]
    pub fn right(&self) -> f32 {
        self.get_x() + self.get_width()
    }

    /// Returns the bottom edge coordinate `y + height`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Rectangle reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Bottom edge coordinate.
    #[must_use]
    pub fn bottom(&self) -> f32 {
        self.get_y() + self.get_height()
    }
}

/// Optional text/value/placeholder/identity accessors and flattening helpers for `AiLayoutNode`.
impl AiLayoutNode {
    /// Returns the static text content if this node is a `Text` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Text slice when present.
    #[must_use]
    pub fn text_value(&self) -> Option<&str> {
        let Self { text, .. } = self;
        text.as_deref()
    }

    /// Returns the placeholder text if this node is an `Input` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Placeholder slice when present.
    #[must_use]
    pub fn placeholder_value(&self) -> Option<&str> {
        let Self { placeholder, .. } = self;
        placeholder.as_deref()
    }

    /// Returns the current input value if this node is an `Input` node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Input value slice when present.
    #[must_use]
    pub fn input_value(&self) -> Option<&str> {
        let Self { value, .. } = self;
        value.as_deref()
    }

    /// Returns the explicit accessibility label when set on this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Accessibility label slice when present.
    #[must_use]
    pub fn a11y_label_value(&self) -> Option<&str> {
        let Self { a11y_label, .. } = self;
        a11y_label.as_deref()
    }

    /// Returns the explicit accessibility hint when set on this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Accessibility hint slice when present.
    #[must_use]
    pub fn a11y_hint_value(&self) -> Option<&str> {
        let Self { a11y_hint, .. } = self;
        a11y_hint.as_deref()
    }

    /// Returns the resolved arena-independent `stable_key` if available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Stable semantic key slice when present.
    #[must_use]
    pub fn stable_key_value(&self) -> Option<&str> {
        let Self { stable_key, .. } = self;
        stable_key.as_deref()
    }

    /// Returns the author-declared `test_id` if available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Author test identifier slice when present.
    #[must_use]
    pub fn test_id_value(&self) -> Option<&str> {
        let Self { test_id, .. } = self;
        test_id.as_deref()
    }

    /// Returns the author or framework `component_key` if available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Component identifier slice when present.
    #[must_use]
    pub fn component_key_value(&self) -> Option<&str> {
        let Self { component_key, .. } = self;
        component_key.as_deref()
    }

    /// Returns the stable business `row_key` if available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Business row key slice when present.
    #[must_use]
    pub fn row_key_value(&self) -> Option<&str> {
        let Self { row_key, .. } = self;
        row_key.as_deref()
    }

    /// Returns the optional dev-only `file:line` source location if attached.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Source location slice when present.
    #[must_use]
    pub fn source_location_value(&self) -> Option<&str> {
        let Self {
            source_location, ..
        } = self;
        source_location.as_deref()
    }

    /// Returns the effective ancestor clip intersection rectangle if clipped.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<AiRect>` - Effective clip rectangle when present.
    #[must_use]
    pub fn clip_bounds_value(&self) -> Option<AiRect> {
        let Self { clip_bounds, .. } = self;
        *clip_bounds
    }

    /// Returns virtualized list metrics when this node hosts virtualized rows.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Inspected layout node reference.
    ///
    /// # Returns
    ///
    /// - `Option<AiVirtualListMeta>` - Virtual scroll metadata when configured.
    #[must_use]
    pub fn virtual_list_value(&self) -> Option<AiVirtualListMeta> {
        let Self { virtual_list, .. } = self;
        *virtual_list
    }

    /// Returns measured text layout metrics when present on this node.
    ///
    /// # Returns
    ///
    /// - `Option<AiTextMetricsSummary>` - Measured text metrics summary.
    #[must_use]
    pub fn text_metrics_value(&self) -> Option<AiTextMetricsSummary> {
        let Self { text_metrics, .. } = self;
        *text_metrics
    }

    /// Returns caret, selection, and IME preedit diagnostics when present on this node.
    ///
    /// # Returns
    ///
    /// - `Option<&AiCaretSelectionSummary>` - Caret and selection summary reference.
    #[must_use]
    pub fn caret_selection_value(&self) -> Option<&AiCaretSelectionSummary> {
        let Self {
            caret_selection, ..
        } = self;
        caret_selection.as_ref()
    }

    /// Returns focus ring geometry when configured on this node.
    ///
    /// # Returns
    ///
    /// - `Option<&AiFocusRingSummary>` - Focus ring summary reference.
    #[must_use]
    pub fn focus_ring_value(&self) -> Option<&AiFocusRingSummary> {
        let Self { focus_ring, .. } = self;
        focus_ring.as_ref()
    }

    /// Collects all visible nodes matching `selector` in pre-order traversal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Root layout node.
    /// - `&UiSelector` - Semantic selector.
    ///
    /// # Returns
    ///
    /// - `Vec<AiLayoutNode>` - Matching inspected nodes (honoring `UiSelector::Nth`).
    #[must_use]
    pub fn find_matches(&self, selector: &UiSelector) -> Vec<AiLayoutNode> {
        let mut all: Vec<AiLayoutNode> = Vec::new();
        self.collect_matches(selector, &mut all);
        if let UiSelector::Nth { index, .. } = selector {
            return all.into_iter().nth(*index).into_iter().collect();
        }
        all
    }

    /// Recursively collects nodes matching `selector` into `out`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Current layout node.
    /// - `&UiSelector` - Semantic selector.
    /// - `&mut Vec<AiLayoutNode>` - Output match accumulator.
    fn collect_matches(&self, selector: &UiSelector, out: &mut Vec<AiLayoutNode>) {
        if self.get_visible() && selector.matches_node(self) {
            out.push(self.clone());
        }
        for child in self.get_children().iter() {
            child.collect_matches(selector, out);
        }
    }
}

/// Optional telemetry accessors for `AiWindowInfo`.
impl AiWindowInfo {
    /// Returns the active application route string if registered via `AiAppHooks`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Window info reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active route string slice.
    #[must_use]
    pub fn active_route_value(&self) -> Option<&str> {
        let Self { active_route, .. } = self;
        active_route.as_deref()
    }

    /// Returns the active design scheme label if registered via `AiAppHooks`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Window info reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Active scheme name slice.
    #[must_use]
    pub fn active_scheme_value(&self) -> Option<&str> {
        let Self { active_scheme, .. } = self;
        active_scheme.as_deref()
    }
}

/// Optional layout tree and game telemetry accessors for `AiRuntimeSnapshot`.
impl AiRuntimeSnapshot {
    /// Returns a reference to the root `AiLayoutNode` when `include_layout_tree` was requested.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime snapshot reference.
    ///
    /// # Returns
    ///
    /// - `Option<&AiLayoutNode>` - Root layout node reference.
    #[must_use]
    pub fn root_layout_node(&self) -> Option<&AiLayoutNode> {
        let Self { layout_tree, .. } = self;
        layout_tree.as_ref()
    }

    /// Returns a reference to structured 3D/2D game telemetry JSON when reported by `AiAppHooks`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime snapshot reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Value>` - Game telemetry payload reference.
    #[must_use]
    pub fn game_stats_value(&self) -> Option<&Value> {
        let Self { game_stats, .. } = self;
        game_stats.as_ref()
    }
}

/// Optional RGBA FNV-1a digest accessor for `AiSameFrameCapture`.
impl AiSameFrameCapture {
    /// Returns the deterministic FNV-1a RGBA framebuffer hash if captured on this frame boundary.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Same-frame capture reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Framebuffer RGBA FNV-1a digest when available.
    #[must_use]
    pub fn rgba_fnv1a_value(&self) -> Option<u64> {
        let Self { rgba_fnv1a, .. } = self;
        *rgba_fnv1a
    }
}

/// Optional field accessors for `AiRedactedRegion`.
impl AiRedactedRegion {
    /// Returns the optional stable semantic key of the redacted node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Redacted region reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Stable key slice when present.
    #[must_use]
    pub fn stable_key_value(&self) -> Option<&str> {
        let Self { stable_key, .. } = self;
        stable_key.as_deref()
    }

    /// Returns the optional author `test_id` of the redacted node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Redacted region reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Test identifier slice when present.
    #[must_use]
    pub fn test_id_value(&self) -> Option<&str> {
        let Self { test_id, .. } = self;
        test_id.as_deref()
    }
}

/// Optional field accessors for `AiLogicalNode`.
impl AiLogicalNode {
    /// Returns the optional parent arena index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Logical node reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Parent index when attached.
    #[must_use]
    pub fn parent_index_value(&self) -> Option<u32> {
        let Self { parent_index, .. } = self;
        *parent_index
    }

    /// Returns the optional resolved `test_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Logical node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Test ID slice when present.
    #[must_use]
    pub fn test_id_value(&self) -> Option<&str> {
        let Self { test_id, .. } = self;
        test_id.as_deref()
    }

    /// Returns the optional `component_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Logical node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Component key slice when present.
    #[must_use]
    pub fn component_key_value(&self) -> Option<&str> {
        let Self { component_key, .. } = self;
        component_key.as_deref()
    }

    /// Returns the optional business `row_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Logical node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Row key slice when present.
    #[must_use]
    pub fn row_key_value(&self) -> Option<&str> {
        let Self { row_key, .. } = self;
        row_key.as_deref()
    }

    /// Returns the optional dev source `file:line` location.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Logical node reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Source location slice when present.
    #[must_use]
    pub fn source_location_value(&self) -> Option<&str> {
        let Self {
            source_location, ..
        } = self;
        source_location.as_deref()
    }
}

/// Optional field accessors for `AiPaintNode`.
impl AiPaintNode {
    /// Returns the effective clip bounds if clipped.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Paint node reference.
    ///
    /// # Returns
    ///
    /// - `Option<AiRect>` - Clip bounds when present.
    #[must_use]
    pub fn clip_bounds_value(&self) -> Option<AiRect> {
        let Self { clip_bounds, .. } = self;
        *clip_bounds
    }
}

/// Optional root payload accessor for `AiSubtreeResult`.
impl AiSubtreeResult {
    /// Returns the optional projected subtree root JSON value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Subtree result reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Value>` - Projected root JSON when a subtree root matched.
    #[must_use]
    pub fn root_value(&self) -> Option<&Value> {
        let Self { root, .. } = self;
        root.as_ref()
    }
}

/// Optional field accessors for `AiCaretSelectionSummary`.
impl AiCaretSelectionSummary {
    /// Returns the logical caret bounding rectangle when measurable.
    ///
    /// # Returns
    ///
    /// - `Option<AiRect>` - Caret bounding rectangle.
    #[must_use]
    pub fn caret_bounds_value(&self) -> Option<AiRect> {
        let Self { caret_bounds, .. } = self;
        *caret_bounds
    }

    /// Returns the active selection character range `(start, end)` when non-empty.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, usize)>` - Half-open selection character span.
    #[must_use]
    pub fn selection_char_range(&self) -> Option<(usize, usize)> {
        let Self {
            selection_start_char,
            selection_end_char,
            ..
        } = self;
        match (*selection_start_char, *selection_end_char) {
            (Some(start_idx), Some(end_idx)) => Some((start_idx, end_idx)),
            _ => None,
        }
    }

    /// Returns the active IME composition preedit text when non-empty.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Preedit text slice (redacted for sensitive inputs).
    #[must_use]
    pub fn preedit_text_value(&self) -> Option<&str> {
        let Self { preedit_text, .. } = self;
        preedit_text.as_deref()
    }
}

/// Optional bounds accessor for `AiDamageSummary`.
impl AiDamageSummary {
    /// Returns the aggregate logical damage bounding rectangle when present.
    ///
    /// # Returns
    ///
    /// - `Option<AiRect>` - Aggregate logical damage bounds.
    #[must_use]
    pub fn bounds_value(&self) -> Option<AiRect> {
        let Self { bounds, .. } = self;
        *bounds
    }
}

/// Optional fault accessor for `AiErrorBoundarySummary`.
impl AiErrorBoundarySummary {
    /// Returns the most recent intercepted fault record when present.
    ///
    /// # Returns
    ///
    /// - `Option<&AiErrorBoundaryFaultSummary>` - Latest fault summary reference.
    #[must_use]
    pub fn last_fault_value(&self) -> Option<&AiErrorBoundaryFaultSummary> {
        let Self { last_fault, .. } = self;
        last_fault.as_ref()
    }
}

/// Optional metadata accessors for `AiHitTestCandidate`.
impl AiHitTestCandidate {
    /// Returns the candidate `test_id` when present.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Test identifier slice.
    #[must_use]
    pub fn test_id_value(&self) -> Option<&str> {
        let Self { test_id, .. } = self;
        test_id.as_deref()
    }

    /// Returns the redacted candidate label preview when present.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Label preview slice.
    #[must_use]
    pub fn label_value(&self) -> Option<&str> {
        let Self { label, .. } = self;
        label.as_deref()
    }

    /// Returns the effective ancestor clip rectangle when clipped.
    ///
    /// # Returns
    ///
    /// - `Option<AiRect>` - Effective clip rectangle.
    #[must_use]
    pub fn clip_bounds_value(&self) -> Option<AiRect> {
        let Self { clip_bounds, .. } = self;
        *clip_bounds
    }
}

/// Optional target accessors for `AiHitTestExplanation`.
impl AiHitTestExplanation {
    /// Returns the optional target selector evaluated against the hit test.
    ///
    /// # Returns
    ///
    /// - `Option<&UiSelector>` - Target selector reference.
    #[must_use]
    pub fn target_selector_value(&self) -> Option<&UiSelector> {
        let Self {
            target_selector, ..
        } = self;
        target_selector.as_ref()
    }

    /// Returns the resolved target node arena index when matched.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Target node index.
    #[must_use]
    pub fn target_node_index_value(&self) -> Option<u32> {
        let Self {
            target_node_index, ..
        } = self;
        *target_node_index
    }
}

/// Optional nested section accessors for `AiDebugDiagnostics`.
impl AiDebugDiagnostics {
    /// Returns the active focus ring summary when configured on the focused node.
    ///
    /// # Returns
    ///
    /// - `Option<&AiFocusRingSummary>` - Focus ring summary reference.
    #[must_use]
    pub fn focus_ring_value(&self) -> Option<&AiFocusRingSummary> {
        let Self { focus_ring, .. } = self;
        focus_ring.as_ref()
    }

    /// Returns the full layout tree when requested with `include_layout_tree == true`.
    ///
    /// # Returns
    ///
    /// - `Option<&AiLayoutNode>` - Root layout node reference.
    #[must_use]
    pub fn layout_tree_value(&self) -> Option<&AiLayoutNode> {
        let Self { layout_tree, .. } = self;
        layout_tree.as_ref()
    }

    /// Returns the inline hit-test explanation when coordinates were provided.
    ///
    /// # Returns
    ///
    /// - `Option<&AiHitTestExplanation>` - Hit-test explanation reference.
    #[must_use]
    pub fn hit_test_value(&self) -> Option<&AiHitTestExplanation> {
        let Self { hit_test, .. } = self;
        hit_test.as_ref()
    }
}

/// Optional path accessor for `AiScreenshotCaptureResult`.
impl AiScreenshotCaptureResult {
    /// Returns the written diagnostic screenshot path when captured.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Filesystem path slice.
    #[must_use]
    pub fn path_value(&self) -> Option<&str> {
        let Self { path, .. } = self;
        path.as_deref()
    }
}

/// Optional field accessors and readiness helpers for `AiActionabilityReport`.
impl AiActionabilityReport {
    /// Returns `true` when the target passed uniqueness, visibility, enabled, and hit-test checks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Actionability report reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Overall actionable readiness flag.
    #[must_use]
    pub fn is_actionable(&self) -> bool {
        self.get_unique()
            && self.get_visible()
            && self.get_enabled()
            && self.get_hit_test_passed()
            && !self.get_occluded()
    }

    /// Returns the optional target node arena index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Actionability report reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Target arena index when uniquely resolved.
    #[must_use]
    pub fn target_node_index_value(&self) -> Option<u32> {
        let Self {
            target_node_index, ..
        } = self;
        *target_node_index
    }

    /// Returns the optional actual topmost hit node arena index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Actionability report reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Hit node arena index.
    #[must_use]
    pub fn hit_node_index_value(&self) -> Option<u32> {
        let Self { hit_node_index, .. } = self;
        *hit_node_index
    }

    /// Returns the optional `test_id` of the hit/occluding node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Actionability report reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Hit node test identifier slice.
    #[must_use]
    pub fn hit_test_id_value(&self) -> Option<&str> {
        let Self { hit_test_id, .. } = self;
        hit_test_id.as_deref()
    }
}

/// Optional field accessors for `AiHitTestResult`.
impl AiHitTestResult {
    /// Returns the optional hit node arena index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hit test result reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Hit node index when present.
    #[must_use]
    pub fn hit_node_index_value(&self) -> Option<u32> {
        let Self { hit_node_index, .. } = self;
        *hit_node_index
    }

    /// Returns the optional hit node role string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hit test result reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Role slice when present.
    #[must_use]
    pub fn hit_role_value(&self) -> Option<&str> {
        let Self { hit_role, .. } = self;
        hit_role.as_deref()
    }

    /// Returns the optional redacted hit node text or input value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hit test result reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Text slice when present.
    #[must_use]
    pub fn hit_text_value(&self) -> Option<&str> {
        let Self { hit_text, .. } = self;
        hit_text.as_deref()
    }
}

/// Stateful incremental revision delta computation for `AiDeltaTracker`.
impl AiDeltaTracker {
    /// Computes an incremental delta since `since_revision` against the live scene, updating the cached baseline digest map.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable delta tracker.
    /// - `&App` - Active application runtime.
    /// - `u64` - Caller baseline scene revision.
    /// - `&[String]` - Optional field projection whitelist applied to added and updated nodes.
    ///
    /// # Returns
    ///
    /// - `AiRevisionDelta` - Incremental delta (`requires_full_snapshot == true` if baseline revision was unknown or mismatched).
    pub fn diff(&mut self, app: &App, since_revision: u64, fields: &[String]) -> AiRevisionDelta {
        let frame_id: u64 = app.get_renderer().get_last_stats().get_frame_index();
        let current_rev: u64 = app
            .get_scene()
            .with_read(SceneTree::get_revision, app.get_last_rendered_revision());
        if since_revision == current_rev
            && current_rev > 0
            && self.get_last_revision() == current_rev
        {
            return AiRevisionDelta::new(
                since_revision,
                current_rev,
                frame_id,
                false,
                Vec::new(),
                Vec::new(),
                Vec::new(),
            );
        }
        let baseline_matches: bool =
            since_revision > 0 && self.get_last_revision() == since_revision;
        let current_nodes: HashMap<u32, (AiNodeDigest, AiLayoutNode)> =
            AiSchemaProtocol::collect_flat_node_digests(app);
        if !baseline_matches {
            let mut next_digests: HashMap<u32, AiNodeDigest> =
                HashMap::with_capacity(current_nodes.len());
            for (idx, (digest, _)) in current_nodes.into_iter() {
                let _: Option<AiNodeDigest> = next_digests.insert(idx, digest);
            }
            self.set_last_revision(current_rev);
            self.set_digests(next_digests);
            return AiRevisionDelta::new(
                since_revision,
                current_rev,
                frame_id,
                true,
                Vec::new(),
                Vec::new(),
                Vec::new(),
            );
        }
        let mut added: Vec<Value> = Vec::new();
        let mut updated: Vec<Value> = Vec::new();
        let mut removed: Vec<u32> = Vec::new();
        let mut next_digests: HashMap<u32, AiNodeDigest> =
            HashMap::with_capacity(current_nodes.len());
        for old_idx in self.get_digests().keys().copied() {
            if !current_nodes.contains_key(&old_idx) {
                removed.push(old_idx);
            }
        }
        removed.sort_unstable();
        let mut sorted_ids: Vec<u32> = current_nodes.keys().copied().collect();
        sorted_ids.sort_unstable();
        for idx in sorted_ids.into_iter() {
            if let Some((digest, node)) = current_nodes.get(&idx) {
                match self.get_digests().get(&idx) {
                    None => {
                        added.push(AiSchemaProtocol::project_node_value(node, fields, false));
                    }
                    Some(prev) if prev != digest => {
                        updated.push(AiSchemaProtocol::project_node_value(node, fields, false));
                    }
                    Some(_) => {}
                }
                let _: Option<AiNodeDigest> = next_digests.insert(idx, digest.clone());
            }
        }
        self.set_last_revision(current_rev);
        self.set_digests(next_digests);
        AiRevisionDelta::new(
            since_revision,
            current_rev,
            frame_id,
            false,
            added,
            updated,
            removed,
        )
    }
}

/// Stable short-reference allocation and semantic `~/+/-` diff rendering for `AiCompactTracker`.
impl AiCompactTracker {
    /// Packs a `(node_index, generation)` arena identifier into a collision-free `u64` key.
    ///
    /// # Arguments
    ///
    /// - `u32` - Retained scene node arena index.
    /// - `u32` - Retained scene node generation.
    ///
    /// # Returns
    ///
    /// - `u64` - Packed generational node identifier.
    #[must_use]
    const fn pack_node_key(node_index: u32, generation: u32) -> u64 {
        ((node_index as u64) << 32) | (generation as u64)
    }

    /// Normalizes a label or value snippet to a single escaped, char-bounded line.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw redacted node text or input value.
    ///
    /// # Returns
    ///
    /// - `String` - Single-line escaped snippet truncated at `COMPACT_TEXT_MAX_CHARS`.
    #[must_use]
    fn sanitize_inline(raw: &str) -> String {
        let trimmed: &str = raw.trim();
        let mut out: String = String::with_capacity(trimmed.len().min(COMPACT_TEXT_MAX_CHARS));
        for (count, ch) in trimmed.chars().enumerate() {
            if count >= COMPACT_TEXT_MAX_CHARS {
                out.push_str(COMPACT_TRUNCATE_ELLIPSIS);
                break;
            }
            match ch {
                '\n' | '\r' | '\t' => out.push(' '),
                '\\' | '"' => {
                    out.push('\\');
                    out.push(ch);
                }
                _ => out.push(ch),
            }
        }
        out
    }

    /// Returns `true` when `node` carries semantic or interactive state worth emitting in compact mode.
    ///
    /// # Arguments
    ///
    /// - `&AiLayoutNode` - Candidate visible layout node.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `node` should be emitted rather than collapsed as a transparent wrapper.
    #[must_use]
    fn is_significant(node: &AiLayoutNode) -> bool {
        let role: &str = node.get_role().as_str();
        node.get_interactive()
            || node.get_focused()
            || node.get_disabled()
            || node.get_redacted()
            || node.get_max_scroll_x() > 0.0
            || node.get_max_scroll_y() > 0.0
            || node.test_id_value().is_some()
            || node.text_value().is_some()
            || node.input_value().is_some()
            || node.a11y_label_value().is_some()
            || node.placeholder_value().is_some()
            || (role != ROLE_CONTAINER
                && role != A11Y_ROLE_GROUP
                && role != A11Y_ROLE_REGION
                && !role.is_empty())
    }

    /// Formats a single unindented compact summary line for `node`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Assigned stable short reference identifier (`e1..`).
    /// - `&AiLayoutNode` - Visible significant layout node.
    ///
    /// # Returns
    ///
    /// - `String` - Single-line redacted node summary.
    #[must_use]
    fn format_node_line(ref_id: &str, node: &AiLayoutNode) -> String {
        let mut line: String = format!("{ref_id} {}", node.get_role().to_ascii_lowercase());
        let label: Option<&str> = node
            .a11y_label_value()
            .filter(|text: &&str| !text.trim().is_empty())
            .or_else(|| {
                node.text_value()
                    .filter(|text: &&str| !text.trim().is_empty())
            });
        if let Some(raw_label) = label {
            line.push_str(&format!(" \"{}\"", Self::sanitize_inline(raw_label)));
        }
        if let Some(tid) = node
            .test_id_value()
            .filter(|text: &&str| !text.trim().is_empty())
        {
            line.push_str(&format!(" #{tid}"));
        }
        let mut flags: Vec<String> = Vec::new();
        if let Some(val) = node.input_value().filter(|text: &&str| !text.is_empty()) {
            flags.push(format!("val=\"{}\"", Self::sanitize_inline(val)));
        }
        if let Some(ph) = node
            .placeholder_value()
            .filter(|text: &&str| !text.is_empty())
        {
            flags.push(format!("ph=\"{}\"", Self::sanitize_inline(ph)));
        }
        if node.get_disabled() {
            flags.push(COMPACT_STATE_DISABLED.to_string());
        }
        if node.get_focused() {
            flags.push(COMPACT_STATE_FOCUSED.to_string());
        }
        if node.get_hovered() {
            flags.push(COMPACT_STATE_HOVERED.to_string());
        }
        if node.get_pressed() {
            flags.push(COMPACT_STATE_PRESSED.to_string());
        }
        if node.get_redacted() {
            flags.push(COMPACT_STATE_REDACTED.to_string());
        }
        if node.get_max_scroll_x() > 0.0 || node.get_max_scroll_y() > 0.0 {
            flags.push(format!(
                "scroll={},{}",
                node.get_scroll_x().round() as i32,
                node.get_scroll_y().round() as i32
            ));
        }
        if !flags.is_empty() {
            line.push_str(&format!(" [{}]", flags.join(", ")));
        }
        line
    }

    /// Recursively flattens `node` into compact entries while preserving stable `e1..` references.
    ///
    /// # Arguments
    ///
    /// - `&AiLayoutNode` - Current layout tree node.
    /// - `usize` - Logical indentation depth of emitted entries.
    /// - `&HashMap<u64, String>` - Prior key-to-ref table for retaining stable IDs.
    /// - `&mut u64` - Monotonic reference counter for newly encountered nodes.
    /// - `&mut AiCompactBuildBuf` - Rebuilt reference tables and output entry list.
    fn collect_entries(
        node: &AiLayoutNode,
        depth: usize,
        prev_map: &HashMap<u64, String>,
        next_ref: &mut u64,
        buf: &mut AiCompactBuildBuf,
    ) {
        if !node.get_visible() {
            return;
        }
        let child_depth: usize = if Self::is_significant(node) {
            let idx: u32 = node.get_node_index();
            let gen_id: u32 = node.get_generation();
            let key: u64 = Self::pack_node_key(idx, gen_id);
            let ref_id: String = match prev_map.get(&key) {
                Some(existing) => existing.clone(),
                None => {
                    *next_ref = next_ref.saturating_add(1);
                    format!("e{}", *next_ref)
                }
            };
            let line: String = Self::format_node_line(&ref_id, node);
            let _: Option<String> = buf.key_to_ref.insert(key, ref_id.clone());
            let _: Option<(u32, u32)> = buf.ref_to_key.insert(ref_id.clone(), (idx, gen_id));
            buf.entries
                .push(AiCompactNode::new(ref_id, idx, gen_id, depth, line));
            depth + 1
        } else {
            depth
        };
        for child in node.get_children().iter() {
            Self::collect_entries(child, child_depth, prev_map, next_ref, buf);
        }
    }

    /// Rebuilds compact entries and active reference maps from `snapshot`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable compact tracker.
    /// - `&AiRuntimeSnapshot` - Source runtime snapshot containing optional `layout_tree`.
    ///
    /// # Returns
    ///
    /// - `Vec<AiCompactNode>` - Flattened compact entries in pre-order.
    #[must_use]
    fn build_entries(&mut self, snapshot: &AiRuntimeSnapshot) -> Vec<AiCompactNode> {
        let Self {
            next_ref,
            key_to_ref,
            ref_to_key,
            ..
        } = self;
        let mut buf: AiCompactBuildBuf = AiCompactBuildBuf::default();
        if let Some(root) = snapshot.root_layout_node() {
            Self::collect_entries(root, 0, key_to_ref, next_ref, &mut buf);
        }
        *key_to_ref = buf.key_to_ref;
        *ref_to_key = buf.ref_to_key;
        buf.entries
    }

    /// Inserts `(seq, entries)` into the bounded FIFO history ring, replacing duplicate tail sequences.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable compact tracker.
    /// - `u64` - Sequence or scene revision identifier.
    /// - `Vec<AiCompactNode>` - Untruncated compact entries captured at `seq`.
    fn commit_history(&mut self, seq: u64, entries: Vec<AiCompactNode>) {
        let Self { history, .. } = self;
        if let Some((last_seq, last_entries)) = history.back_mut()
            && *last_seq == seq
        {
            *last_entries = entries;
            return;
        }
        history.push_back((seq, entries));
        while history.len() > COMPACT_HISTORY_CAPACITY {
            let _: Option<(u64, Vec<AiCompactNode>)> = history.pop_front();
        }
    }

    /// Looks up a retained untruncated compact snapshot slice by sequence number.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Compact tracker reference.
    /// - `u64` - Sequence or scene revision identifier.
    ///
    /// # Returns
    ///
    /// - `Option<&[AiCompactNode]>` - Cached compact entries when still retained.
    #[must_use]
    fn find_history(&self, seq: u64) -> Option<&[AiCompactNode]> {
        let Self { history, .. } = self;
        history
            .iter()
            .rev()
            .find(|(item_seq, _): &&(u64, Vec<AiCompactNode>)| *item_seq == seq)
            .map(|(_, items): &(u64, Vec<AiCompactNode>)| items.as_slice())
    }

    /// Formats a full compact snapshot or `~/+/-` semantic diff from `current` and an optional `baseline`.
    ///
    /// # Arguments
    ///
    /// - `&AiRuntimeSnapshot` - Underlying runtime snapshot metadata.
    /// - `u64` - Current sequence or scene revision identifier.
    /// - `&[AiCompactNode]` - Untruncated current compact entries.
    /// - `Option<&[AiCompactNode]>` - Untruncated baseline compact entries when `diff_since_seq` hit history.
    /// - `(Option<u64>, usize, bool)` - `(diff_since_seq, max_nodes, include_refs)` rendering options.
    ///
    /// # Returns
    ///
    /// - `AiCompactSnapshot` - Rendered compact snapshot or semantic diff payload.
    #[must_use]
    fn render_entries(
        snapshot: &AiRuntimeSnapshot,
        seq: u64,
        current: &[AiCompactNode],
        baseline: Option<&[AiCompactNode]>,
        opts: (Option<u64>, usize, bool),
    ) -> AiCompactSnapshot {
        let (diff_since_seq, max_nodes, include_refs): (Option<u64>, usize, bool) = opts;
        let mut added_count: usize = 0;
        let mut changed_count: usize = 0;
        let mut removed_count: usize = 0;
        let (is_diff, requires_full_snapshot, base_seq, mut lines): (bool, bool, u64, Vec<String>) =
            if let (Some(req_seq), Some(prev)) = (diff_since_seq, baseline) {
                let mut prev_map: HashMap<&str, &AiCompactNode> =
                    HashMap::with_capacity(prev.len());
                for old in prev.iter() {
                    let _: Option<&AiCompactNode> = prev_map.insert(old.get_ref_id().as_str(), old);
                }
                let mut curr_refs: HashSet<&str> = HashSet::with_capacity(current.len());
                for cur in current.iter() {
                    let _: bool = curr_refs.insert(cur.get_ref_id().as_str());
                }
                let mut diff_lines: Vec<String> = Vec::new();
                for old in prev.iter() {
                    if !curr_refs.contains(old.get_ref_id().as_str()) {
                        removed_count += 1;
                        diff_lines.push(format!("- {}", old.get_line()));
                    }
                }
                for cur in current.iter() {
                    let indent: String = "  ".repeat(cur.get_depth());
                    match prev_map.get(cur.get_ref_id().as_str()) {
                        None => {
                            added_count += 1;
                            diff_lines.push(format!("+ {indent}{}", cur.get_line()));
                        }
                        Some(old)
                            if old.get_depth() != cur.get_depth()
                                || old.get_line() != cur.get_line() =>
                        {
                            changed_count += 1;
                            diff_lines.push(format!("~ {indent}{}", cur.get_line()));
                        }
                        Some(_) => {}
                    }
                }
                (true, false, req_seq, diff_lines)
            } else {
                let mut full_lines: Vec<String> = Vec::with_capacity(current.len());
                for cur in current.iter() {
                    let indent: String = "  ".repeat(cur.get_depth());
                    full_lines.push(format!("{indent}{}", cur.get_line()));
                }
                (
                    false,
                    diff_since_seq.is_some(),
                    diff_since_seq.unwrap_or(0),
                    full_lines,
                )
            };
        let total_lines: usize = lines.len();
        let (truncated, remaining_count): (bool, usize) =
            if max_nodes > 0 && total_lines > max_nodes {
                lines.truncate(max_nodes);
                (true, total_lines - max_nodes)
            } else {
                (false, 0)
            };
        let nodes: Vec<AiCompactNode> = if include_refs {
            current.to_vec()
        } else {
            Vec::new()
        };
        AiCompactSnapshot {
            seq,
            base_seq,
            frame_id: snapshot.get_frame_id(),
            scene_revision: snapshot.get_scene_revision(),
            is_diff,
            requires_full_snapshot,
            total_nodes: current.len(),
            truncated,
            remaining_count,
            added_count,
            changed_count,
            removed_count,
            dropped_since_last_read: 0,
            gap_detected: false,
            redacted_field_count: snapshot.get_redacted_field_count(),
            text: lines.join("\n"),
            nodes,
        }
    }

    /// Records `snapshot` at `seq`, updating active `e1..` references and retaining it in the bounded diff history.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable compact tracker.
    /// - `&AiRuntimeSnapshot` - Runtime snapshot containing optional `layout_tree`.
    /// - `u64` - Sequence or scene revision identifier.
    pub fn record_snapshot(&mut self, snapshot: &AiRuntimeSnapshot, seq: u64) {
        let entries: Vec<AiCompactNode> = self.build_entries(snapshot);
        self.commit_history(seq, entries);
    }

    /// Renders a previously recorded snapshot at `seq` in full or `~/+/-` diff mode against `diff_since_seq`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Compact tracker reference.
    /// - `&AiRuntimeSnapshot` - Runtime snapshot metadata paired with `seq`.
    /// - `u64` - Recorded sequence identifier to render.
    /// - `(Option<u64>, usize, bool)` - `(diff_since_seq, max_nodes, include_refs)` rendering options.
    ///
    /// # Returns
    ///
    /// - `AiCompactSnapshot` - Rendered compact snapshot or semantic diff.
    #[must_use]
    pub fn render_recorded(
        &self,
        snapshot: &AiRuntimeSnapshot,
        seq: u64,
        opts: (Option<u64>, usize, bool),
    ) -> AiCompactSnapshot {
        let current: &[AiCompactNode] = self.find_history(seq).unwrap_or(&[]);
        let baseline: Option<&[AiCompactNode]> = opts
            .0
            .filter(|req_seq: &u64| *req_seq > 0)
            .and_then(|req_seq: u64| self.find_history(req_seq));
        Self::render_entries(snapshot, seq, current, baseline, opts)
    }

    /// Captures `snapshot` at `seq`, diffs against `diff_since_seq` before evicting old history, and stores it.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable compact tracker.
    /// - `&AiRuntimeSnapshot` - Runtime snapshot containing optional `layout_tree`.
    /// - `u64` - Sequence or scene revision identifier.
    /// - `Option<u64>` - Optional prior sequence to diff against.
    /// - `usize` - Maximum emitted lines (`0` = unbounded).
    /// - `bool` - Whether to include structured `nodes` ref mappings.
    ///
    /// # Returns
    ///
    /// - `AiCompactSnapshot` - Rendered compact snapshot or semantic diff.
    #[must_use]
    pub fn capture(
        &mut self,
        snapshot: &AiRuntimeSnapshot,
        seq: u64,
        diff_since_seq: Option<u64>,
        max_nodes: usize,
        include_refs: bool,
    ) -> AiCompactSnapshot {
        let entries: Vec<AiCompactNode> = self.build_entries(snapshot);
        let baseline: Option<&[AiCompactNode]> = diff_since_seq
            .filter(|req_seq: &u64| *req_seq > 0)
            .and_then(|req_seq: u64| self.find_history(req_seq));
        let rendered: AiCompactSnapshot = Self::render_entries(
            snapshot,
            seq,
            &entries,
            baseline,
            (diff_since_seq, max_nodes, include_refs),
        );
        self.commit_history(seq, entries);
        rendered
    }

    /// Resolves an active short reference (`e1..`) back to its retained `(node_index, generation)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Compact tracker reference.
    /// - `&str` - Short reference identifier (e.g. `"e1"`).
    ///
    /// # Returns
    ///
    /// - `Option<(u32, u32)>` - Retained `(node_index, generation)` when `ref_id` is active.
    #[must_use]
    pub fn resolve_ref(&self, ref_id: &str) -> Option<(u32, u32)> {
        let Self { ref_to_key, .. } = self;
        ref_to_key.get(ref_id).copied()
    }
}

/// Fluent registration and invocation helpers for `AiAppHooks`.
impl AiAppHooks {
    /// Registers a getter returning the active application route string.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure returning current route string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_route<CallbackFn>(mut self, getter: CallbackFn) -> Self
    where
        CallbackFn: Fn() -> String + 'static,
    {
        let Self { route_getter, .. } = &mut self;
        *route_getter = Some(Rc::new(getter));
        self
    }

    /// Registers a getter returning the active design scheme name.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure returning active scheme name.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_scheme<CallbackFn>(mut self, getter: CallbackFn) -> Self
    where
        CallbackFn: Fn() -> String + 'static,
    {
        let Self { scheme_getter, .. } = &mut self;
        *scheme_getter = Some(Rc::new(getter));
        self
    }

    /// Registers a getter returning structured 3D/2D game engine telemetry JSON.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure returning structured JSON value.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_game_stats<CallbackFn>(mut self, getter: CallbackFn) -> Self
    where
        CallbackFn: Fn() -> Value + 'static,
    {
        let Self {
            game_stats_getter, ..
        } = &mut self;
        *game_stats_getter = Some(Rc::new(getter));
        self
    }

    /// Registers a navigation handler invoked by `AiAction::Navigate`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure accepting route string and returning `Result<(), String>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_navigate<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str) -> Result<(), String> + 'static,
    {
        let Self {
            navigate_handler, ..
        } = &mut self;
        *navigate_handler = Some(Rc::new(RefCell::new(handler)));
        self
    }

    /// Registers a theme switcher invoked by `AiAction::SetTheme`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure accepting `(Option<&str>, Option<&str>)` scheme and mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_set_theme<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: FnMut(Option<&str>, Option<&str>) -> Result<(), String> + 'static,
    {
        let Self { theme_handler, .. } = &mut self;
        *theme_handler = Some(Rc::new(RefCell::new(handler)));
        self
    }

    /// Registers a custom game engine command handler invoked by `AiAction::GameControl`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure accepting `(command, payload)` and returning `Result<Value, String>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_game_control<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str, &Value) -> Result<Value, String> + 'static,
    {
        let Self {
            game_control_handler,
            ..
        } = &mut self;
        *game_control_handler = Some(Rc::new(RefCell::new(handler)));
        self
    }

    /// Registers a unified configuration mutator invoked by `AiAction::SetConfig` and `AiAction::ApplyConfig`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure accepting `(key, value)` and returning `Result<Value, String>`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_set_config<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str, &Value) -> Result<Value, String> + 'static,
    {
        let Self { config_handler, .. } = &mut self;
        *config_handler = Some(Rc::new(RefCell::new(handler)));
        self
    }

    /// Registers a read-only configuration reader invoked by `AiSchemaRequest::GetConfig`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure accepting requested key slice (empty = all) and returning structured JSON.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_get_config<CallbackFn>(mut self, reader: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&[String]) -> Value + 'static,
    {
        let Self { config_reader, .. } = &mut self;
        *config_reader = Some(Rc::new(RefCell::new(reader)));
        self
    }

    /// Registers an OS-level idle CPU percentage sampler for live verification gates.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure returning `Some(cpu_percent)` when measurable.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_idle_cpu_percent<CallbackFn>(mut self, getter: CallbackFn) -> Self
    where
        CallbackFn: Fn() -> Option<f64> + 'static,
    {
        let Self {
            idle_cpu_getter, ..
        } = &mut self;
        *idle_cpu_getter = Some(Rc::new(getter));
        self
    }

    /// Registers an OS-level idle resident set size (RSS) sampler in bytes for live verification gates.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source hooks builder.
    /// - `CallbackFn` - Closure returning `Some(rss_bytes)` when measurable.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated hooks builder.
    #[must_use]
    pub fn on_idle_rss_bytes<CallbackFn>(mut self, getter: CallbackFn) -> Self
    where
        CallbackFn: Fn() -> Option<u64> + 'static,
    {
        let Self {
            idle_rss_getter, ..
        } = &mut self;
        *idle_rss_getter = Some(Rc::new(getter));
        self
    }

    /// Invokes the idle CPU percentage sampler if registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Measured idle CPU percentage when available.
    #[must_use]
    pub(crate) fn read_idle_cpu_percent(&self) -> Option<f64> {
        let Self {
            idle_cpu_getter, ..
        } = self;
        idle_cpu_getter
            .as_ref()
            .and_then(|getter: &AiIdleCpuGetter| getter())
    }

    /// Invokes the idle RSS byte sampler if registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Measured idle RSS in bytes when available.
    #[must_use]
    pub(crate) fn read_idle_rss_bytes(&self) -> Option<u64> {
        let Self {
            idle_rss_getter, ..
        } = self;
        idle_rss_getter
            .as_ref()
            .and_then(|getter: &AiIdleRssGetter| getter())
    }

    /// Invokes the route getter if registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Active route path when available.
    #[must_use]
    pub(crate) fn read_route(&self) -> Option<String> {
        let Self { route_getter, .. } = self;
        route_getter
            .as_ref()
            .map(|label_str: &Rc<dyn Fn() -> String>| label_str())
    }

    /// Invokes the scheme getter if registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Active design scheme name when available.
    #[must_use]
    pub(crate) fn read_scheme(&self) -> Option<String> {
        let Self { scheme_getter, .. } = self;
        scheme_getter
            .as_ref()
            .map(|label_str: &Rc<dyn Fn() -> String>| label_str())
    }

    /// Invokes the game telemetry getter if registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    ///
    /// # Returns
    ///
    /// - `Option<Value>` - Structured 3D/2D game stats JSON when available.
    #[must_use]
    pub(crate) fn read_game_stats(&self) -> Option<Value> {
        let Self {
            game_stats_getter, ..
        } = self;
        game_stats_getter
            .as_ref()
            .map(|factor_val: &Rc<dyn Fn() -> Value>| factor_val())
    }

    /// Executes the registered route navigation hook.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    /// - `&str` - Target route string.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Navigation status or error.
    pub(crate) fn invoke_navigate(&self, route: &str) -> Result<(), String> {
        let Self {
            navigate_handler, ..
        } = self;
        let Some(handler) = navigate_handler.as_ref() else {
            return Err(ERR_NO_NAVIGATE_HOOK.to_string());
        };
        handler
            .try_borrow_mut()
            .map_err(|err: BorrowMutError| err.to_string())?(route)
    }

    /// Executes the registered theme switching hook.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    /// - `Option<&str>` - Optional design scheme name.
    /// - `Option<&str>` - Optional theme mode label (`"Light"` / `"Dark"`).
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Theme switch status or error.
    pub(crate) fn invoke_set_theme(
        &self,
        scheme: Option<&str>,
        mode: Option<&str>,
    ) -> Result<(), String> {
        let Self { theme_handler, .. } = self;
        let Some(handler) = theme_handler.as_ref() else {
            return Err(ERR_NO_THEME_HOOK.to_string());
        };
        handler
            .try_borrow_mut()
            .map_err(|err: BorrowMutError| err.to_string())?(scheme, mode)
    }

    /// Executes the registered game control command hook.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    /// - `&str` - Command name.
    /// - `&Value` - Structured JSON payload.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Structured command result JSON or error.
    pub(crate) fn invoke_game_control(
        &self,
        command: &str,
        payload: &Value,
    ) -> Result<Value, String> {
        let Self {
            game_control_handler,
            ..
        } = self;
        let Some(handler) = game_control_handler.as_ref() else {
            return Err(ERR_NO_GAME_HOOK.to_string());
        };
        handler
            .try_borrow_mut()
            .map_err(|err: BorrowMutError| err.to_string())?(command, payload)
    }

    /// Executes the registered configuration mutator hook.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    /// - `&str` - Dot-separated configuration key.
    /// - `&Value` - Target JSON value.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Applied value confirmation or error.
    pub(crate) fn invoke_set_config(&self, key: &str, value: &Value) -> Result<Value, String> {
        let Self { config_handler, .. } = self;
        let Some(handler) = config_handler.as_ref() else {
            return Err(ERR_NO_CONFIG_HOOK.to_string());
        };
        handler
            .try_borrow_mut()
            .map_err(|err: BorrowMutError| err.to_string())?(key, value)
    }

    /// Returns `true` when a custom configuration mutator hook has been registered.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `on_set_config` was attached.
    #[must_use]
    pub(crate) fn has_config_handler(&self) -> bool {
        let Self { config_handler, .. } = self;
        config_handler.is_some()
    }

    /// Reads active host-application configuration entries via the registered reader hook.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hooks reference.
    /// - `&[String]` - Requested key filter (empty = all exposed keys).
    ///
    /// # Returns
    ///
    /// - `Option<Value>` - Host configuration JSON object if a reader hook is registered.
    #[must_use]
    pub(crate) fn read_config(&self, keys: &[String]) -> Option<Value> {
        let Self { config_reader, .. } = self;
        let reader: &AiConfigReader = config_reader.as_ref()?;
        let mut factor_val: AiConfigReaderGuard<'_> = reader.try_borrow_mut().ok()?;
        Some(factor_val(keys))
    }
}

/// Convenience response constructors for `AiSchemaResponse`.
impl AiSchemaResponse {
    /// Builds a successful `AiSchemaResponse` wrapping `data`.
    ///
    /// # Arguments
    ///
    /// - `Value` - Structured JSON payload.
    ///
    /// # Returns
    ///
    /// - `Self` - Success response envelope.
    #[must_use]
    pub fn success(data: Value) -> Self {
        Self::new(AI_SCHEMA_PROTOCOL_VERSION.to_string(), true, None, data)
    }

    /// Builds a successful AI Schema v2 `AiSchemaResponse` wrapping `data`.
    ///
    /// # Arguments
    ///
    /// - `Value` - Structured JSON payload.
    ///
    /// # Returns
    ///
    /// - `Self` - Success v2 response envelope.
    #[must_use]
    pub fn success_v2(data: Value) -> Self {
        Self::new(AI_SCHEMA_V2_PROTOCOL_VERSION.to_string(), true, None, data)
    }

    /// Builds a failed `AiSchemaResponse` carrying `message`.
    ///
    /// # Arguments
    ///
    /// - `String` - Error diagnostic message.
    ///
    /// # Returns
    ///
    /// - `Self` - Error response envelope.
    #[must_use]
    pub fn failure(message: String) -> Self {
        Self::new(
            AI_SCHEMA_PROTOCOL_VERSION.to_string(),
            false,
            Some(message),
            Value::Null,
        )
    }

    /// Builds a failed `AiSchemaResponse` carrying both a stable error `code` and diagnostic `message`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Stable machine-readable error code (e.g. `"BACKPRESSURE"`).
    /// - `String` - Human-readable diagnostic message.
    ///
    /// # Returns
    ///
    /// - `Self` - Structured error response envelope.
    #[must_use]
    pub fn failure_with_code(code: &str, message: String) -> Self {
        let mut resp: Self = Self::new(
            AI_SCHEMA_V2_PROTOCOL_VERSION.to_string(),
            false,
            Some(message),
            Value::Null,
        );
        resp.set_code(Some(code.to_string()));
        resp
    }

    /// Returns the optional error message when `ok` is `false`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Response reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Error message slice.
    #[must_use]
    pub fn error_message(&self) -> Option<&str> {
        let Self { error, .. } = self;
        error.as_deref()
    }

    /// Returns the optional machine-readable error code when present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Response reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Error code slice.
    #[must_use]
    pub fn code_value(&self) -> Option<&str> {
        let Self { code, .. } = self;
        code.as_deref()
    }
}

/// Runtime snapshot capture, direct scene query, privacy redaction, anomaly detection, and JSON-RPC request dispatch for `AiSchemaProtocol`.
impl AiSchemaProtocol {
    /// Formats a `Color` as an `#RRGGBBAA` hex string using a stack `[u8; 9]` buffer.
    ///
    /// # Arguments
    ///
    /// - `Color` - Source RGBA color.
    ///
    /// # Returns
    ///
    /// - `String` - Hex RGBA string.
    #[must_use]
    fn color_to_hex(color: Color) -> String {
        let red_val: u8 = color.get_red();
        let green_val: u8 = color.get_green();
        let blue_val: u8 = color.get_blue();
        let alpha_val: u8 = color.get_alpha();
        let buf: [u8; 9] = [
            ASCII_HASH_BYTE,
            HEX_LOWER_DIGITS[(red_val >> 4) as usize],
            HEX_LOWER_DIGITS[(red_val & 0x0f) as usize],
            HEX_LOWER_DIGITS[(green_val >> 4) as usize],
            HEX_LOWER_DIGITS[(green_val & 0x0f) as usize],
            HEX_LOWER_DIGITS[(blue_val >> 4) as usize],
            HEX_LOWER_DIGITS[(blue_val & 0x0f) as usize],
            HEX_LOWER_DIGITS[(alpha_val >> 4) as usize],
            HEX_LOWER_DIGITS[(alpha_val & 0x0f) as usize],
        ];
        from_utf8(&buf).unwrap_or_default().to_string()
    }

    /// Returns the static canonical label for a `FullRedrawReason`.
    ///
    /// # Arguments
    ///
    /// - `FullRedrawReason` - Full redraw promotion reason.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical reason label.
    #[must_use]
    fn full_redraw_reason_label(reason: FullRedrawReason) -> &'static str {
        match reason {
            FullRedrawReason::None => FULL_REDRAW_NONE,
            FullRedrawReason::FirstFrame => FULL_REDRAW_FIRST_FRAME,
            FullRedrawReason::Resize => FULL_REDRAW_RESIZE,
            FullRedrawReason::DpiChange => FULL_REDRAW_DPI_CHANGE,
            FullRedrawReason::LayoutFallback => FULL_REDRAW_LAYOUT_FALLBACK,
            FullRedrawReason::PortalBackdrop => FULL_REDRAW_PORTAL_BACKDROP,
            FullRedrawReason::DamageOverflow => FULL_REDRAW_DAMAGE_OVERFLOW,
            FullRedrawReason::Forced => FULL_REDRAW_FORCED,
        }
    }

    /// Returns the static canonical label for an `ErrorBoundaryState`.
    ///
    /// # Arguments
    ///
    /// - `ErrorBoundaryState` - Error boundary health state.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical state label.
    #[must_use]
    fn error_boundary_state_label(state: ErrorBoundaryState) -> &'static str {
        match state {
            ErrorBoundaryState::Healthy => ERROR_BOUNDARY_STATE_HEALTHY,
            ErrorBoundaryState::Degraded => ERROR_BOUNDARY_STATE_DEGRADED,
            ErrorBoundaryState::Tripped => ERROR_BOUNDARY_STATE_TRIPPED,
        }
    }

    /// Returns the static canonical label for a `FaultOrigin`.
    ///
    /// # Arguments
    ///
    /// - `FaultOrigin` - Intercepted panic execution origin.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical origin label.
    #[must_use]
    fn fault_origin_label(origin: FaultOrigin) -> &'static str {
        match origin {
            FaultOrigin::UserCallback => FAULT_ORIGIN_USER_CALLBACK,
            FaultOrigin::ReactiveEffect => FAULT_ORIGIN_REACTIVE_EFFECT,
            FaultOrigin::RenderHook => FAULT_ORIGIN_RENDER_HOOK,
            FaultOrigin::DispatcherTask => FAULT_ORIGIN_DISPATCHER_TASK,
            FaultOrigin::AssetLoader => FAULT_ORIGIN_ASSET_LOADER,
            FaultOrigin::ComponentMount => FAULT_ORIGIN_COMPONENT_MOUNT,
        }
    }

    /// Applies scroll offset and 2D translation/scale transform matching `LayoutEngine::hit_test_tree`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Raw laid-out node bounds.
    /// - `Point` - Accumulated scroll offset.
    /// - `Transform2D` - Node paint transform.
    ///
    /// # Returns
    ///
    /// - `Rect` - Scroll-shifted and transformed logical bounds.
    #[must_use]
    fn shifted_node_rect(raw: Rect, scroll: Point, xform: Transform2D) -> Rect {
        let tx: f32 = xform.get_translate_x();
        let ty: f32 = xform.get_translate_y();
        let sx: f32 = xform.get_scale_x();
        let sy: f32 = xform.get_scale_y();
        if sx == 1.0 && sy == 1.0 {
            Rect::new(
                raw.get_x() - scroll.get_x() + tx,
                raw.get_y() - scroll.get_y() + ty,
                raw.get_width(),
                raw.get_height(),
            )
        } else {
            let scaled_w: f32 = raw.get_width() * sx;
            let scaled_h: f32 = raw.get_height() * sy;
            let scale_dx: f32 = (raw.get_width() - scaled_w) * 0.5;
            let scale_dy: f32 = (raw.get_height() - scaled_h) * 0.5;
            Rect::new(
                raw.get_x() - scroll.get_x() + tx + scale_dx,
                raw.get_y() - scroll.get_y() + ty + scale_dy,
                scaled_w,
                scaled_h,
            )
        }
    }

    /// Extracts the latest frame damage rectangles normalized into logical viewport pixels.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `(bool, [Rect; 8], usize)` - `(full_damage, logical_rects, active_count)`.
    #[must_use]
    fn logical_damage_rects(app: &App) -> (bool, [Rect; 8], usize) {
        let ws: WindowState = app.get_window_state();
        let dpr: f32 = ws.get_scale_factor().max(0.5);
        let inv_dpr: f32 = 1.0 / dpr;
        let damage: DamageRegion = app.last_frame_damage();
        let (phys_rects, count): ([Rect; 8], usize) =
            damage.normalized_rects(ws.get_physical_width(), ws.get_physical_height());
        let mut out: [Rect; 8] = [Rect::default(); 8];
        for idx in 0..count.min(out.len()) {
            let rect: Rect = phys_rects[idx];
            out[idx] = Rect::new(
                rect.get_x() * inv_dpr,
                rect.get_y() * inv_dpr,
                rect.get_width() * inv_dpr,
                rect.get_height() * inv_dpr,
            );
        }
        (damage.get_full_damage(), out, count.min(out.len()))
    }

    /// Computes conservative logical paint bounds matching `DisplayList` rasterization extents.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Measured scene node.
    /// - `Rect` - Raw laid-out node bounds.
    /// - `Point` - Accumulated scroll offset.
    /// - `&PaintStyle` - Resolved paint style.
    /// - `TextStyle` - Resolved text style.
    /// - `(bool, f32)` - `(focused, scale_factor)`.
    ///
    /// # Returns
    ///
    /// - `Rect` - Conservative logical paint bounding rectangle.
    #[must_use]
    fn compute_paint_bounds(
        node: &SceneNode,
        raw_bounds: Rect,
        eff_scroll: Point,
        paint: &PaintStyle,
        text_style: TextStyle,
        state: (bool, f32),
    ) -> Rect {
        let (focused, scale_factor): (bool, f32) = state;
        let dpr: f32 = scale_factor.max(0.5);
        let inv_scale: f32 = 1.0 / dpr;
        let bounds: Rect = Self::shifted_node_rect(raw_bounds, eff_scroll, paint.get_transform());
        let mut min_x: f32 = bounds.get_x() - 1.0;
        let mut min_y: f32 = bounds.get_y() - 1.0;
        let mut max_x: f32 = bounds.right() + 1.0;
        let mut max_y: f32 = bounds.bottom() + 1.0;
        if let Some(shadow) = paint.box_shadow()
            && shadow.get_color().get_alpha() > 0
        {
            let spread: f32 = shadow.get_spread_radius().max(0.0);
            let blur_phys: f32 = (shadow.get_blur_radius().max(0.5) * dpr).min(96.0);
            let sigma_phys: f32 = (blur_phys * 0.5).max(0.75);
            let blur_pad: f32 = (sigma_phys * 3.0).ceil() * inv_scale + 2.0 * inv_scale;
            let pad: f32 = spread + blur_pad;
            min_x = min_x.min(bounds.get_x() + shadow.get_offset_x() - pad);
            min_y = min_y.min(bounds.get_y() + shadow.get_offset_y() - pad);
            max_x = max_x.max(bounds.right() + shadow.get_offset_x() + pad);
            max_y = max_y.max(bounds.bottom() + shadow.get_offset_y() + pad);
        }
        if focused && let Some(ring) = paint.focus_ring_border() {
            let rw: f32 = ring.get_width().max(0.0) + 1.0;
            min_x = min_x.min(bounds.get_x() - rw);
            min_y = min_y.min(bounds.get_y() - rw);
            max_x = max_x.max(bounds.right() + rw);
            max_y = max_y.max(bounds.bottom() + rw);
        }
        if matches!(node.get_kind(), NodeKind::Text(_)) {
            let content_b: Rect = node.get_layout_box().get_content_bounds();
            let shifted_c: Rect =
                Self::shifted_node_rect(content_b, eff_scroll, paint.get_transform());
            let pad: f32 = text_style.get_font_size() * 0.5 + 2.0;
            min_x = min_x.min(shifted_c.get_x() - pad);
            min_y = min_y.min(shifted_c.get_y() - pad);
            max_x = max_x.max(shifted_c.right() + pad);
            max_y = max_y.max(shifted_c.bottom() + pad);
        }
        Rect::new(
            min_x,
            min_y,
            (max_x - min_x).max(0.0),
            (max_y - min_y).max(0.0),
        )
    }

    /// Computes focus ring summary when `paint` defines a focus ring border.
    ///
    /// # Arguments
    ///
    /// - `&PaintStyle` - Resolved paint style.
    /// - `Rect` - Raw laid-out node bounds.
    /// - `Point` - Accumulated scroll offset.
    /// - `bool` - Whether the node currently holds keyboard focus.
    ///
    /// # Returns
    ///
    /// - `Option<AiFocusRingSummary>` - Focus ring geometry summary.
    #[must_use]
    fn compute_focus_ring(
        paint: &PaintStyle,
        raw_bounds: Rect,
        eff_scroll: Point,
        focused: bool,
    ) -> Option<AiFocusRingSummary> {
        let ring: Border = paint.focus_ring_border()?;
        let shifted: Rect = Self::shifted_node_rect(raw_bounds, eff_scroll, paint.get_transform());
        let rw: f32 = ring.get_width().max(0.0) + 1.0;
        let ring_rect: AiRect = AiRect::new(
            shifted.get_x() - rw,
            shifted.get_y() - rw,
            shifted.get_width() + rw * 2.0,
            shifted.get_height() + rw * 2.0,
        );
        Some(AiFocusRingSummary::new(
            focused,
            ring.get_width(),
            Self::color_to_hex(ring.get_color()),
            ring_rect,
        ))
    }

    /// Computes deterministic text layout metrics for non-sensitive measured `Text` and `Input` nodes.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Measured scene node.
    /// - `TextStyle` - Resolved text style.
    /// - `Rect` - Raw laid-out content bounds.
    /// - `bool` - True when the node contains sensitive content.
    ///
    /// # Returns
    ///
    /// - `Option<AiTextMetricsSummary>` - Measured text metrics summary.
    #[must_use]
    fn compute_text_metrics(
        node: &SceneNode,
        text_style: TextStyle,
        content_bounds: Rect,
        sensitive: bool,
    ) -> Option<AiTextMetricsSummary> {
        if sensitive {
            return None;
        }
        let avail_w: f32 = content_bounds.get_width().max(0.0);
        let (text_slice, max_width, check_trunc): (&str, Option<f32>, bool) = match node.get_kind()
        {
            NodeKind::Text(content) => {
                let bound: Option<f32> = if avail_w > 0.0 { Some(avail_w) } else { None };
                let trunc_mode: bool = matches!(
                    text_style.get_overflow(),
                    TextOverflow::Clip | TextOverflow::Ellipsis
                );
                (content.as_str(), bound, trunc_mode && avail_w > 0.0)
            }
            NodeKind::Input(input_state) => {
                let inner_w: f32 = if avail_w > INPUT_LEADING_CARET_CLEARANCE_PX * 2.0 {
                    avail_w - INPUT_LEADING_CARET_CLEARANCE_PX
                } else {
                    avail_w
                };
                let bound: Option<f32> = if input_state.get_multiline() && inner_w > 0.0 {
                    Some(inner_w)
                } else {
                    None
                };
                (
                    input_state.get_value().as_str(),
                    bound,
                    !input_state.get_multiline() && inner_w > 0.0,
                )
            }
            _ => return None,
        };
        let measured: TextLayoutResult =
            DeterministicTextMeasurer.measure(text_slice, text_style, max_width);
        let size: Size = measured.get_size();
        let line_count: usize = measured.get_lines().len();
        let truncated: bool = if check_trunc {
            let has_ellipsis: bool = measured
                .get_lines()
                .iter()
                .any(|line: &TextLine| line.get_text().ends_with('\u{2026}'));
            let unconstrained_w: f32 = DeterministicTextMeasurer
                .measure_size(text_slice, text_style, None)
                .get_width();
            has_ellipsis || unconstrained_w > avail_w + 0.5
        } else {
            false
        };
        Some(AiTextMetricsSummary::new(
            size.get_width(),
            size.get_height(),
            measured.get_line_height_px(),
            line_count,
            truncated,
        ))
    }

    /// Slices a UTF-8 string up to the requested Unicode scalar index.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 text.
    /// - `usize` - Target character index.
    ///
    /// # Returns
    ///
    /// - `&str` - UTF-8 prefix containing at most `char_idx` scalars.
    #[must_use]
    fn prefix_by_char_index(text: &str, char_idx: usize) -> &str {
        if char_idx == 0 {
            return "";
        }
        match text.char_indices().nth(char_idx) {
            Some((byte_idx, _)) => &text[..byte_idx],
            None => text,
        }
    }

    /// Computes caret, selection, and IME preedit geometry for a measured `Input` node.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&SceneNode` - Measured input node.
    /// - `&InputNodeState` - Input state payload.
    /// - `TextStyle` - Resolved text style.
    /// - `Point` - Accumulated scroll offset.
    /// - `(bool, bool, f32)` - `(focused, sensitive, scale_factor)`.
    ///
    /// # Returns
    ///
    /// - `AiCaretSelectionSummary` - Structured caret and selection diagnostics.
    #[must_use]
    fn compute_caret_selection(
        tree: &SceneTree,
        node: &SceneNode,
        input_state: &InputNodeState,
        text_style: TextStyle,
        eff_scroll: Point,
        flags: (bool, bool, f32),
    ) -> AiCaretSelectionSummary {
        let (focused, sensitive, scale_factor): (bool, bool, f32) = flags;
        let caret_char_index: usize = input_state.caret_char_index();
        let caret_byte_index: usize = input_state.clamped_caret_byte();
        let caret_visible: bool = focused && tree.get_caret_visible();
        let preedit_raw: &str = input_state.get_preedit().as_str();
        let preedit_active: bool = !preedit_raw.is_empty();
        let preedit_text: Option<String> = if preedit_active {
            let text_val: String = if sensitive {
                AI_SCHEMA_REDACTED_VALUE.to_string()
            } else {
                preedit_raw.to_string()
            };
            Some(text_val)
        } else {
            None
        };
        let sel_range: Option<(usize, usize)> = input_state.selection_char_range();
        let (selection_start_char, selection_end_char): (Option<usize>, Option<usize>) =
            match sel_range {
                Some((start_idx, end_idx)) => (Some(start_idx), Some(end_idx)),
                None => (None, None),
            };
        if sensitive {
            return AiCaretSelectionSummary {
                caret_char_index,
                caret_byte_index,
                caret_visible,
                caret_bounds: None,
                selection_start_char,
                selection_end_char,
                selection_bounds: Vec::new(),
                preedit_text,
                preedit_active,
                multiline: input_state.get_multiline(),
                password: input_state.get_password(),
            };
        }
        let dpr: f32 = scale_factor.max(0.5);
        let inv_scale: f32 = 1.0 / dpr;
        let xform: Transform2D = node.style_ref().get_paint().get_transform();
        let shifted_content: Rect = Self::shifted_node_rect(
            node.get_layout_box().get_content_bounds(),
            eff_scroll,
            xform,
        );
        let content_w: f32 = shifted_content.get_width().max(0.0);
        let content_h: f32 = shifted_content.get_height().max(0.0);
        let clearance: f32 = if content_w > INPUT_LEADING_CARET_CLEARANCE_PX * 2.0 {
            (INPUT_LEADING_CARET_CLEARANCE_PX * dpr).round() * inv_scale
        } else {
            0.0
        };
        let text_origin_x: f32 = shifted_content.get_x() + clearance;
        let text_avail_w: f32 = (content_w - clearance).max(0.0);
        let raw_val: &str = input_state.get_value().as_str();
        let mut combined: String = String::new();
        let preedit_prefix_len: Option<usize> = if preedit_active {
            let (before, after): (&str, &str) = raw_val.split_at(caret_byte_index);
            combined.reserve(before.len() + preedit_raw.len() + after.len());
            combined.push_str(before);
            combined.push_str(preedit_raw);
            combined.push_str(after);
            Some(before.len() + preedit_raw.len())
        } else {
            None
        };
        let rendered: &str = if preedit_active {
            combined.as_str()
        } else {
            raw_val
        };
        let caret_prefix: &str = match preedit_prefix_len {
            Some(byte_len) => &rendered[..byte_len],
            None => input_state.caret_prefix_for_display(rendered),
        };
        let line_h: f32 = (text_style.get_font_size() * text_style.get_line_height()).max(1.0);
        let max_caret_h: f32 = if content_h > 4.0 {
            content_h - 2.0
        } else {
            content_h.max(12.0)
        };
        let min_caret_h: f32 = text_style
            .get_font_size()
            .min(max_caret_h)
            .max(8.0_f32.min(max_caret_h));
        let caret_h: f32 = (text_style.get_font_size() * 1.18)
            .min(max_caret_h)
            .max(min_caret_h);
        let caret_w: f32 = (1.5 * dpr).round().max(1.0) * inv_scale;
        let input_scroll: Point = node.get_layout_box().get_scroll_offset();
        let scroll_x: f32 = if input_scroll.get_x().is_finite() {
            input_scroll.get_x().max(0.0)
        } else {
            0.0
        };
        let scroll_y: f32 = if input_scroll.get_y().is_finite() {
            input_scroll.get_y().max(0.0)
        } else {
            0.0
        };
        let (caret_rect, selection_bounds): (AiRect, Vec<AiRect>) = if input_state.get_multiline() {
            let line_idx: usize = caret_prefix
                .bytes()
                .filter(|&b_val: &u8| b_val == b'\n')
                .count();
            let last_seg: &str = caret_prefix.rsplit('\n').next().unwrap_or("");
            let last_w: f32 = DeterministicTextMeasurer
                .measure_size(last_seg, text_style, None)
                .get_width();
            let cx: f32 = if last_seg.is_empty() {
                shifted_content.get_x() - scroll_x
            } else {
                text_origin_x - scroll_x + last_w
            };
            let cy: f32 = shifted_content.get_y() - scroll_y
                + (line_idx as f32) * line_h
                + ((line_h - caret_h) * 0.5).max(0.0);
            let mut sel_rects: Vec<AiRect> = Vec::new();
            if let Some((sel_s, sel_e)) = sel_range {
                let mut cursor_char: usize = 0;
                for (row_idx, line_str) in rendered.split('\n').enumerate() {
                    let line_chars: usize = line_str.chars().count();
                    let line_end: usize = cursor_char + line_chars;
                    let ov_s: usize = sel_s.max(cursor_char);
                    let ov_e: usize = sel_e.min(line_end);
                    if ov_s < ov_e {
                        let p0: &str = Self::prefix_by_char_index(line_str, ov_s - cursor_char);
                        let p1: &str = Self::prefix_by_char_index(line_str, ov_e - cursor_char);
                        let w0: f32 = DeterministicTextMeasurer
                            .measure_size(p0, text_style, None)
                            .get_width();
                        let w1: f32 = DeterministicTextMeasurer
                            .measure_size(p1, text_style, None)
                            .get_width();
                        sel_rects.push(AiRect::new(
                            text_origin_x - scroll_x + w0,
                            shifted_content.get_y() - scroll_y + (row_idx as f32) * line_h,
                            (w1 - w0).max(2.0),
                            line_h,
                        ));
                    }
                    cursor_char = line_end + 1;
                }
            }
            (AiRect::new(cx, cy, caret_w, caret_h), sel_rects)
        } else {
            let prefix_w: f32 = DeterministicTextMeasurer
                .measure_size(caret_prefix, text_style, None)
                .get_width();
            let single_pan: f32 = if focused && !rendered.is_empty() && text_avail_w > 8.0 {
                let visible_limit: f32 = (text_avail_w - 6.0).max(1.0);
                if prefix_w > visible_limit {
                    ((prefix_w - visible_limit) * dpr).round() * inv_scale
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let eff_pan_x: f32 = single_pan.max(scroll_x);
            let run_x: f32 = text_origin_x - eff_pan_x;
            let text_y: f32 = shifted_content.get_y() + (content_h - line_h) * 0.5;
            let cx: f32 = if caret_prefix.is_empty() {
                shifted_content.get_x()
            } else {
                run_x + prefix_w
            };
            let cy: f32 = shifted_content.get_y() + (content_h - caret_h) * 0.5;
            let mut sel_rects: Vec<AiRect> = Vec::new();
            if let Some((sel_s, sel_e)) = sel_range
                && !rendered.is_empty()
            {
                let p0: &str = Self::prefix_by_char_index(rendered, sel_s);
                let p1: &str = Self::prefix_by_char_index(rendered, sel_e);
                let w0: f32 = DeterministicTextMeasurer
                    .measure_size(p0, text_style, None)
                    .get_width();
                let w1: f32 = DeterministicTextMeasurer
                    .measure_size(p1, text_style, None)
                    .get_width();
                sel_rects.push(AiRect::new(run_x + w0, text_y, (w1 - w0).max(2.0), line_h));
            }
            (AiRect::new(cx, cy, caret_w, caret_h), sel_rects)
        };
        AiCaretSelectionSummary {
            caret_char_index,
            caret_byte_index,
            caret_visible,
            caret_bounds: Some(caret_rect),
            selection_start_char,
            selection_end_char,
            selection_bounds,
            preedit_text,
            preedit_active,
            multiline: input_state.get_multiline(),
            password: input_state.get_password(),
        }
    }

    /// Serializes a payload into an `AiSchemaResponse` envelope (v1 or v2).
    ///
    /// # Arguments
    ///
    /// - `&ValueType` - Serializable response payload.
    /// - `bool` - True to emit an AI Schema v2 envelope; false for v1.
    ///
    /// # Returns
    ///
    /// - `AiSchemaResponse` - Success or serialization-failure envelope.
    #[must_use]
    fn serialize_json_response<ValueType>(value: &ValueType, v2: bool) -> AiSchemaResponse
    where
        ValueType: Serialize,
    {
        match to_value(value) {
            Ok(encoded) => {
                if v2 {
                    AiSchemaResponse::success_v2(encoded)
                } else {
                    AiSchemaResponse::success(encoded)
                }
            }
            Err(err) => AiSchemaResponse::failure(err.to_string()),
        }
    }

    /// Finds the first raw `NodeId` matching `selector` across the entire `SceneTree`, including hidden or clipped nodes.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `&UiSelector` - Semantic selector (honoring `UiSelector::Nth`).
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - First matching retained node handle.
    #[must_use]
    pub(crate) fn find_first_raw_node_id(app: &App, selector: &UiSelector) -> Option<NodeId> {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                Self::find_raw_node_in_tree(tree, &keys, selector)
            },
            None,
        )
    }

    /// Searches `tree` in pre-order for the first node matching `selector`, ignoring visibility and clipping.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&HashMap<u32, String>` - Pre-collected reconciliation key map.
    /// - `&UiSelector` - Semantic selector (honoring `UiSelector::Nth`).
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Matching node handle if present.
    #[must_use]
    fn find_raw_node_in_tree(
        tree: &SceneTree,
        keys: &HashMap<u32, String>,
        selector: &UiSelector,
    ) -> Option<NodeId> {
        for skip_hidden in [true, false] {
            let mut remaining: usize = match selector {
                UiSelector::Nth { index, .. } => *index,
                _ => 0,
            };
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                if skip_hidden && node.style_ref().get_layout().get_display() == Display::None {
                    continue;
                }
                let raw_key: Option<&str> = keys.get(&nid.get_index()).map(String::as_str);
                if Self::matches_scene_node(selector, node, nid, raw_key) {
                    if remaining == 0 {
                        return Some(nid);
                    }
                    remaining -= 1;
                }
                for child_id in tree.children_iter(nid).rev() {
                    stack.push(child_id);
                }
            }
        }
        None
    }

    /// Builds the latest frame damage summary normalized into logical viewport pixels.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `AiDamageSummary` - Structured damage region summary.
    #[must_use]
    pub fn damage_summary(app: &App) -> AiDamageSummary {
        let ws: WindowState = app.get_window_state();
        let dpr: f32 = ws.get_scale_factor().max(0.5);
        let inv_dpr: f32 = 1.0 / dpr;
        let damage: DamageRegion = app.last_frame_damage();
        let telemetry: FrameTelemetry = app.last_frame_telemetry();
        let (full_damage, logical_arr, count): (bool, [Rect; 8], usize) =
            Self::logical_damage_rects(app);
        let rects: Vec<AiRect> = logical_arr[..count]
            .iter()
            .copied()
            .map(AiRect::from_rect)
            .collect();
        let bounds: Option<AiRect> = damage.bounds_rect().map(|rect: Rect| {
            AiRect::new(
                rect.get_x() * inv_dpr,
                rect.get_y() * inv_dpr,
                rect.get_width() * inv_dpr,
                rect.get_height() * inv_dpr,
            )
        });
        AiDamageSummary {
            full_damage,
            dirty_area_ratio: telemetry.get_dirty_area_ratio(),
            full_redraw_reason: Self::full_redraw_reason_label(telemetry.get_full_redraw_reason())
                .to_string(),
            active_rect_count: damage.active_rect_count(),
            bounds,
            rects,
        }
    }

    /// Builds the latest per-phase frame timing and submission-path summary.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `AiFrameTimingSummary` - Structured frame timing summary.
    #[must_use]
    pub fn frame_timing_summary(app: &App) -> AiFrameTimingSummary {
        let telemetry: FrameTelemetry = app.last_frame_telemetry();
        let phases: FramePhaseMetrics = telemetry.get_phases();
        let stats: FrameStats = app.get_renderer().get_last_stats();
        AiFrameTimingSummary {
            telemetry_enabled: app.is_telemetry_enabled(),
            input_us: phases.get_input_us(),
            reactive_us: phases.get_reactive_us(),
            layout_us: phases.get_layout_us(),
            paint_list_us: phases.get_paint_list_us(),
            raster_us: phases.get_raster_us(),
            present_us: phases.get_present_us(),
            composite_only: stats.get_composite_only(),
            gpu_direct_draw: stats.get_gpu_direct_draw(),
            cpu_rgba_upload_bytes: stats.get_cpu_rgba_upload_bytes(),
        }
    }

    /// Exports ordered summaries for all active non-disposed scene error boundaries.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `Vec<AiErrorBoundarySummary>` - Active error boundary telemetry sorted by node index.
    #[must_use]
    pub fn error_boundary_summaries(app: &App) -> Vec<AiErrorBoundarySummary> {
        let snapshots: Vec<(NodeId, String, ErrorBoundaryTelemetry, Option<FaultRecord>)> = app
            .get_scene()
            .with_read(SceneTree::error_boundary_snapshots, Vec::new());
        snapshots
            .into_iter()
            .map(
                |(nid, name, tele, fault_opt): (
                    NodeId,
                    String,
                    ErrorBoundaryTelemetry,
                    Option<FaultRecord>,
                )| {
                    let last_fault: Option<AiErrorBoundaryFaultSummary> =
                        fault_opt.map(|record: FaultRecord| {
                            AiErrorBoundaryFaultSummary::new(
                                record.get_sequence(),
                                Self::fault_origin_label(record.get_origin()).to_string(),
                                record.get_scope().clone(),
                                record.get_message().clone(),
                                record.get_timestamp_ms(),
                            )
                        });
                    AiErrorBoundarySummary {
                        node_index: nid.get_index(),
                        name,
                        state: Self::error_boundary_state_label(tele.get_state()).to_string(),
                        total_faults: tele.get_total_faults(),
                        consecutive_faults: tele.get_consecutive_faults(),
                        recoveries: tele.get_recoveries(),
                        successful_invocations: tele.get_successful_invocations(),
                        history_len: tele.get_history_len(),
                        last_fault,
                    }
                },
            )
            .collect()
    }

    /// Returns the static canonical label for an `A11yRole` without `format!("{:?}")`.
    ///
    /// # Arguments
    ///
    /// - `A11yRole` - Semantic accessibility role.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical role label.
    #[must_use]
    fn a11y_role_label(role: A11yRole) -> &'static str {
        role.as_str()
    }

    /// Returns the static canonical label for a `Display` mode.
    ///
    /// # Arguments
    ///
    /// - `Display` - Box display mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical display label.
    #[must_use]
    fn display_label(display: Display) -> &'static str {
        match display {
            Display::Flex => DISPLAY_FLEX,
            Display::Block => DISPLAY_BLOCK,
            Display::Grid => DISPLAY_GRID,
            Display::None => DISPLAY_NONE,
        }
    }

    /// Returns the static canonical label for a `Position` mode.
    ///
    /// # Arguments
    ///
    /// - `Position` - Positioning mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical position label.
    #[must_use]
    fn position_label(position: Position) -> &'static str {
        match position {
            Position::Relative => POSITION_RELATIVE,
            Position::Absolute => POSITION_ABSOLUTE,
            Position::Fixed => POSITION_FIXED,
            Position::Sticky => POSITION_STICKY,
        }
    }

    /// Returns the static canonical label for an `Overflow` policy.
    ///
    /// # Arguments
    ///
    /// - `Overflow` - Overflow clipping policy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical overflow label.
    #[must_use]
    fn overflow_label(overflow: Overflow) -> &'static str {
        match overflow {
            Overflow::Visible => OVERFLOW_VISIBLE,
            Overflow::Hidden => OVERFLOW_HIDDEN,
            Overflow::Scroll => OVERFLOW_SCROLL,
        }
    }

    /// Returns the static canonical label for a `FontWeight`.
    ///
    /// # Arguments
    ///
    /// - `FontWeight` - Typography weight.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical font weight label.
    #[must_use]
    fn font_weight_label(weight: FontWeight) -> &'static str {
        match weight {
            FontWeight::Light => WEIGHT_LIGHT,
            FontWeight::Normal => WEIGHT_NORMAL,
            FontWeight::Medium => WEIGHT_MEDIUM,
            FontWeight::SemiBold => WEIGHT_SEMI_BOLD,
            FontWeight::Bold => WEIGHT_BOLD,
        }
    }

    /// Returns the static canonical label for a `CursorIcon`.
    ///
    /// # Arguments
    ///
    /// - `CursorIcon` - Pointer cursor icon hint.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical cursor icon label.
    #[must_use]
    fn cursor_icon_label(cursor: CursorIcon) -> &'static str {
        match cursor {
            CursorIcon::Default => CURSOR_DEFAULT,
            CursorIcon::Pointer => CURSOR_POINTER,
            CursorIcon::Text => CURSOR_TEXT,
            CursorIcon::Crosshair => CURSOR_CROSSHAIR,
            CursorIcon::Move => CURSOR_MOVE,
            CursorIcon::NotAllowed => CURSOR_NOT_ALLOWED,
            CursorIcon::EwResize => CURSOR_EW_RESIZE,
            CursorIcon::NsResize => CURSOR_NS_RESIZE,
            CursorIcon::ColResize => CURSOR_COL_RESIZE,
            CursorIcon::RowResize => CURSOR_ROW_RESIZE,
            CursorIcon::EResize => CURSOR_E_RESIZE,
            CursorIcon::WResize => CURSOR_W_RESIZE,
            CursorIcon::Grab => CURSOR_GRAB,
            CursorIcon::Grabbing => CURSOR_GRABBING,
        }
    }

    /// Returns the static canonical label for a `Breakpoint`.
    ///
    /// # Arguments
    ///
    /// - `Breakpoint` - Responsive layout breakpoint.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical breakpoint label.
    #[must_use]
    fn breakpoint_label(breakpoint_tier: Breakpoint) -> &'static str {
        match breakpoint_tier {
            Breakpoint::Compact => BREAKPOINT_COMPACT,
            Breakpoint::Medium => BREAKPOINT_MEDIUM,
            Breakpoint::Expanded => BREAKPOINT_EXPANDED,
        }
    }

    /// Returns the static canonical label for a `ThemeMode`.
    ///
    /// # Arguments
    ///
    /// - `ThemeMode` - Active appearance mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical theme mode label.
    #[must_use]
    fn theme_mode_label(mode: ThemeMode) -> &'static str {
        match mode {
            ThemeMode::Light => THEME_MODE_LIGHT,
            ThemeMode::Dark => THEME_MODE_DARK,
        }
    }

    /// Returns the static canonical label for a `FullscreenMode`.
    ///
    /// # Arguments
    ///
    /// - `FullscreenMode` - Active window fullscreen mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical fullscreen mode label.
    #[must_use]
    pub(crate) fn fullscreen_mode_label(mode: FullscreenMode) -> &'static str {
        match mode {
            FullscreenMode::Windowed => FULLSCREEN_MODE_WINDOWED,
            FullscreenMode::Borderless => FULLSCREEN_MODE_BORDERLESS,
            FullscreenMode::Exclusive => FULLSCREEN_MODE_EXCLUSIVE,
        }
    }

    /// Counts currently visible, active, interactive fullscreen portal layers (`z_index >= Z_INDEX_FULLSCREEN`).
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree to inspect.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of visible active fullscreen portals.
    #[must_use]
    pub(crate) fn count_visible_fullscreen_portals(tree: &SceneTree) -> usize {
        let mut count: usize = 0;
        for (idx, node) in tree.get_nodes().iter().enumerate() {
            if !node.get_alive() || !matches!(node.get_kind(), NodeKind::Portal) {
                continue;
            }
            let node_style: &Style = node.style_ref();
            if node_style.get_layout().get_z_index() < Z_INDEX_FULLSCREEN
                || node_style.get_paint().get_pointer_events() == PointerEvents::None
            {
                continue;
            }
            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
            if EuvFullscreenContext::is_portal_visible(tree, nid) {
                count += 1;
            }
        }
        count
    }

    /// Returns the static canonical label for a `RenderMode`.
    ///
    /// # Arguments
    ///
    /// - `RenderMode` - Active render strategy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical render mode label.
    #[must_use]
    fn render_mode_label(mode: RenderMode) -> &'static str {
        match mode {
            RenderMode::Auto => RENDER_MODE_AUTO,
            RenderMode::Software => RENDER_MODE_SOFTWARE,
            RenderMode::Hardware => RENDER_MODE_HARDWARE,
            RenderMode::Hybrid => RENDER_MODE_HYBRID,
        }
    }

    /// Returns the static canonical label for a `GraphicsBackend`.
    ///
    /// # Arguments
    ///
    /// - `GraphicsBackend` - Active low-level graphics backend.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical backend label.
    #[must_use]
    fn graphics_backend_label(backend: GraphicsBackend) -> &'static str {
        match backend {
            GraphicsBackend::SoftwareCpu => BACKEND_SOFTWARE_CPU,
            GraphicsBackend::Metal => BACKEND_METAL,
            GraphicsBackend::Vulkan => BACKEND_VULKAN,
            GraphicsBackend::Direct3D12 => BACKEND_DIRECT3D12,
            GraphicsBackend::Direct3D11 => BACKEND_DIRECT3D11,
            GraphicsBackend::OpenGlEs => BACKEND_OPEN_GL_ES,
            GraphicsBackend::WebGpu => BACKEND_WEB_GPU,
            GraphicsBackend::WebGl2 => BACKEND_WEB_GL2,
            GraphicsBackend::Canvas2d => BACKEND_CANVAS2D,
            GraphicsBackend::Headless => BACKEND_HEADLESS,
        }
    }

    /// Returns the static canonical label for a `PlatformKind`.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Active host execution platform.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical platform label.
    #[must_use]
    fn platform_kind_label(kind: PlatformKind) -> &'static str {
        match kind {
            PlatformKind::Web => PLATFORM_WEB,
            PlatformKind::Android => PLATFORM_ANDROID,
            PlatformKind::Ios => PLATFORM_IOS,
            PlatformKind::IpadOs => PLATFORM_IPAD_OS,
            PlatformKind::MacOs => PLATFORM_MAC_OS,
            PlatformKind::Windows => PLATFORM_WINDOWS,
            PlatformKind::Linux => PLATFORM_LINUX,
            PlatformKind::HarmonyOs => PLATFORM_HARMONY_OS,
            PlatformKind::Wearable => PLATFORM_WEARABLE,
            PlatformKind::MiniApp => PLATFORM_MINI_APP,
            PlatformKind::QuickApp => PLATFORM_QUICK_APP,
            PlatformKind::Terminal => PLATFORM_TERMINAL,
            PlatformKind::TerminalCli => PLATFORM_TERMINAL_CLI,
            PlatformKind::Headless => PLATFORM_HEADLESS,
        }
    }

    /// Returns the static canonical label for a `FlexDirection`.
    ///
    /// # Arguments
    ///
    /// - `FlexDirection` - Flex main-axis direction.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn flex_direction_label(dir: FlexDirection) -> &'static str {
        match dir {
            FlexDirection::Row => FLEX_DIR_ROW,
            FlexDirection::Column => FLEX_DIR_COLUMN,
            FlexDirection::RowReverse => FLEX_DIR_ROW_REVERSE,
            FlexDirection::ColumnReverse => FLEX_DIR_COLUMN_REVERSE,
        }
    }

    /// Returns the static canonical label for a `FlexWrap`.
    ///
    /// # Arguments
    ///
    /// - `FlexWrap` - Flex wrap mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn flex_wrap_label(wrap: FlexWrap) -> &'static str {
        match wrap {
            FlexWrap::NoWrap => FLEX_WRAP_NO_WRAP,
            FlexWrap::Wrap => FLEX_WRAP_WRAP,
        }
    }

    /// Returns the static canonical label for a `JustifyContent`.
    ///
    /// # Arguments
    ///
    /// - `JustifyContent` - Main-axis justification mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn justify_content_label(justify_mode: JustifyContent) -> &'static str {
        match justify_mode {
            JustifyContent::Start => JUSTIFY_START,
            JustifyContent::Center => JUSTIFY_CENTER,
            JustifyContent::End => JUSTIFY_END,
            JustifyContent::SpaceBetween => JUSTIFY_SPACE_BETWEEN,
            JustifyContent::SpaceAround => JUSTIFY_SPACE_AROUND,
            JustifyContent::SpaceEvenly => JUSTIFY_SPACE_EVENLY,
        }
    }

    /// Returns the static canonical label for an `AlignItems`.
    ///
    /// # Arguments
    ///
    /// - `AlignItems` - Cross-axis alignment mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn align_items_label(align_items_mode: AlignItems) -> &'static str {
        match align_items_mode {
            AlignItems::Stretch => ALIGN_STRETCH,
            AlignItems::Start => ALIGN_START,
            AlignItems::Center => ALIGN_CENTER,
            AlignItems::End => ALIGN_END,
            AlignItems::Baseline => ALIGN_BASELINE,
        }
    }

    /// Returns the static canonical label for an `AlignSelf`.
    ///
    /// # Arguments
    ///
    /// - `AlignSelf` - Per-item cross-axis alignment override.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn align_self_label(align_self_mode: AlignSelf) -> &'static str {
        match align_self_mode {
            AlignSelf::Auto => ALIGN_AUTO,
            AlignSelf::Stretch => ALIGN_STRETCH,
            AlignSelf::Start => ALIGN_START,
            AlignSelf::Center => ALIGN_CENTER,
            AlignSelf::End => ALIGN_END,
            AlignSelf::Baseline => ALIGN_BASELINE,
        }
    }

    /// Returns the static canonical label for a `FontFamily`.
    ///
    /// # Arguments
    ///
    /// - `FontFamily` - Semantic font family.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn font_family_label(family: FontFamily) -> &'static str {
        match family {
            FontFamily::Sans => FONT_FAMILY_SANS,
            FontFamily::Monospace => FONT_FAMILY_MONOSPACE,
            FontFamily::Serif => FONT_FAMILY_SERIF,
        }
    }

    /// Returns the static canonical label for a `TextAlign`.
    ///
    /// # Arguments
    ///
    /// - `TextAlign` - Horizontal text alignment.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn text_align_label(align: TextAlign) -> &'static str {
        match align {
            TextAlign::Left => TEXT_ALIGN_LEFT,
            TextAlign::Center => TEXT_ALIGN_CENTER,
            TextAlign::Right => TEXT_ALIGN_RIGHT,
        }
    }

    /// Returns the static canonical label for a `TextOverflow`.
    ///
    /// # Arguments
    ///
    /// - `TextOverflow` - Text wrapping or truncation mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn text_overflow_label(overflow_mode: TextOverflow) -> &'static str {
        match overflow_mode {
            TextOverflow::Wrap => TEXT_OVERFLOW_WRAP,
            TextOverflow::Clip => TEXT_OVERFLOW_CLIP,
            TextOverflow::Ellipsis => TEXT_OVERFLOW_ELLIPSIS,
        }
    }

    /// Returns the static canonical label for a `PointerEvents` policy.
    ///
    /// # Arguments
    ///
    /// - `PointerEvents` - Hit-testing participation policy.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical label.
    #[must_use]
    fn pointer_events_label(point_coords: PointerEvents) -> &'static str {
        match point_coords {
            PointerEvents::Auto => POINTER_EVENTS_AUTO,
            PointerEvents::None => POINTER_EVENTS_NONE,
        }
    }

    /// Formats a `Length` constraint as a compact CSS-like diagnostic string.
    ///
    /// # Arguments
    ///
    /// - `Length` - Style length constraint.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted length string.
    #[must_use]
    fn format_length(len: Length) -> String {
        match len {
            Length::Auto => LENGTH_AUTO_LABEL.to_string(),
            Length::FitContent => LENGTH_FIT_CONTENT_LABEL.to_string(),
            Length::Number(item_val) => format!("{item_val:.1}px"),
            Length::Percent(tex_v) => format!("{tex_v:.1}%"),
            Length::Fraction(bary_v) => format!("{bary_v:.2}fr"),
            Length::ViewportWidth(sample_val) => format!("{sample_val:.1}vw"),
            Length::ViewportHeight(item_val_primary) => format!("{item_val_primary:.1}vh"),
        }
    }

    /// Returns the canonical snake_case string label for an `AiCaptureSource`.
    ///
    /// # Arguments
    ///
    /// - `AiCaptureSource` - Capture source classification.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical capture source label.
    #[must_use]
    pub fn capture_source_label(source: AiCaptureSource) -> &'static str {
        match source {
            AiCaptureSource::SoftwareBuffer => AI_CAPTURE_SOURCE_SOFTWARE_BUFFER,
            AiCaptureSource::GpuReadback => AI_CAPTURE_SOURCE_GPU_READBACK,
            AiCaptureSource::OsWindow => AI_CAPTURE_SOURCE_OS_WINDOW,
            AiCaptureSource::Unsynced => AI_CAPTURE_SOURCE_UNSYNCED,
        }
    }

    /// Computes a deterministic 64-bit FNV-1a digest over an arbitrary byte slice.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte slice.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic FNV-1a 64-bit digest.
    #[must_use]
    pub(crate) fn fnv1a_bytes_64(bytes: &[u8]) -> u64 {
        let mut hash: u64 = FNV1A_OFFSET_BASIS_64;
        for byte in bytes.iter().copied() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(FNV1A_PRIME_64);
        }
        hash
    }

    /// Returns `true` when `haystack` contains lowercase ASCII `needle` ignoring ASCII case without allocating.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source identifier slice.
    /// - `&str` - Lowercase ASCII keyword to search for.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `needle` occurs case-insensitively inside `haystack`.
    #[must_use]
    fn contains_ascii_ignore_case(haystack: &str, needle: &str) -> bool {
        let height_val: &[u8] = haystack.as_bytes();
        let item_count: &[u8] = needle.as_bytes();
        if item_count.is_empty() {
            return true;
        }
        if height_val.len() < item_count.len() {
            return false;
        }
        let first: u8 = item_count[0];
        let limit: usize = height_val.len() - item_count.len();
        let mut idx: usize = 0;
        while idx <= limit {
            if height_val[idx].to_ascii_lowercase() == first
                && height_val[idx..(idx + item_count.len())].eq_ignore_ascii_case(item_count)
            {
                return true;
            }
            idx += 1;
        }
        false
    }

    /// Returns `true` when `identifier` contains a sensitive keyword indicating secret, password, or token data.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate key, test identifier, label, or placeholder string.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the identifier denotes sensitive data.
    #[must_use]
    pub(crate) fn is_sensitive_identifier(identifier: &str) -> bool {
        if identifier.len() < 3 {
            return false;
        }
        SENSITIVE_KEY_TOKENS
            .iter()
            .any(|kw: &&str| Self::contains_ascii_ignore_case(identifier, kw))
    }

    /// Extracts a single `;`-delimited metadata directive value matching `prefix` from an accessibility hint.
    ///
    /// # Arguments
    ///
    /// - `&'a str` - Trimmed accessibility hint string.
    /// - `&str` - Directive prefix such as `"test_id:"`, `"component:"`, `"row_key:"`, or `"src:"`.
    ///
    /// # Returns
    ///
    /// - `Option<&'a str>` - Borrowed non-empty directive value when present.
    #[must_use]
    fn resolve_hint_directive<'a>(hint: &'a str, prefix: &str) -> Option<&'a str> {
        for part in hint.split(';') {
            let trimmed: &'a str = part.trim();
            if let Some(val) = trimmed.strip_prefix(prefix) {
                let clean: &'a str = val.trim();
                if !clean.is_empty() {
                    return Some(clean);
                }
            }
        }
        None
    }

    /// Returns `true` when `a11y_opt` explicitly marks an unmounted virtual row or unmeasured placeholder node.
    ///
    /// # Arguments
    ///
    /// - `Option<&A11yProps>` - Optional accessibility metadata.
    ///
    /// # Returns
    ///
    /// - `bool` - True when the node declares unmeasured/unmounted state.
    #[must_use]
    fn has_unmeasured_hint(a11y_opt: Option<&A11yProps>) -> bool {
        let Some(hint) = a11y_opt.map(|alpha_val: &A11yProps| alpha_val.get_hint().as_str()) else {
            return false;
        };
        for part in hint.split(';') {
            let trimmed: &str = part.trim();
            if trimmed == UNMEASURED_HINT_MARKER || trimmed == VIRTUAL_UNMOUNTED_HINT_MARKER {
                return true;
            }
        }
        false
    }

    /// Extracts borrowed `(stable_key, test_id, component_key, row_key, source_location)` slices with zero allocation.
    ///
    /// # Arguments
    ///
    /// - `Option<&'a str>` - Optional reconciliation key stored on the `SceneNode`.
    /// - `Option<&'a A11yProps>` - Optional explicit accessibility metadata.
    ///
    /// # Returns
    ///
    /// - `[Option<&'a str>; 5]` - Extended semantic identity `[stable_key, test_id, component_key, row_key, source_location]`.
    #[must_use]
    fn resolve_extended_identity_refs<'a>(
        raw_key: Option<&'a str>,
        a11y_opt: Option<&'a A11yProps>,
    ) -> [Option<&'a str>; 5] {
        let clean_key: Option<&'a str> = raw_key
            .map(str::trim)
            .filter(|source_val: &&str| !source_val.is_empty());
        let hint_str: Option<&'a str> = a11y_opt
            .map(|alpha_val: &'a A11yProps| alpha_val.get_hint().trim())
            .filter(|scale_val: &&str| !scale_val.is_empty());
        let hint_test_id: Option<&'a str> = hint_str.and_then(|height_val: &'a str| {
            Self::resolve_hint_directive(height_val, TEST_ID_HINT_PREFIX)
        });
        let hint_key: Option<&'a str> = hint_str.and_then(|span_height: &'a str| {
            Self::resolve_hint_directive(span_height, KEY_HINT_PREFIX)
        });
        let component_key: Option<&'a str> = hint_str.and_then(|half_extent: &'a str| {
            Self::resolve_hint_directive(half_extent, COMPONENT_HINT_PREFIX)
        });
        let explicit_row_key: Option<&'a str> = hint_str.and_then(|height_val_primary: &'a str| {
            Self::resolve_hint_directive(height_val_primary, ROW_KEY_HINT_PREFIX)
        });
        let source_location: Option<&'a str> =
            hint_str.and_then(|height_val_secondary: &'a str| {
                Self::resolve_hint_directive(height_val_secondary, SOURCE_HINT_PREFIX)
            });
        let key_as_test_id: Option<&'a str> = clean_key.map(|entry_index: &'a str| {
            entry_index
                .strip_prefix(TEST_ID_HINT_PREFIX)
                .map(str::trim)
                .filter(|series_item: &&str| !series_item.is_empty())
                .unwrap_or(entry_index)
        });
        let test_id: Option<&'a str> = hint_test_id.or(key_as_test_id);
        let inferred_row_key: Option<&'a str> = test_id.and_then(|tid: &'a str| {
            tid.strip_prefix(ROW_KEY_ORDERS_PREFIX)
                .filter(|rest: &&str| !rest.is_empty() && !rest.contains('.'))
        });
        let row_key: Option<&'a str> = explicit_row_key.or(inferred_row_key);
        let a11y_label: Option<&'a str> = a11y_opt
            .map(|first_val: &'a A11yProps| first_val.get_label().trim())
            .filter(|text_slice: &&str| !text_slice.is_empty());
        let stable_key: Option<&'a str> = clean_key.or(hint_key).or(hint_test_id).or(a11y_label);
        [stable_key, test_id, component_key, row_key, source_location]
    }

    /// Extracts borrowed `(stable_key, test_id)` slices from optional explicit node key and `A11yProps` with zero allocation.
    ///
    /// # Arguments
    ///
    /// - `Option<&'a str>` - Optional reconciliation key stored on the `SceneNode`.
    /// - `Option<&'a A11yProps>` - Optional explicit accessibility metadata.
    ///
    /// # Returns
    ///
    /// - `(Option<&'a str>, Option<&'a str>)` - Borrowed `(stable_key, test_id)` slices.
    #[must_use]
    fn resolve_node_identity_refs<'a>(
        raw_key: Option<&'a str>,
        a11y_opt: Option<&'a A11yProps>,
    ) -> (Option<&'a str>, Option<&'a str>) {
        let [stable_key, test_id, _, _, _]: [Option<&'a str>; 5] =
            Self::resolve_extended_identity_refs(raw_key, a11y_opt);
        (stable_key, test_id)
    }

    /// Extracts owned extended semantic identity metadata from optional node key and `A11yProps`.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional reconciliation key stored on the `SceneNode`.
    /// - `Option<&A11yProps>` - Optional explicit accessibility metadata.
    ///
    /// # Returns
    ///
    /// - `[Option<String>; 5]` - Owned `[stable_key, test_id, component_key, row_key, source_location]`.
    #[must_use]
    fn resolve_extended_identity(
        raw_key: Option<&str>,
        a11y_opt: Option<&A11yProps>,
    ) -> [Option<String>; 5] {
        let [stable_key, test_id, component_key, row_key, source_location]: [Option<&str>; 5] =
            Self::resolve_extended_identity_refs(raw_key, a11y_opt);
        [
            stable_key.map(str::to_string),
            test_id.map(str::to_string),
            component_key.map(str::to_string),
            row_key.map(str::to_string),
            source_location.map(str::to_string),
        ]
    }

    /// Collects non-empty reconciliation keys from all live scene nodes into an index map.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene tree.
    ///
    /// # Returns
    ///
    /// - `HashMap<u32, String>` - Mapping from `node_index` to non-empty node key.
    #[must_use]
    fn collect_live_node_keys(tree: &mut SceneTree) -> HashMap<u32, String> {
        let mut keys: HashMap<u32, String> = HashMap::new();
        let nodes: &mut Vec<SceneNode> = tree.get_mut_nodes();
        for (idx, node) in nodes.iter_mut().enumerate() {
            if !node.get_alive() {
                continue;
            }
            if let Some(entry_index) = node.get_mut_key().as_deref()
                && !entry_index.trim().is_empty()
            {
                let _: Option<String> = keys.insert(idx as u32, entry_index.to_string());
            }
        }
        keys
    }

    /// Determines whether `node` holds sensitive/secret content that must be redacted in snapshots and queries.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    /// - `Option<&str>` - Optional explicit `SceneNode` reconciliation key.
    /// - `Option<&str>` - Optional resolved `test_id`.
    /// - `Option<&str>` - Optional explicit accessibility label.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the node's text or input value must be masked with `[REDACTED]`.
    #[must_use]
    fn is_sensitive_node(
        node: &SceneNode,
        raw_key: Option<&str>,
        test_id: Option<&str>,
        a11y_label: Option<&str>,
    ) -> bool {
        let key_sensitive: bool = raw_key.is_some_and(Self::is_sensitive_identifier)
            || test_id.is_some_and(Self::is_sensitive_identifier);
        match node.get_kind() {
            NodeKind::Input(input_state) => {
                input_state.get_password()
                    || key_sensitive
                    || a11y_label.is_some_and(Self::is_sensitive_identifier)
                    || Self::is_sensitive_identifier(input_state.get_placeholder())
            }
            NodeKind::Text(_) => key_sensitive,
            _ => false,
        }
    }

    /// Infers a static semantic AI role label from explicit `A11yProps` or fallback `SceneNode` heuristics.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Retained scene node.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Role label (`"Button"`, `"Switch"`, `"Checkbox"`, `"TextInput"`, etc.).
    #[must_use]
    fn infer_role_label(node: &SceneNode) -> &'static str {
        if let Some(a11y) = node.a11y_props_ref() {
            return Self::a11y_role_label(a11y.get_role());
        }
        let clickable: bool = node
            .get_handlers()
            .handler_for(&EventKind::Click(Point::default()))
            .is_some()
            || node.style_ref().get_paint().get_cursor() == CursorIcon::Pointer;
        match node.get_kind() {
            NodeKind::Input(_) => ROLE_TEXT_FIELD,
            NodeKind::Text(_) => {
                if clickable {
                    ROLE_BUTTON
                } else {
                    ROLE_TEXT
                }
            }
            NodeKind::ScrollView => ROLE_SCROLL_CONTAINER,
            NodeKind::Canvas(_) => ROLE_CANVAS,
            NodeKind::Portal => ROLE_DIALOG,
            NodeKind::Image(_) => ROLE_IMAGE,
            NodeKind::View | NodeKind::Fragment => {
                if clickable {
                    ROLE_BUTTON
                } else {
                    ROLE_CONTAINER
                }
            }
        }
    }

    /// Returns the static node kind label for `node`.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Retained scene node.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Node kind label.
    #[must_use]
    fn node_kind_label(node: &SceneNode) -> &'static str {
        match node.get_kind() {
            NodeKind::View => KIND_VIEW,
            NodeKind::Text(_) => KIND_TEXT,
            NodeKind::Input(_) => KIND_INPUT,
            NodeKind::Image(_) => KIND_IMAGE,
            NodeKind::ScrollView => KIND_SCROLL_VIEW,
            NodeKind::Canvas(_) => KIND_CANVAS,
            NodeKind::Portal => KIND_PORTAL,
            NodeKind::Fragment => KIND_FRAGMENT,
        }
    }

    /// Exports the full compiled semantic accessibility tree from `app` with sensitive values redacted.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `Vec<AiA11yNode>` - Flattened preorder list of serializable A11y nodes.
    #[must_use]
    pub fn accessibility_tree(app: &App) -> Vec<AiA11yNode> {
        let sensitive_nodes: HashMap<u32, bool> = app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut map: HashMap<u32, bool> = HashMap::new();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let u_idx: u32 = idx as u32;
                    let raw_key: Option<&str> = keys.get(&u_idx).map(String::as_str);
                    let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
                    let (_, test_id): (Option<&str>, Option<&str>) =
                        Self::resolve_node_identity_refs(raw_key, a11y_opt);
                    let a11y_label: Option<&str> = a11y_opt
                        .map(|alpha_val: &A11yProps| alpha_val.get_label().as_str())
                        .filter(|source_val: &&str| !source_val.is_empty());
                    if Self::is_sensitive_node(node, raw_key, test_id, a11y_label) {
                        let is_text: bool = matches!(node.get_kind(), NodeKind::Text(_));
                        let _: Option<bool> = map.insert(u_idx, is_text);
                    }
                }
                map
            },
            HashMap::new(),
        );
        let a11y: A11yTree = app.a11y_tree();
        a11y.get_nodes()
            .iter()
            .map(|item_count: &A11yNode| {
                let props: &A11yProps = item_count.get_props();
                let node_idx: u32 = item_count.get_id().get_index();
                let sensitive_kind: Option<bool> = sensitive_nodes.get(&node_idx).copied();
                let safe_label: String =
                    if sensitive_kind == Some(true) && !props.get_label().is_empty() {
                        AI_SCHEMA_REDACTED_VALUE.to_string()
                    } else {
                        props.get_label().clone()
                    };
                let safe_value: String =
                    if sensitive_kind.is_some() && !props.get_value().is_empty() {
                        AI_SCHEMA_REDACTED_VALUE.to_string()
                    } else {
                        props.get_value().clone()
                    };
                let child_indices: Vec<u32> = item_count
                    .get_children()
                    .iter()
                    .map(|cid: &NodeId| cid.get_index())
                    .collect();
                let (value_min, value_max, value_now): (Option<f32>, Option<f32>, Option<f32>) =
                    props.value_range();
                AiA11yNode {
                    node_index: node_idx,
                    role: Self::a11y_role_label(props.get_role()).to_string(),
                    label: safe_label,
                    hint: props.get_hint().clone(),
                    value: safe_value,
                    checked: props.checked_state(),
                    disabled: props.get_disabled(),
                    focused: item_count.get_focused(),
                    heading_level: props.get_heading_level(),
                    live_region: props.get_live_region().as_str().to_string(),
                    expanded: props.expanded_state(),
                    selected: props.selected_state(),
                    modal: props.get_modal(),
                    value_min,
                    value_max,
                    value_now,
                    bounds: AiRect::from_rect(item_count.get_bounds()),
                    children: child_indices,
                }
            })
            .collect()
    }

    /// Compiles a single `SceneNode` into an `AiLayoutNode` with optional bounded recursive child compilation.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&HashMap<u32, String>` - Pre-collected reconciliation key lookup map.
    /// - `NodeId` - Target node handle.
    /// - `(Point, Option<Rect>, f32)` - `(ancestor_scroll, ancestor_clip, scale_factor)`.
    /// - `(bool, &[Rect])` - `(full_damage, logical_damage_rects)` for the latest frame.
    /// - `(bool, bool, Option<usize>, usize)` - `(ancestor_visible, include_children, max_depth, current_depth)`.
    /// - `(&mut u32, &mut usize)` - Shared visible paint order counter and redacted node counter.
    ///
    /// # Returns
    ///
    /// - `Option<AiLayoutNode>` - Compiled layout node if alive.
    fn build_layout_node_inner(
        tree: &SceneTree,
        keys: &HashMap<u32, String>,
        node_id: NodeId,
        geom_ctx: (Point, Option<Rect>, f32),
        damage_ctx: (bool, &[Rect]),
        walk_ctx: (bool, bool, Option<usize>, usize),
        counters: (&mut u32, &mut usize),
    ) -> Option<AiLayoutNode> {
        let (scroll_offset, parent_clip, scale_factor): (Point, Option<Rect>, f32) = geom_ctx;
        let (full_damage, damage_rects): (bool, &[Rect]) = damage_ctx;
        let (paint_order, redacted_count): (&mut u32, &mut usize) = counters;
        let (ancestor_visible, include_children, max_depth, depth): (
            bool,
            bool,
            Option<usize>,
            usize,
        ) = walk_ctx;
        let node: &SceneNode = tree.get_node(node_id)?;
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        let text_style: TextStyle = style.get_text();
        let is_top_layer: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        let eff_scroll: Point = if is_top_layer {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let eff_clip: Option<Rect> = if is_top_layer { None } else { parent_clip };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw_b: Rect = layout_box.get_bounds();
        let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
        let unmeasured_hint: bool = Self::has_unmeasured_hint(a11y_opt);
        let self_displayed: bool = ancestor_visible && layout.get_display() != Display::None;
        let layout_state: AiLayoutState = if !self_displayed
            || unmeasured_hint
            || (raw_b.get_width() <= 0.0
                && raw_b.get_height() <= 0.0
                && (node.get_dirty().intersects(DIRTY_LAYOUT)
                    || matches!(node.get_kind(), NodeKind::Portal)))
        {
            AiLayoutState::Unmeasured
        } else {
            AiLayoutState::Measured
        };
        let (eff_raw_b, screen_b): (Rect, Rect) = if layout_state == AiLayoutState::Unmeasured {
            (Rect::default(), Rect::default())
        } else {
            (
                raw_b,
                Rect::new(
                    raw_b.get_x() - eff_scroll.get_x(),
                    raw_b.get_y() - eff_scroll.get_y(),
                    raw_b.get_width(),
                    raw_b.get_height(),
                ),
            )
        };
        let max_scroll_x: f32 = (layout_box.get_content_size().get_width()
            - layout_box.get_content_bounds().get_width())
        .max(0.0);
        let max_scroll_y: f32 = (layout_box.get_content_size().get_height()
            - layout_box.get_content_bounds().get_height())
        .max(0.0);
        let self_visible: bool = self_displayed && paint.get_opacity() > 0.0;
        let my_paint_order: u32 = if self_visible {
            let cur: u32 = *paint_order;
            *paint_order = cur.saturating_add(1);
            cur
        } else {
            0
        };
        let visible: bool = self_visible
            && layout_state == AiLayoutState::Measured
            && screen_b.get_width() > 0.0
            && screen_b.get_height() > 0.0;
        let clipped_out: bool = match eff_clip {
            Some(char_item) if visible => char_item.intersect(screen_b).is_none(),
            _ => false,
        };
        let hit_testable: bool = visible
            && !clipped_out
            && paint.get_pointer_events() != PointerEvents::None
            && paint.get_opacity() > 0.001;
        let interactive: bool = paint.get_cursor() == CursorIcon::Pointer
            || node.get_interaction().get_focusable()
            || matches!(node.get_kind(), NodeKind::Input(_))
            || node
                .get_handlers()
                .handler_for(&EventKind::Click(Point::default()))
                .is_some();
        let a11y_label_ref: Option<&str> = a11y_opt
            .map(|alpha_val: &A11yProps| alpha_val.get_label().as_str())
            .filter(|source_val: &&str| !source_val.is_empty());
        let a11y_label: Option<String> = a11y_label_ref.map(str::to_string);
        let a11y_hint: Option<String> = a11y_opt
            .map(|first_val: &A11yProps| first_val.get_hint().as_str())
            .filter(|scale_val: &&str| !scale_val.is_empty())
            .map(str::to_string);
        let raw_key: Option<&str> = keys.get(&node_id.get_index()).map(String::as_str);
        let [stable_key, test_id, component_key, row_key, source_location]: [Option<String>; 5] =
            Self::resolve_extended_identity(raw_key, a11y_opt);
        let sensitive: bool =
            Self::is_sensitive_node(node, raw_key, test_id.as_deref(), a11y_label_ref);
        let input_disabled: bool = match node.get_kind() {
            NodeKind::Input(input_state) => input_state.get_disabled(),
            _ => false,
        };
        let disabled: bool =
            input_disabled || a11y_opt.map(A11yProps::get_disabled).unwrap_or(false);
        let mut was_redacted: bool = false;
        let (kind_str, text, placeholder, value): (
            &'static str,
            Option<String>,
            Option<String>,
            Option<String>,
        ) = match node.get_kind() {
            NodeKind::View => (KIND_VIEW, None, None, None),
            NodeKind::Text(blend_factor) => {
                if sensitive && !blend_factor.is_empty() {
                    was_redacted = true;
                    (
                        KIND_TEXT,
                        Some(AI_SCHEMA_REDACTED_VALUE.to_string()),
                        None,
                        None,
                    )
                } else {
                    (KIND_TEXT, Some(blend_factor.clone()), None, None)
                }
            }
            NodeKind::Input(input_element) => {
                let safe_val: String = if sensitive && !input_element.get_value().is_empty() {
                    was_redacted = true;
                    AI_SCHEMA_REDACTED_VALUE.to_string()
                } else {
                    input_element.get_value().clone()
                };
                if sensitive {
                    was_redacted = true;
                }
                (
                    KIND_INPUT,
                    None,
                    Some(input_element.get_placeholder().clone()),
                    Some(safe_val),
                )
            }
            NodeKind::Image(_) => (KIND_IMAGE, None, None, None),
            NodeKind::ScrollView => (KIND_SCROLL_VIEW, None, None, None),
            NodeKind::Canvas(_) => (KIND_CANVAS, None, None, None),
            NodeKind::Portal => (KIND_PORTAL, None, None, None),
            NodeKind::Fragment => (KIND_FRAGMENT, None, None, None),
        };
        if was_redacted {
            *redacted_count = redacted_count.saturating_add(1);
        }
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        let next_clip: Option<Rect> = if layout_state == AiLayoutState::Measured
            && matches!(layout.get_overflow(), Overflow::Hidden | Overflow::Scroll)
        {
            match eff_clip {
                Some(prev) => prev.intersect(screen_b),
                None => Some(screen_b),
            }
        } else {
            eff_clip
        };
        let can_descend: bool =
            include_children && max_depth.map(|limit: usize| depth < limit).unwrap_or(true);
        let child_count: usize = tree.child_count(node_id);
        let mut children: Vec<AiLayoutNode> = if can_descend {
            Vec::with_capacity(child_count)
        } else {
            Vec::new()
        };
        if can_descend {
            for child_id in tree.children_iter(node_id) {
                if let Some(child_node) = Self::build_layout_node_inner(
                    tree,
                    keys,
                    child_id,
                    (child_scroll, next_clip, scale_factor),
                    damage_ctx,
                    (self_visible, true, max_depth, depth + 1),
                    (paint_order, redacted_count),
                ) {
                    children.push(child_node);
                }
            }
        }
        let dpr: f32 = scale_factor.max(0.5);
        let physical_bounds: AiRect = if layout_state == AiLayoutState::Unmeasured {
            AiRect::default()
        } else {
            AiRect::new(
                screen_b.get_x() * dpr,
                screen_b.get_y() * dpr,
                screen_b.get_width() * dpr,
                screen_b.get_height() * dpr,
            )
        };
        let xform: Transform2D = paint.get_transform();
        let transform: AiTransformSummary = AiTransformSummary::new(
            xform.get_translate_x(),
            xform.get_translate_y(),
            xform.get_scale_x(),
            xform.get_scale_y(),
            xform.get_rotation_rad(),
        );
        let margin_e: Edges = layout.get_margin();
        let padding_e: Edges = layout.get_padding();
        let layout_constraints: AiLayoutConstraints = AiLayoutConstraints {
            width: Self::format_length(layout.get_width()),
            height: Self::format_length(layout.get_height()),
            min_width: Self::format_length(layout.get_min_width()),
            min_height: Self::format_length(layout.get_min_height()),
            max_width: Self::format_length(layout.get_max_width()),
            max_height: Self::format_length(layout.get_max_height()),
            margin: AiEdgesSummary::new(
                margin_e.get_top(),
                margin_e.get_right(),
                margin_e.get_bottom(),
                margin_e.get_left(),
            ),
            padding: AiEdgesSummary::new(
                padding_e.get_top(),
                padding_e.get_right(),
                padding_e.get_bottom(),
                padding_e.get_left(),
            ),
            row_gap: layout.get_row_gap(),
            column_gap: layout.get_column_gap(),
            flex_direction: Self::flex_direction_label(layout.get_flex_direction()).to_string(),
            flex_wrap: Self::flex_wrap_label(layout.get_flex_wrap()).to_string(),
            justify_content: Self::justify_content_label(layout.get_justify_content()).to_string(),
            align_items: Self::align_items_label(layout.get_align_items()).to_string(),
            align_self: Self::align_self_label(layout.get_align_self()).to_string(),
            flex_grow: layout.get_flex_grow(),
            flex_shrink: layout.get_flex_shrink(),
            grid_columns: layout.get_grid_columns(),
            physical_bounds,
        };
        let font: AiFontSummary = AiFontSummary {
            family: Self::font_family_label(text_style.get_family()).to_string(),
            font_size: text_style.get_font_size(),
            font_weight: Self::font_weight_label(text_style.get_weight()).to_string(),
            line_height: text_style.get_line_height(),
            letter_spacing: text_style.get_letter_spacing(),
            align: Self::text_align_label(text_style.get_align()).to_string(),
            overflow: Self::text_overflow_label(text_style.get_overflow()).to_string(),
            italic: text_style.get_italic(),
        };
        let virtual_list: Option<AiVirtualListMeta> =
            node.virtual_scroll_metrics()
                .map(|(v_scroll, v_total): (f32, f32)| {
                    AiVirtualListMeta::new(v_scroll, v_total, child_count)
                });
        let style_summary: AiStyleSummary = AiStyleSummary {
            display: Self::display_label(layout.get_display()).to_string(),
            position: Self::position_label(layout.get_position()).to_string(),
            overflow: Self::overflow_label(layout.get_overflow()).to_string(),
            z_index: layout.get_z_index(),
            opacity: paint.get_opacity(),
            background_hex: paint.background_color().map(Self::color_to_hex),
            border_width: paint.get_border().get_width(),
            border_hex: Self::color_to_hex(paint.get_border().get_color()),
            radius: paint.get_radius().get_top_left(),
            text_color_hex: Self::color_to_hex(text_style.get_color()),
            font_size: text_style.get_font_size(),
            font_weight: Self::font_weight_label(text_style.get_weight()).to_string(),
            cursor: Self::cursor_icon_label(paint.get_cursor()).to_string(),
        };
        let is_focused: bool = node.get_interaction().get_focused();
        let (paint_rect, damage_intersected, text_metrics, caret_selection, focus_ring): (
            Rect,
            bool,
            Option<AiTextMetricsSummary>,
            Option<AiCaretSelectionSummary>,
            Option<AiFocusRingSummary>,
        ) = if layout_state == AiLayoutState::Measured {
            let p_rect: Rect = Self::compute_paint_bounds(
                node,
                eff_raw_b,
                eff_scroll,
                &paint,
                text_style,
                (is_focused, scale_factor),
            );
            let dmg_hit: bool = if !visible {
                false
            } else if full_damage {
                true
            } else {
                damage_rects
                    .iter()
                    .any(|dmg: &Rect| dmg.intersect(p_rect).is_some())
            };
            let t_metrics: Option<AiTextMetricsSummary> = Self::compute_text_metrics(
                node,
                text_style,
                layout_box.get_content_bounds(),
                sensitive,
            );
            let caret_sel: Option<AiCaretSelectionSummary> = match node.get_kind() {
                NodeKind::Input(input_state) => Some(Self::compute_caret_selection(
                    tree,
                    node,
                    input_state,
                    text_style,
                    eff_scroll,
                    (is_focused, sensitive, scale_factor),
                )),
                _ => None,
            };
            let f_ring: Option<AiFocusRingSummary> =
                Self::compute_focus_ring(&paint, eff_raw_b, eff_scroll, is_focused);
            (p_rect, dmg_hit, t_metrics, caret_sel, f_ring)
        } else {
            (Rect::default(), false, None, None, None)
        };
        Some(AiLayoutNode {
            node_index: node_id.get_index(),
            generation: node_id.get_generation(),
            kind: kind_str.to_string(),
            role: Self::infer_role_label(node).to_string(),
            layout_state,
            stable_key,
            test_id,
            component_key,
            row_key,
            source_location,
            redacted: was_redacted,
            a11y_label,
            a11y_hint,
            disabled,
            text,
            placeholder,
            value,
            screen_bounds: AiRect::from_rect(screen_b),
            paint_bounds: AiRect::from_rect(paint_rect),
            damage_intersected,
            layout_bounds: AiRect::from_rect(eff_raw_b),
            content_size: AiRect::new(
                0.0,
                0.0,
                layout_box.get_content_size().get_width(),
                layout_box.get_content_size().get_height(),
            ),
            scroll_x: layout_box.get_scroll_offset().get_x(),
            scroll_y: layout_box.get_scroll_offset().get_y(),
            max_scroll_x,
            max_scroll_y,
            visible,
            interactive,
            hovered: node.get_interaction().get_hovered(),
            focused: is_focused,
            pressed: node.get_interaction().get_pressed(),
            paint_order: my_paint_order,
            pointer_events: Self::pointer_events_label(paint.get_pointer_events()).to_string(),
            hit_testable,
            clip_bounds: eff_clip.map(AiRect::from_rect),
            transform,
            layout_constraints,
            font,
            text_metrics,
            caret_selection,
            focus_ring,
            virtual_list,
            style: style_summary,
            children,
        })
    }

    /// Evaluates whether a raw `SceneNode` matches `selector` without allocating an `AiLayoutNode`.
    ///
    /// # Arguments
    ///
    /// - `&UiSelector` - Semantic selector to test.
    /// - `&SceneNode` - Live retained scene node.
    /// - `NodeId` - Handle of `node`.
    /// - `Option<&str>` - Optional explicit node reconciliation key.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the raw scene node matches `selector`.
    #[must_use]
    fn matches_scene_node(
        selector: &UiSelector,
        node: &SceneNode,
        node_id: NodeId,
        raw_key: Option<&str>,
    ) -> bool {
        let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
        let a11y_label: Option<&str> = a11y_opt
            .map(|alpha_val: &A11yProps| alpha_val.get_label().as_str())
            .filter(|source_val: &&str| !source_val.is_empty());
        match selector {
            UiSelector::ByText(expected) => {
                let (_, test_id): (Option<&str>, Option<&str>) =
                    Self::resolve_node_identity_refs(raw_key, a11y_opt);
                let sensitive: bool = Self::is_sensitive_node(node, raw_key, test_id, a11y_label);
                match node.get_kind() {
                    NodeKind::Text(blend_factor) => {
                        if sensitive && !blend_factor.is_empty() {
                            expected.as_str() == AI_SCHEMA_REDACTED_VALUE
                        } else {
                            blend_factor == expected
                        }
                    }
                    NodeKind::Input(input_state) => {
                        if sensitive && !input_state.get_value().is_empty() {
                            expected.as_str() == AI_SCHEMA_REDACTED_VALUE
                        } else {
                            input_state.get_value() == expected
                        }
                    }
                    _ => false,
                }
            }
            UiSelector::ByTextContains(sub) => {
                let (_, test_id): (Option<&str>, Option<&str>) =
                    Self::resolve_node_identity_refs(raw_key, a11y_opt);
                let sensitive: bool = Self::is_sensitive_node(node, raw_key, test_id, a11y_label);
                let text_match: bool = match node.get_kind() {
                    NodeKind::Text(time_step) => {
                        if sensitive && !time_step.is_empty() {
                            AI_SCHEMA_REDACTED_VALUE.contains(sub.as_str())
                        } else {
                            time_step.contains(sub.as_str())
                        }
                    }
                    NodeKind::Input(input_element) => {
                        let val_match: bool = if sensitive && !input_element.get_value().is_empty()
                        {
                            AI_SCHEMA_REDACTED_VALUE.contains(sub.as_str())
                        } else {
                            input_element.get_value().contains(sub.as_str())
                        };
                        val_match || input_element.get_placeholder().contains(sub.as_str())
                    }
                    _ => false,
                };
                text_match
                    || a11y_label
                        .map(|label_str: &str| label_str.contains(sub.as_str()))
                        .unwrap_or(false)
            }
            UiSelector::ByPlaceholder(expected) => match node.get_kind() {
                NodeKind::Input(input_val) => input_val.get_placeholder() == expected,
                _ => false,
            },
            UiSelector::ByInputValue(expected) => match node.get_kind() {
                NodeKind::Input(input_state_primary) => {
                    let (_, test_id): (Option<&str>, Option<&str>) =
                        Self::resolve_node_identity_refs(raw_key, a11y_opt);
                    let sensitive: bool =
                        Self::is_sensitive_node(node, raw_key, test_id, a11y_label);
                    if sensitive && !input_state_primary.get_value().is_empty() {
                        expected.as_str() == AI_SCHEMA_REDACTED_VALUE
                    } else {
                        input_state_primary.get_value() == expected
                    }
                }
                _ => false,
            },
            UiSelector::ByA11yLabel(expected) => a11y_label
                .map(|content_text: &str| content_text.eq_ignore_ascii_case(expected))
                .unwrap_or(false),
            UiSelector::ByRole(role_name) => {
                Self::infer_role_label(node).eq_ignore_ascii_case(role_name)
            }
            UiSelector::ByKind(kind_name) => {
                Self::node_kind_label(node).eq_ignore_ascii_case(kind_name)
            }
            UiSelector::ByNodeIndex(idx) => node_id.get_index() == *idx,
            UiSelector::ByTestId(expected) => {
                let (_, test_id): (Option<&str>, Option<&str>) =
                    Self::resolve_node_identity_refs(raw_key, a11y_opt);
                test_id == Some(expected.as_str())
            }
            UiSelector::ByStableKey(expected) => {
                let (stable_key, _): (Option<&str>, Option<&str>) =
                    Self::resolve_node_identity_refs(raw_key, a11y_opt);
                stable_key == Some(expected.as_str())
            }
            UiSelector::ByComponentKey(expected) => {
                let [_, _, comp_key, _, _]: [Option<&str>; 5] =
                    Self::resolve_extended_identity_refs(raw_key, a11y_opt);
                comp_key == Some(expected.as_str())
            }
            UiSelector::ByRowKey(expected) => {
                let [_, _, _, row_key, _]: [Option<&str>; 5] =
                    Self::resolve_extended_identity_refs(raw_key, a11y_opt);
                row_key == Some(expected.as_str())
            }
            UiSelector::Interactive => {
                let paint: PaintStyle = node.style_ref().get_paint();
                paint.get_cursor() == CursorIcon::Pointer
                    || node.get_interaction().get_focusable()
                    || matches!(node.get_kind(), NodeKind::Input(_))
                    || node
                        .get_handlers()
                        .handler_for(&EventKind::Click(Point::default()))
                        .is_some()
            }
            UiSelector::Nth { inner, .. } => {
                Self::matches_scene_node(inner, node, node_id, raw_key)
            }
            UiSelector::All(preds) => preds.iter().all(|point_val: &UiSelector| {
                Self::matches_scene_node(point_val, node, node_id, raw_key)
            }),
        }
    }

    /// Recursively traverses `SceneTree` directly and constructs `AiLayoutNode` only for matching visible nodes.
    ///
    /// # Arguments
    ///
    /// - `(&SceneTree, &HashMap<u32, String>, bool, &[Rect])` - Retained scene tree, key map, full-damage flag, and logical damage rects.
    /// - `&UiSelector` - Semantic selector to match.
    /// - `NodeId` - Current node handle.
    /// - `(Point, Option<Rect>, f32)` - `(scroll_offset, parent_clip, scale_factor)`.
    /// - `(Option<usize>, Option<usize>)` - `(max_matches, max_subtree_depth)`.
    /// - `&mut u32` - Shared visible paint order counter preserving exact snapshot parity.
    /// - `&mut Vec<AiLayoutNode>` - Output matched node buffer.
    fn collect_direct_scene_matches(
        scene_ctx: (&SceneTree, &HashMap<u32, String>, bool, &[Rect]),
        selector: &UiSelector,
        node_id: NodeId,
        geom_ctx: (Point, Option<Rect>, f32),
        limits: (Option<usize>, Option<usize>),
        paint_order: &mut u32,
        out: &mut Vec<AiLayoutNode>,
    ) {
        let (tree, keys, full_damage, damage_rects): (
            &SceneTree,
            &HashMap<u32, String>,
            bool,
            &[Rect],
        ) = scene_ctx;
        let (max_matches, max_depth): (Option<usize>, Option<usize>) = limits;
        if let Some(limit) = max_matches
            && out.len() >= limit
        {
            return;
        }
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let (scroll_offset, parent_clip, scale_factor): (Point, Option<Rect>, f32) = geom_ctx;
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        let self_visible: bool = layout.get_display() != Display::None && paint.get_opacity() > 0.0;
        if !self_visible {
            return;
        }
        let my_paint_order: u32 = *paint_order;
        *paint_order = my_paint_order.saturating_add(1);
        let is_top_layer: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        let eff_scroll: Point = if is_top_layer {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let eff_clip: Option<Rect> = if is_top_layer { None } else { parent_clip };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw_b: Rect = layout_box.get_bounds();
        let unmeasured_hint: bool = Self::has_unmeasured_hint(node.a11y_props_ref());
        let visible: bool = !unmeasured_hint && raw_b.get_width() > 0.0 && raw_b.get_height() > 0.0;
        let screen_b: Rect = Rect::new(
            raw_b.get_x() - eff_scroll.get_x(),
            raw_b.get_y() - eff_scroll.get_y(),
            raw_b.get_width(),
            raw_b.get_height(),
        );
        let raw_key: Option<&str> = keys.get(&node_id.get_index()).map(String::as_str);
        if visible && Self::matches_scene_node(selector, node, node_id, raw_key) {
            let mut sub_order: u32 = my_paint_order;
            let mut dummy_redacted: usize = 0;
            if let Some(matched) = Self::build_layout_node_inner(
                tree,
                keys,
                node_id,
                (eff_scroll, eff_clip, scale_factor),
                (full_damage, damage_rects),
                (true, true, max_depth, 0),
                (&mut sub_order, &mut dummy_redacted),
            ) {
                out.push(matched);
            }
            if let Some(limit) = max_matches
                && out.len() >= limit
            {
                return;
            }
        }
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        let next_clip: Option<Rect> =
            if visible && matches!(layout.get_overflow(), Overflow::Hidden | Overflow::Scroll) {
                match eff_clip {
                    Some(prev) => prev.intersect(screen_b),
                    None => Some(screen_b),
                }
            } else {
                eff_clip
            };
        for child_id in tree.children_iter(node_id) {
            Self::collect_direct_scene_matches(
                (tree, keys, full_damage, damage_rects),
                selector,
                child_id,
                (child_scroll, next_clip, scale_factor),
                limits,
                paint_order,
                out,
            );
            if let Some(limit) = max_matches
                && out.len() >= limit
            {
                return;
            }
        }
    }

    /// Recursively checks whether at least `target_count` visible nodes match `selector` without allocating `AiLayoutNode`s.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&HashMap<u32, String>` - Pre-collected reconciliation key map.
    /// - `&UiSelector` - Semantic selector to match.
    /// - `NodeId` - Current node handle.
    /// - `usize` - Number of matches required before early exit.
    /// - `&mut usize` - Running match counter.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` as soon as `*found >= target_count`.
    fn has_direct_scene_match(
        tree: &SceneTree,
        keys: &HashMap<u32, String>,
        selector: &UiSelector,
        node_id: NodeId,
        target_count: usize,
        found: &mut usize,
    ) -> bool {
        let Some(node) = tree.get_node(node_id) else {
            return false;
        };
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        if layout.get_display() == Display::None || paint.get_opacity() <= 0.0 {
            return false;
        }
        let raw_b: Rect = node.get_layout_box().get_bounds();
        let unmeasured_hint: bool = Self::has_unmeasured_hint(node.a11y_props_ref());
        let visible: bool = !unmeasured_hint && raw_b.get_width() > 0.0 && raw_b.get_height() > 0.0;
        let raw_key: Option<&str> = keys.get(&node_id.get_index()).map(String::as_str);
        if visible && Self::matches_scene_node(selector, node, node_id, raw_key) {
            *found += 1;
            if *found >= target_count {
                return true;
            }
        }
        for child_id in tree.children_iter(node_id) {
            if Self::has_direct_scene_match(tree, keys, selector, child_id, target_count, found) {
                return true;
            }
        }
        false
    }

    /// Returns `true` when at least one visible node matches `selector` without constructing any `AiLayoutNode`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `&UiSelector` - Semantic UI selector.
    ///
    /// # Returns
    ///
    /// - `bool` - Existence flag honoring `UiSelector::Nth` and privacy redaction.
    #[must_use]
    pub fn exists_direct(app: &App, selector: &UiSelector) -> bool {
        let target_count: usize = match selector {
            UiSelector::Nth { index, .. } => index.saturating_add(1),
            _ => 1,
        };
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut found: usize = 0;
                Self::has_direct_scene_match(
                    tree,
                    &keys,
                    selector,
                    tree.get_root(),
                    target_count,
                    &mut found,
                )
            },
            false,
        )
    }

    /// Queries only the first visible node matching `selector` directly over `SceneTree`, stopping immediately on match.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `&UiSelector` - Semantic UI selector.
    ///
    /// # Returns
    ///
    /// - `Option<AiLayoutNode>` - First matching inspected node honoring `UiSelector::Nth`.
    #[must_use]
    pub fn query_first_direct(app: &App, selector: &UiSelector) -> Option<AiLayoutNode> {
        let limit: usize = match selector {
            UiSelector::Nth { index, .. } => index.saturating_add(1),
            _ => 1,
        };
        let scale: f32 = app.get_window_state().get_scale_factor();
        let (full_dmg, dmg_arr, dmg_len): (bool, [Rect; 8], usize) =
            Self::logical_damage_rects(app);
        let dmg_slice: &[Rect] = &dmg_arr[..dmg_len];
        let mut all: Vec<AiLayoutNode> = app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut matches: Vec<AiLayoutNode> = Vec::with_capacity(limit);
                let mut paint_order: u32 = 1;
                Self::collect_direct_scene_matches(
                    (tree, &keys, full_dmg, dmg_slice),
                    selector,
                    tree.get_root(),
                    (Point::new(0.0, 0.0), None, scale),
                    (Some(limit), None),
                    &mut paint_order,
                    &mut matches,
                );
                matches
            },
            Vec::new(),
        );
        if let UiSelector::Nth { index, .. } = selector {
            all.drain(..).nth(*index)
        } else {
            all.into_iter().next()
        }
    }

    /// Queries all visible nodes matching `selector` directly over `SceneTree` without building a full `AiRuntimeSnapshot`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `&UiSelector` - Semantic UI selector.
    ///
    /// # Returns
    ///
    /// - `Vec<AiLayoutNode>` - Matching inspected nodes honoring `UiSelector::Nth` and privacy redaction.
    #[must_use]
    pub fn query_nodes_direct(app: &App, selector: &UiSelector) -> Vec<AiLayoutNode> {
        let max_matches: Option<usize> = match selector {
            UiSelector::Nth { index, .. } => Some(index.saturating_add(1)),
            _ => None,
        };
        let scale: f32 = app.get_window_state().get_scale_factor();
        let (full_dmg, dmg_arr, dmg_len): (bool, [Rect; 8], usize) =
            Self::logical_damage_rects(app);
        let dmg_slice: &[Rect] = &dmg_arr[..dmg_len];
        let mut all: Vec<AiLayoutNode> = app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut matches: Vec<AiLayoutNode> = Vec::new();
                let mut paint_order: u32 = 1;
                Self::collect_direct_scene_matches(
                    (tree, &keys, full_dmg, dmg_slice),
                    selector,
                    tree.get_root(),
                    (Point::new(0.0, 0.0), None, scale),
                    (max_matches, None),
                    &mut paint_order,
                    &mut matches,
                );
                matches
            },
            Vec::new(),
        );
        if let UiSelector::Nth { index, .. } = selector {
            return all.drain(..).nth(*index).into_iter().collect();
        }
        all
    }

    /// Scans `SceneTree` directly for layout anomalies without allocating an `AiLayoutNode` tree or per-node scratch vectors.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current node handle.
    /// - `Point` - Accumulated ancestor scroll offset.
    /// - `f32` - Active logical viewport width.
    /// - `(bool, bool)` - `(ancestor_displayed, ancestor_scroll_clipped)` traversal flags.
    /// - `&mut Vec<(u32, AiRect)>` - Reusable sibling text-bounds scratch stack.
    /// - `&mut Vec<AiLayoutAnomaly>` - Output anomaly list.
    fn detect_anomalies_direct(
        tree: &SceneTree,
        node_id: NodeId,
        scroll_offset: Point,
        viewport_w: f32,
        ancestor_flags: (bool, bool),
        text_scratch: &mut Vec<(u32, AiRect)>,
        out: &mut Vec<AiLayoutAnomaly>,
    ) {
        let (ancestor_displayed, ancestor_scroll_clipped): (bool, bool) = ancestor_flags;
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        let displayed: bool = ancestor_displayed
            && layout.get_display() != Display::None
            && paint.get_opacity() > 0.0;
        let is_top_layer: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        let eff_scroll: Point = if is_top_layer {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw_b: Rect = layout_box.get_bounds();
        let rect_bounds: AiRect = AiRect::new(
            raw_b.get_x() - eff_scroll.get_x(),
            raw_b.get_y() - eff_scroll.get_y(),
            raw_b.get_width(),
            raw_b.get_height(),
        );
        let visible: bool =
            displayed && rect_bounds.get_width() > 0.0 && rect_bounds.get_height() > 0.0;
        let kind_str: &'static str = Self::node_kind_label(node);
        if visible && !ancestor_scroll_clipped && rect_bounds.right() > viewport_w + 2.0 {
            out.push(AiLayoutAnomaly::new(
                AiAnomalyKind::HorizontalOverflow,
                node_id.get_index(),
                format!(
                    "Node #{} ({}) overflows viewport right edge ({:.1} > {:.1})",
                    node_id.get_index(),
                    kind_str,
                    rect_bounds.right(),
                    viewport_w
                ),
                rect_bounds,
            ));
        }
        if visible && !ancestor_scroll_clipped && rect_bounds.get_x() < -2.0 {
            out.push(AiLayoutAnomaly::new(
                AiAnomalyKind::NegativeBounds,
                node_id.get_index(),
                format!(
                    "Node #{} ({}) extends past viewport left edge (x={:.1})",
                    node_id.get_index(),
                    kind_str,
                    rect_bounds.get_x()
                ),
                rect_bounds,
            ));
        }
        let is_content_node: bool = match node.get_kind() {
            NodeKind::Input(_) | NodeKind::Canvas(_) | NodeKind::Image(_) => true,
            NodeKind::Text(blend_factor) => !blend_factor.trim().is_empty(),
            _ => false,
        };
        if displayed
            && is_content_node
            && (rect_bounds.get_width() <= 0.0 || rect_bounds.get_height() <= 0.0)
        {
            out.push(AiLayoutAnomaly::new(
                AiAnomalyKind::ZeroSizeVisible,
                node_id.get_index(),
                format!(
                    "Displayed {} node #{} collapsed to {:.1}x{:.1}px",
                    kind_str,
                    node_id.get_index(),
                    rect_bounds.get_width(),
                    rect_bounds.get_height()
                ),
                rect_bounds,
            ));
        }
        let child_count: usize = tree.child_count(node_id);
        if child_count == 0 {
            return;
        }
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        if child_count >= 2 {
            let mark: usize = text_scratch.len();
            for child_id in tree.children_iter(node_id) {
                if let Some(child) = tree.get_node(child_id)
                    && matches!(child.get_kind(), NodeKind::Text(_))
                {
                    let computed_style: &Style = child.style_ref();
                    let layout_style: LayoutStyle = computed_style.get_layout();
                    let flag_value: bool = displayed
                        && layout_style.get_display() != Display::None
                        && computed_style.get_paint().get_opacity() > 0.0;
                    if flag_value {
                        let cb_raw: Rect = child.get_layout_box().get_bounds();
                        let cs: Point = if layout_style.get_position() == Position::Fixed {
                            Point::new(0.0, 0.0)
                        } else {
                            child_scroll
                        };
                        let region_bounds: AiRect = AiRect::new(
                            cb_raw.get_x() - cs.get_x(),
                            cb_raw.get_y() - cs.get_y(),
                            cb_raw.get_width(),
                            cb_raw.get_height(),
                        );
                        if region_bounds.get_width() > 0.0 && region_bounds.get_height() > 0.0 {
                            text_scratch.push((child_id.get_index(), region_bounds));
                        }
                    }
                }
            }
            let end: usize = text_scratch.len();
            for item_index in mark..end {
                let (idx_a, alpha_val): (u32, AiRect) = text_scratch[item_index];
                for &(idx_c, char_item) in text_scratch[(item_index + 1)..end].iter() {
                    let ix0: f32 = alpha_val.get_x().max(char_item.get_x());
                    let iy0: f32 = alpha_val.get_y().max(char_item.get_y());
                    let ix1: f32 = alpha_val.right().min(char_item.right());
                    let iy1: f32 = alpha_val.bottom().min(char_item.bottom());
                    if (ix1 - ix0) > 2.0 && (iy1 - iy0) > 2.0 {
                        out.push(AiLayoutAnomaly::new(
                            AiAnomalyKind::TextOverlap,
                            idx_c,
                            format!(
                                "Sibling text nodes #{} and #{} overlap by {:.1}x{:.1}px",
                                idx_a,
                                idx_c,
                                ix1 - ix0,
                                iy1 - iy0
                            ),
                            char_item,
                        ));
                    }
                }
            }
            text_scratch.truncate(mark);
        }
        let next_scroll_clipped: bool = ancestor_scroll_clipped
            || (layout.get_overflow() == Overflow::Scroll
                && rect_bounds.get_width() > 0.0
                && rect_bounds.right() <= viewport_w + 2.0
                && rect_bounds.get_x() >= -2.0);
        for child_id in tree.children_iter(node_id) {
            Self::detect_anomalies_direct(
                tree,
                child_id,
                child_scroll,
                viewport_w,
                (displayed, next_scroll_clipped),
                text_scratch,
                out,
            );
        }
    }

    /// Scans `node` recursively to detect viewport overflow, negative bounds, zero-size visible content, and sibling text overlaps.
    ///
    /// # Arguments
    ///
    /// - `&AiLayoutNode` - Subtree root to audit.
    /// - `f32` - Active logical viewport width.
    /// - `bool` - Whether all ancestors are displayed with non-zero opacity.
    /// - `bool` - Whether an in-bounds `Overflow::Scroll` ancestor clips horizontal overflow.
    /// - `&mut Vec<AiLayoutAnomaly>` - Output anomaly list.
    fn detect_anomalies(
        node: &AiLayoutNode,
        viewport_w: f32,
        ancestor_displayed: bool,
        ancestor_scroll_clipped: bool,
        out: &mut Vec<AiLayoutAnomaly>,
    ) {
        let rect_bounds: AiRect = node.get_screen_bounds();
        let style: &AiStyleSummary = node.get_style();
        let displayed: bool =
            ancestor_displayed && style.get_display() != DISPLAY_NONE && style.get_opacity() > 0.0;
        if node.get_visible() && !ancestor_scroll_clipped && rect_bounds.right() > viewport_w + 2.0
        {
            out.push(AiLayoutAnomaly::new(
                AiAnomalyKind::HorizontalOverflow,
                node.get_node_index(),
                format!(
                    "Node #{} ({}) overflows viewport right edge ({:.1} > {:.1})",
                    node.get_node_index(),
                    node.get_kind(),
                    rect_bounds.right(),
                    viewport_w
                ),
                rect_bounds,
            ));
        }
        if node.get_visible() && !ancestor_scroll_clipped && rect_bounds.get_x() < -2.0 {
            out.push(AiLayoutAnomaly::new(
                AiAnomalyKind::NegativeBounds,
                node.get_node_index(),
                format!(
                    "Node #{} ({}) extends past viewport left edge (x={:.1})",
                    node.get_node_index(),
                    node.get_kind(),
                    rect_bounds.get_x()
                ),
                rect_bounds,
            ));
        }
        let is_content_node: bool = node.get_kind() == KIND_INPUT
            || node.get_kind() == KIND_CANVAS
            || node.get_kind() == KIND_IMAGE
            || (node.get_kind() == KIND_TEXT
                && node
                    .text_value()
                    .map(|label_str: &str| !label_str.trim().is_empty())
                    .unwrap_or(false));
        if displayed
            && is_content_node
            && (rect_bounds.get_width() <= 0.0 || rect_bounds.get_height() <= 0.0)
        {
            out.push(AiLayoutAnomaly::new(
                AiAnomalyKind::ZeroSizeVisible,
                node.get_node_index(),
                format!(
                    "Displayed {} node #{} collapsed to {:.1}x{:.1}px",
                    node.get_kind(),
                    node.get_node_index(),
                    rect_bounds.get_width(),
                    rect_bounds.get_height()
                ),
                rect_bounds,
            ));
        }
        if node.get_children().len() >= 2 {
            let text_children: Vec<&AiLayoutNode> = node
                .get_children()
                .iter()
                .filter(|char_item: &&AiLayoutNode| {
                    char_item.get_visible() && char_item.get_kind() == KIND_TEXT
                })
                .collect();
            for item_index in 0..text_children.len() {
                let region_bounds: AiRect = text_children[item_index].get_screen_bounds();
                for inner_index in (item_index + 1)..text_children.len() {
                    let color_item: AiRect = text_children[inner_index].get_screen_bounds();
                    let ix0: f32 = region_bounds.get_x().max(color_item.get_x());
                    let iy0: f32 = region_bounds.get_y().max(color_item.get_y());
                    let ix1: f32 = region_bounds.right().min(color_item.right());
                    let iy1: f32 = region_bounds.bottom().min(color_item.bottom());
                    if (ix1 - ix0) > 2.0 && (iy1 - iy0) > 2.0 {
                        out.push(AiLayoutAnomaly::new(
                            AiAnomalyKind::TextOverlap,
                            text_children[inner_index].get_node_index(),
                            format!(
                                "Sibling text nodes #{} and #{} overlap by {:.1}x{:.1}px",
                                text_children[item_index].get_node_index(),
                                text_children[inner_index].get_node_index(),
                                ix1 - ix0,
                                iy1 - iy0
                            ),
                            color_item,
                        ));
                    }
                }
            }
        }
        let next_scroll_clipped: bool = ancestor_scroll_clipped
            || (style.get_overflow() == OVERFLOW_SCROLL
                && rect_bounds.get_width() > 0.0
                && rect_bounds.right() <= viewport_w + 2.0
                && rect_bounds.get_x() >= -2.0);
        for child in node.get_children().iter() {
            Self::detect_anomalies(child, viewport_w, displayed, next_scroll_clipped, out);
        }
    }

    /// Captures a snapshot using an explicit schema version tag (`euv.ai.schema.v1` or `euv.ai.schema.v2`).
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `bool` - Whether to include the full recursive `layout_tree`.
    /// - `Option<&AiAppHooks>` - Optional host route/theme/game telemetry hooks.
    /// - `&str` - Schema version string (`AI_SCHEMA_PROTOCOL_VERSION` or `AI_SCHEMA_V2_PROTOCOL_VERSION`).
    ///
    /// # Returns
    ///
    /// - `AiRuntimeSnapshot` - Complete serializable runtime & layout snapshot.
    #[must_use]
    fn snapshot_versioned(
        app: &App,
        include_layout_tree: bool,
        hooks: Option<&AiAppHooks>,
        schema_ver: &str,
    ) -> AiRuntimeSnapshot {
        let ws: WindowState = app.get_window_state();
        let stats: FrameStats = app.get_renderer().get_last_stats();
        let active_route: Option<String> = hooks.and_then(AiAppHooks::read_route);
        let active_scheme: Option<String> = hooks.and_then(AiAppHooks::read_scheme);
        let game_stats: Option<Value> = hooks.and_then(AiAppHooks::read_game_stats);
        let visible_fullscreen_portals: usize = app
            .get_scene()
            .with_read(Self::count_visible_fullscreen_portals, 0);
        let win_info: AiWindowInfo = AiWindowInfo {
            window_id: ws.get_id().get_value(),
            title: app.get_config().get_window().get_title().clone(),
            logical_width: ws.get_logical_width(),
            logical_height: ws.get_logical_height(),
            physical_width: ws.get_physical_width(),
            physical_height: ws.get_physical_height(),
            scale_factor: ws.get_scale_factor(),
            breakpoint: Self::breakpoint_label(ws.breakpoint()).to_string(),
            theme_mode: Self::theme_mode_label(app.get_context().theme_mode()).to_string(),
            active_route,
            active_scheme,
            focused: ws.get_focused(),
            immersive_fullscreen: app.is_immersive_fullscreen(),
            window_fullscreen_mode: Self::fullscreen_mode_label(ws.get_fullscreen()).to_string(),
            visible_fullscreen_portals,
        };
        let (full_dmg, dmg_arr, dmg_len): (bool, [Rect; 8], usize) =
            Self::logical_damage_rects(app);
        let dmg_slice: &[Rect] = &dmg_arr[..dmg_len];
        let (live_count, rev, focus_mgr, root_tree, redacted_count, direct_anomalies): (
            usize,
            u64,
            FocusManager,
            Option<AiLayoutNode>,
            usize,
            Vec<AiLayoutAnomaly>,
        ) = app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut redacted: usize = 0;
                let mut anomalies: Vec<AiLayoutAnomaly> = Vec::new();
                let root_node: Option<AiLayoutNode> = if include_layout_tree {
                    let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                    let mut paint_order: u32 = 1;
                    Self::build_layout_node_inner(
                        tree,
                        &keys,
                        tree.get_root(),
                        (Point::new(0.0, 0.0), None, ws.get_scale_factor()),
                        (full_dmg, dmg_slice),
                        (true, true, None, 0),
                        (&mut paint_order, &mut redacted),
                    )
                } else {
                    let mut text_scratch: Vec<(u32, AiRect)> = Vec::with_capacity(16);
                    Self::detect_anomalies_direct(
                        tree,
                        tree.get_root(),
                        Point::new(0.0, 0.0),
                        ws.get_logical_width(),
                        (true, false),
                        &mut text_scratch,
                        &mut anomalies,
                    );
                    None
                };
                (
                    tree.live_node_count(),
                    tree.get_revision(),
                    tree.get_focus(),
                    root_node,
                    redacted,
                    anomalies,
                )
            },
            (0, 0, FocusManager::default(), None, 0, Vec::new()),
        );
        let measured_fps: f32 = app.get_context().live_fps();
        let frame_time_ms: f32 =
            (app.get_frame_clock().get_delta_secs() * 1000.0 * 100.0).round() * 0.01;
        let frame_id: u64 = stats.get_frame_index();
        let perf_info: AiPerfInfo = AiPerfInfo {
            frame_index: frame_id,
            active_mode: Self::render_mode_label(stats.get_active_mode()).to_string(),
            active_backend: Self::graphics_backend_label(stats.get_active_backend()).to_string(),
            measured_fps,
            frame_time_ms,
            fps_limit: app.fps_limit(),
            has_active_animations: app.has_active_animations(),
            layout_nodes: stats.get_layout_nodes(),
            layout_skipped: stats.get_layout_skipped(),
            draw_commands: stats.get_draw_commands(),
            draw_batches: stats.get_draw_batches(),
            pixels_shaded: stats.get_pixels_shaded(),
            frame_hash: stats.get_frame_hash(),
            live_node_count: live_count,
            scene_revision: rev,
        };
        let rstats: ReactiveStats = ReactiveRuntime::global_stats();
        let reactive_info: AiReactiveInfo = AiReactiveInfo::new(
            rstats.get_live_signals(),
            rstats.get_live_memos(),
            rstats.get_live_effects(),
            rstats.get_live_scopes(),
            rstats.get_clock(),
        );
        let ptr_pos: Point = app.get_input_state().get_pointer_position();
        let interaction: AiInteractionInfo = AiInteractionInfo::new(
            focus_mgr
                .hovered_node()
                .map(|target_node_id: NodeId| target_node_id.get_index()),
            focus_mgr
                .focused_node()
                .map(|element_id: NodeId| element_id.get_index()),
            focus_mgr
                .pressed_node()
                .map(|item_count: NodeId| item_count.get_index()),
            Self::cursor_icon_label(app.get_last_cursor()).to_string(),
            ptr_pos.get_x(),
            ptr_pos.get_y(),
        );
        let caps: PlatformCapabilities = app.platform_capabilities();
        let a11y_nodes: Vec<AiA11yNode> = Self::accessibility_tree(app);
        let protocols: Vec<String> = app
            .get_services()
            .get_protocols()
            .get_registrations()
            .iter()
            .map(|red_val: &ProtocolRegistration| red_val.get_scheme().clone())
            .collect();
        let runtime_meta: AiRuntimeMeta = AiRuntimeMeta::new(
            Self::platform_kind_label(app.platform_kind()).to_string(),
            caps.get_hardware_gpu(),
            caps.get_touch(),
            protocols,
            a11y_nodes.len(),
        );
        let mut anomalies: Vec<AiLayoutAnomaly> = direct_anomalies;
        if let Some(root_ref) = root_tree.as_ref() {
            Self::detect_anomalies(
                root_ref,
                ws.get_logical_width(),
                true,
                false,
                &mut anomalies,
            );
        }
        AiRuntimeSnapshot {
            protocol_version: schema_ver.to_string(),
            schema_version: schema_ver.to_string(),
            frame_id,
            scene_revision: rev,
            redacted_field_count: redacted_count,
            window: win_info,
            performance: perf_info,
            reactive: reactive_info,
            interaction,
            runtime: runtime_meta,
            game_stats,
            accessibility_tree: a11y_nodes,
            layout_tree: root_tree,
            anomalies,
        }
    }

    /// Captures a complete v1 `AiRuntimeSnapshot` from a live `App` without custom host hooks.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `bool` - Whether to include the full recursive `layout_tree`.
    ///
    /// # Returns
    ///
    /// - `AiRuntimeSnapshot` - Complete serializable runtime & layout snapshot.
    #[must_use]
    pub fn snapshot(app: &App, include_layout_tree: bool) -> AiRuntimeSnapshot {
        Self::snapshot_with_hooks(app, include_layout_tree, None)
    }

    /// Captures a complete v1 `AiRuntimeSnapshot` enriched with optional host `AiAppHooks` telemetry.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `bool` - Whether to include the full recursive `layout_tree`.
    /// - `Option<&AiAppHooks>` - Optional host route/theme/game telemetry hooks.
    ///
    /// # Returns
    ///
    /// - `AiRuntimeSnapshot` - Complete serializable runtime, reactive, A11y, game, & layout snapshot.
    #[must_use]
    pub fn snapshot_with_hooks(
        app: &App,
        include_layout_tree: bool,
        hooks: Option<&AiAppHooks>,
    ) -> AiRuntimeSnapshot {
        Self::snapshot_versioned(app, include_layout_tree, hooks, AI_SCHEMA_PROTOCOL_VERSION)
    }

    /// Captures a complete AI Schema v2 (`euv.ai.schema.v2`) runtime & layout snapshot.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `bool` - Whether to include the full recursive `layout_tree`.
    /// - `Option<&AiAppHooks>` - Optional host route/theme/game telemetry hooks.
    ///
    /// # Returns
    ///
    /// - `AiRuntimeSnapshot` - Complete v2 runtime snapshot with `frame_id`, `scene_revision`, `layout_state`, and redaction counts.
    #[must_use]
    pub fn snapshot_v2(
        app: &App,
        include_layout_tree: bool,
        hooks: Option<&AiAppHooks>,
    ) -> AiRuntimeSnapshot {
        Self::snapshot_versioned(
            app,
            include_layout_tree,
            hooks,
            AI_SCHEMA_V2_PROTOCOL_VERSION,
        )
    }

    /// Collects the separated semantic/logical tree (`Vec<AiLogicalNode>`) directly from `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `Vec<AiLogicalNode>` - Pre-order list of logical/semantic nodes with stable keys and source locations.
    #[must_use]
    pub fn logical_tree(app: &App) -> Vec<AiLogicalNode> {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut out: Vec<AiLogicalNode> = Vec::new();
                Self::collect_logical_nodes(tree, &keys, tree.get_root(), None, true, &mut out);
                out
            },
            Vec::new(),
        )
    }

    /// Recursively appends `AiLogicalNode` records in pre-order traversal.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&HashMap<u32, String>` - Pre-collected reconciliation key map.
    /// - `NodeId` - Current node handle.
    /// - `Option<u32>` - Parent arena index.
    /// - `bool` - Whether all ancestors are displayed.
    /// - `&mut Vec<AiLogicalNode>` - Output logical node buffer.
    fn collect_logical_nodes(
        tree: &SceneTree,
        keys: &HashMap<u32, String>,
        node_id: NodeId,
        parent_index: Option<u32>,
        ancestor_displayed: bool,
        out: &mut Vec<AiLogicalNode>,
    ) {
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let layout: LayoutStyle = node.style_ref().get_layout();
        let raw_b: Rect = node.get_layout_box().get_bounds();
        let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
        let self_displayed: bool = ancestor_displayed && layout.get_display() != Display::None;
        let layout_state: AiLayoutState = if !self_displayed
            || Self::has_unmeasured_hint(a11y_opt)
            || (raw_b.get_width() <= 0.0
                && raw_b.get_height() <= 0.0
                && (node.get_dirty().intersects(DIRTY_LAYOUT)
                    || matches!(node.get_kind(), NodeKind::Portal)))
        {
            AiLayoutState::Unmeasured
        } else {
            AiLayoutState::Measured
        };
        let raw_key: Option<&str> = keys.get(&node_id.get_index()).map(String::as_str);
        let [stable_key, test_id, component_key, row_key, source_location]: [Option<String>; 5] =
            Self::resolve_extended_identity(raw_key, a11y_opt);
        let children_indices: Vec<u32> = tree
            .children_iter(node_id)
            .map(|target_node_id: NodeId| target_node_id.get_index())
            .collect();
        out.push(AiLogicalNode {
            node_index: node_id.get_index(),
            generation: node_id.get_generation(),
            parent_index,
            stable_key,
            test_id,
            component_key,
            row_key,
            role: Self::infer_role_label(node).to_string(),
            source_location,
            layout_state,
            children_indices,
        });
        for child_id in tree.children_iter(node_id) {
            Self::collect_logical_nodes(
                tree,
                keys,
                child_id,
                Some(node_id.get_index()),
                self_displayed,
                out,
            );
        }
    }

    /// Collects the separated paint/clip/z-order tree (`Vec<AiPaintNode>`) directly from `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `Vec<AiPaintNode>` - Pre-order list of paint-layer nodes.
    #[must_use]
    pub fn paint_tree(app: &App) -> Vec<AiPaintNode> {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut out: Vec<AiPaintNode> = Vec::new();
                let mut order: u32 = 1;
                Self::collect_paint_nodes(
                    (tree, &keys),
                    tree.get_root(),
                    Point::new(0.0, 0.0),
                    None,
                    true,
                    &mut order,
                    &mut out,
                );
                out
            },
            Vec::new(),
        )
    }

    /// Recursively collects `AiPaintNode` records in frame paint order.
    ///
    /// # Arguments
    ///
    /// - `(&SceneTree, &HashMap<u32, String>)` - Retained scene tree and pre-collected reconciliation key map.
    /// - `NodeId` - Current node handle.
    /// - `Point` - Accumulated ancestor scroll offset.
    /// - `Option<Rect>` - Effective ancestor clip rectangle.
    /// - `bool` - Whether all ancestors are visible.
    /// - `&mut u32` - Monotonic paint order counter.
    /// - `&mut Vec<AiPaintNode>` - Output paint node buffer.
    fn collect_paint_nodes(
        scene_ctx: (&SceneTree, &HashMap<u32, String>),
        node_id: NodeId,
        scroll_offset: Point,
        parent_clip: Option<Rect>,
        ancestor_visible: bool,
        paint_order: &mut u32,
        out: &mut Vec<AiPaintNode>,
    ) {
        let (tree, keys): (&SceneTree, &HashMap<u32, String>) = scene_ctx;
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        let self_visible: bool =
            ancestor_visible && layout.get_display() != Display::None && paint.get_opacity() > 0.0;
        if !self_visible {
            return;
        }
        let is_top_layer: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        let eff_scroll: Point = if is_top_layer {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let eff_clip: Option<Rect> = if is_top_layer { None } else { parent_clip };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw_b: Rect = layout_box.get_bounds();
        let unmeasured: bool = Self::has_unmeasured_hint(node.a11y_props_ref());
        let screen_b: Rect = if unmeasured {
            Rect::default()
        } else {
            Rect::new(
                raw_b.get_x() - eff_scroll.get_x(),
                raw_b.get_y() - eff_scroll.get_y(),
                raw_b.get_width(),
                raw_b.get_height(),
            )
        };
        let my_order: u32 = *paint_order;
        *paint_order = my_order.saturating_add(1);
        let positive: bool =
            !unmeasured && screen_b.get_width() > 0.0 && screen_b.get_height() > 0.0;
        let visible_after_clip: bool = positive
            && match eff_clip {
                Some(char_item) => char_item.intersect(screen_b).is_some(),
                None => true,
            };
        let raw_key: Option<&str> = keys.get(&node_id.get_index()).map(String::as_str);
        let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
        let a11y_label: Option<&str> = a11y_opt
            .map(|alpha_val: &A11yProps| alpha_val.get_label().as_str())
            .filter(|source_val: &&str| !source_val.is_empty());
        let (_, test_id): (Option<&str>, Option<&str>) =
            Self::resolve_node_identity_refs(raw_key, a11y_opt);
        let redacted: bool = Self::is_sensitive_node(node, raw_key, test_id, a11y_label);
        out.push(AiPaintNode {
            node_index: node_id.get_index(),
            paint_order: my_order,
            z_index: layout.get_z_index(),
            is_top_layer,
            screen_bounds: AiRect::from_rect(screen_b),
            clip_bounds: eff_clip.map(AiRect::from_rect),
            visible_after_clip,
            opacity: paint.get_opacity(),
            pointer_events: Self::pointer_events_label(paint.get_pointer_events()).to_string(),
            redacted,
        });
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        let next_clip: Option<Rect> =
            if positive && matches!(layout.get_overflow(), Overflow::Hidden | Overflow::Scroll) {
                match eff_clip {
                    Some(prev) => prev.intersect(screen_b),
                    None => Some(screen_b),
                }
            } else {
                eff_clip
            };
        for child_id in tree.children_iter(node_id) {
            Self::collect_paint_nodes(
                (tree, keys),
                child_id,
                child_scroll,
                next_clip,
                true,
                paint_order,
                out,
            );
        }
    }

    /// Collects all visible sensitive node rectangles requiring screenshot pixel masking and auditable markers.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `Vec<AiRedactedRegion>` - Auditable list of masked regions in logical and physical pixel coordinates.
    #[must_use]
    pub fn collect_redacted_regions(app: &App) -> Vec<AiRedactedRegion> {
        let dpr: f32 = app.get_window_state().get_scale_factor().max(0.5);
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut out: Vec<AiRedactedRegion> = Vec::new();
                Self::collect_redacted_regions_inner(
                    tree,
                    &keys,
                    tree.get_root(),
                    Point::new(0.0, 0.0),
                    dpr,
                    true,
                    &mut out,
                );
                out
            },
            Vec::new(),
        )
    }

    /// Recursively collects sensitive visible regions for pixel masking and auditability.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `&HashMap<u32, String>` - Pre-collected reconciliation key map.
    /// - `NodeId` - Current node handle.
    /// - `Point` - Accumulated scroll offset.
    /// - `f32` - Active display scale factor.
    /// - `bool` - Whether all ancestors are visible.
    /// - `&mut Vec<AiRedactedRegion>` - Output redacted regions list.
    fn collect_redacted_regions_inner(
        tree: &SceneTree,
        keys: &HashMap<u32, String>,
        node_id: NodeId,
        scroll_offset: Point,
        dpr: f32,
        ancestor_visible: bool,
        out: &mut Vec<AiRedactedRegion>,
    ) {
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        let self_visible: bool =
            ancestor_visible && layout.get_display() != Display::None && paint.get_opacity() > 0.0;
        if !self_visible {
            return;
        }
        let is_top_layer: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        let eff_scroll: Point = if is_top_layer {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw_b: Rect = layout_box.get_bounds();
        let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
        let a11y_label: Option<&str> = a11y_opt
            .map(|alpha_val: &A11yProps| alpha_val.get_label().as_str())
            .filter(|source_val: &&str| !source_val.is_empty());
        let raw_key: Option<&str> = keys.get(&node_id.get_index()).map(String::as_str);
        let (stable_key, test_id): (Option<&str>, Option<&str>) =
            Self::resolve_node_identity_refs(raw_key, a11y_opt);
        if raw_b.get_width() > 0.0
            && raw_b.get_height() > 0.0
            && !Self::has_unmeasured_hint(a11y_opt)
            && Self::is_sensitive_node(node, raw_key, test_id, a11y_label)
        {
            let lx: f32 = raw_b.get_x() - eff_scroll.get_x();
            let ly: f32 = raw_b.get_y() - eff_scroll.get_y();
            let lw: f32 = raw_b.get_width();
            let lh: f32 = raw_b.get_height();
            let logical: AiRect = AiRect::new(lx, ly, lw, lh);
            let physical: AiRect = AiRect::new(lx * dpr, ly * dpr, lw * dpr, lh * dpr);
            let reason: &'static str = match node.get_kind() {
                NodeKind::Input(input_state) if input_state.get_password() => {
                    REDACTION_REASON_PASSWORD
                }
                _ => REDACTION_REASON_SENSITIVE_KEY,
            };
            out.push(AiRedactedRegion::new(
                node_id.get_index(),
                stable_key.map(str::to_string),
                test_id.map(str::to_string),
                logical,
                physical,
                reason.to_string(),
            ));
        }
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        for child_id in tree.children_iter(node_id) {
            Self::collect_redacted_regions_inner(
                tree,
                keys,
                child_id,
                child_scroll,
                dpr,
                true,
                out,
            );
        }
    }

    /// Overwrites every pixel inside `regions` on `pixels` (`fb_w x fb_h` RGBA8) with an opaque auditable redaction mask.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Mutable RGBA8 pixel buffer (`fb_w * fb_h * 4` bytes).
    /// - `u32` - Framebuffer width in physical pixels.
    /// - `u32` - Framebuffer height in physical pixels.
    /// - `&[AiRedactedRegion]` - Sensitive regions to mask out.
    pub fn mask_rgba_regions(
        pixels: &mut [u8],
        fb_w: u32,
        fb_h: u32,
        regions: &[AiRedactedRegion],
    ) {
        if fb_w == 0 || fb_h == 0 || regions.is_empty() {
            return;
        }
        let stride: usize = (fb_w as usize) * 4;
        for reg in regions.iter() {
            let pb: AiRect = reg.get_physical_bounds();
            let x0: u32 = pb.get_x().max(0.0).floor() as u32;
            let y0: u32 = pb.get_y().max(0.0).floor() as u32;
            let x1: u32 = pb.right().max(0.0).ceil().min(fb_w as f32) as u32;
            let y1: u32 = pb.bottom().max(0.0).ceil().min(fb_h as f32) as u32;
            if x0 >= x1 || y0 >= y1 {
                continue;
            }
            for pos_y in y0..y1 {
                let row_start: usize = (pos_y as usize) * stride;
                for pos_x in x0..x1 {
                    let off: usize = row_start + (pos_x as usize) * 4;
                    if off + 4 <= pixels.len() {
                        pixels[off..off + 4].copy_from_slice(&REDACTION_MASK_RGBA);
                    }
                }
            }
        }
    }

    /// Captures a redacted RGBA8 pixel buffer from `app` with all sensitive regions masked out and audited.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `Option<(Vec<u8>, u32, u32, Vec<AiRedactedRegion>)>` - `(redacted_rgba, width, height, masked_regions)` when framebuffer exists.
    #[must_use]
    pub fn capture_redacted_rgba(app: &App) -> Option<(Vec<u8>, u32, u32, Vec<AiRedactedRegion>)> {
        let target_framebuffer: &Framebuffer = app.get_renderer().framebuffer()?;
        let regions: Vec<AiRedactedRegion> = Self::collect_redacted_regions(app);
        let mut pixels: Vec<u8> = target_framebuffer.get_pixels().clone();
        Self::mask_rgba_regions(
            &mut pixels,
            target_framebuffer.get_width(),
            target_framebuffer.get_height(),
            &regions,
        );
        Some((
            pixels,
            target_framebuffer.get_width(),
            target_framebuffer.get_height(),
            regions,
        ))
    }

    /// Computes a deterministic asset/font/scale version hash bound to `app`'s current frame.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic asset version fingerprint.
    #[must_use]
    pub fn compute_asset_version(app: &App) -> u64 {
        let ws: WindowState = app.get_window_state();
        let mut hash: u64 = FNV1A_OFFSET_BASIS_64;
        let scale_bits: u32 = ws.get_scale_factor().to_bits();
        for blue_val in scale_bits.to_le_bytes() {
            hash ^= blue_val as u64;
            hash = hash.wrapping_mul(FNV1A_PRIME_64);
        }
        let fallback: u64 = hash;
        app.get_scene().with_read(
            |tree: &SceneTree| {
                for node in tree.get_nodes().iter() {
                    if !node.get_alive() {
                        continue;
                    }
                    match node.get_kind() {
                        NodeKind::Image(img) => {
                            let tag: u64 = ((img.get_width() as u64) << 32)
                                | (img.get_height() as u64) ^ (img.get_pixels().len() as u64);
                            hash ^= tag;
                            hash = hash.wrapping_mul(FNV1A_PRIME_64);
                        }
                        NodeKind::Text(_) | NodeKind::Input(_) => {
                            let node_text_style: TextStyle = node.style_ref().get_text();
                            let ftag: u64 = (node_text_style.get_font_size().to_bits() as u64)
                                ^ (node_text_style.get_family() as u64);
                            hash ^= ftag;
                            hash = hash.wrapping_mul(FNV1A_PRIME_64);
                        }
                        _ => {}
                    }
                }
                hash
            },
            fallback,
        )
    }

    /// Projects an `AiLayoutNode` to a JSON `Value`, keeping only requested `fields` when non-empty.
    ///
    /// # Arguments
    ///
    /// - `&AiLayoutNode` - Source layout node.
    /// - `&[String]` - Requested field names (empty returns complete serialized node).
    /// - `bool` - Whether to recursively project child objects inside `"children"`.
    ///
    /// # Returns
    ///
    /// - `Value` - Projected JSON value.
    #[must_use]
    pub fn project_node_value(
        node: &AiLayoutNode,
        fields: &[String],
        recursive_children: bool,
    ) -> Value {
        if fields.is_empty() {
            return to_value(node).unwrap_or(Value::Null);
        }
        let wanted: HashSet<&str> = fields.iter().map(String::as_str).collect();
        let raw: Value = to_value(node).unwrap_or(Value::Null);
        let Value::Object(mut map) = raw else {
            return raw;
        };
        let mut projected: Map<String, Value> = Map::new();
        for key in wanted.iter().copied() {
            if key == FIELD_CHILDREN && recursive_children {
                let kids: Vec<Value> = node
                    .get_children()
                    .iter()
                    .map(|char_item: &AiLayoutNode| {
                        Self::project_node_value(char_item, fields, true)
                    })
                    .collect();
                let _: Option<Value> = projected.insert(key.to_string(), Value::Array(kids));
            } else if let Some(val) = map.remove(key) {
                let _: Option<Value> = projected.insert(key.to_string(), val);
            }
        }
        Value::Object(projected)
    }

    /// Counts total nodes in an `AiLayoutNode` subtree.
    ///
    /// # Arguments
    ///
    /// - `&AiLayoutNode` - Subtree root.
    ///
    /// # Returns
    ///
    /// - `usize` - Total node count including `node`.
    #[must_use]
    fn count_layout_nodes(node: &AiLayoutNode) -> usize {
        let mut total: usize = 1;
        for child in node.get_children().iter() {
            total = total.saturating_add(Self::count_layout_nodes(child));
        }
        total
    }

    /// Queries matching visible nodes directly over `SceneTree` with field projection and pagination.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `&UiSelector` - Declarative selector.
    /// - `&[String]` - Optional field projection list.
    /// - `usize` - Zero-based offset.
    /// - `usize` - Maximum matches to return (`0` = unbounded).
    ///
    /// # Returns
    ///
    /// - `Vec<Value>` - Paginated and projected matching nodes.
    #[must_use]
    pub fn query_nodes_projected(
        app: &App,
        selector: &UiSelector,
        fields: &[String],
        offset: usize,
        limit: usize,
    ) -> Vec<Value> {
        let all: Vec<AiLayoutNode> = Self::query_nodes_direct(app, selector);
        let sliced: Vec<AiLayoutNode> = if limit > 0 {
            all.into_iter().skip(offset).take(limit).collect()
        } else {
            all.into_iter().skip(offset).collect()
        };
        sliced
            .into_iter()
            .map(|item_count: AiLayoutNode| Self::project_node_value(&item_count, fields, false))
            .collect()
    }

    /// Queries only a bounded subtree rooted at the first node matching `root_selector` without building the entire tree.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `&UiSelector` - Selector locating the subtree root.
    /// - `Option<usize>` - Optional maximum traversal depth relative to the matched root.
    /// - `&[String]` - Optional field projection list.
    ///
    /// # Returns
    ///
    /// - `AiSubtreeResult` - Bounded projected subtree result bound to `(frame_id, scene_revision)`.
    #[must_use]
    pub fn query_subtree(
        app: &App,
        root_selector: &UiSelector,
        max_depth: Option<usize>,
        fields: &[String],
    ) -> AiSubtreeResult {
        let frame_id: u64 = app.get_renderer().get_last_stats().get_frame_index();
        let scale: f32 = app.get_window_state().get_scale_factor();
        let (full_dmg, dmg_arr, dmg_len): (bool, [Rect; 8], usize) =
            Self::logical_damage_rects(app);
        let dmg_slice: &[Rect] = &dmg_arr[..dmg_len];
        let (scene_rev, matched): (u64, Option<AiLayoutNode>) = app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut matches: Vec<AiLayoutNode> = Vec::with_capacity(1);
                let mut paint_order: u32 = 1;
                Self::collect_direct_scene_matches(
                    (tree, &keys, full_dmg, dmg_slice),
                    root_selector,
                    tree.get_root(),
                    (Point::new(0.0, 0.0), None, scale),
                    (Some(1), max_depth),
                    &mut paint_order,
                    &mut matches,
                );
                (tree.get_revision(), matches.into_iter().next())
            },
            (0, None),
        );
        match matched {
            Some(node) => {
                let count: usize = Self::count_layout_nodes(&node);
                let truncated: bool = max_depth.is_some();
                let root_val: Value = Self::project_node_value(&node, fields, true);
                AiSubtreeResult::new(frame_id, scene_rev, count, truncated, Some(root_val))
            }
            None => AiSubtreeResult::new(frame_id, scene_rev, 0, false, None),
        }
    }

    /// Collects flat `(AiNodeDigest, AiLayoutNode)` entries across the live scene for `AiDeltaTracker`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `HashMap<u32, (AiNodeDigest, AiLayoutNode)>` - Map keyed by `node_index`.
    #[must_use]
    pub(crate) fn collect_flat_node_digests(
        app: &App,
    ) -> HashMap<u32, (AiNodeDigest, AiLayoutNode)> {
        let scale: f32 = app.get_window_state().get_scale_factor();
        let (full_dmg, dmg_arr, dmg_len): (bool, [Rect; 8], usize) =
            Self::logical_damage_rects(app);
        let dmg_slice: &[Rect] = &dmg_arr[..dmg_len];
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                let mut map: HashMap<u32, (AiNodeDigest, AiLayoutNode)> = HashMap::new();
                let mut order: u32 = 1;
                let mut redacted: usize = 0;
                if let Some(root) = Self::build_layout_node_inner(
                    tree,
                    &keys,
                    tree.get_root(),
                    (Point::new(0.0, 0.0), None, scale),
                    (full_dmg, dmg_slice),
                    (true, true, None, 0),
                    (&mut order, &mut redacted),
                ) {
                    Self::flatten_node_digests(&root, &mut map);
                }
                map
            },
            HashMap::new(),
        )
    }

    /// Recursively flattens `node` into compact `AiNodeDigest` entries for delta comparison.
    ///
    /// # Arguments
    ///
    /// - `&AiLayoutNode` - Current node.
    /// - `&mut HashMap<u32, (AiNodeDigest, AiLayoutNode)>` - Output map.
    fn flatten_node_digests(
        node: &AiLayoutNode,
        out: &mut HashMap<u32, (AiNodeDigest, AiLayoutNode)>,
    ) {
        let mut leaf: AiLayoutNode = node.clone();
        leaf.set_children(Vec::new());
        let serialized: String = to_string(&leaf).unwrap_or_default();
        let digest: AiNodeDigest = AiNodeDigest {
            node_index: leaf.get_node_index(),
            generation: leaf.get_generation(),
            screen_bounds: leaf.get_screen_bounds(),
            visible: leaf.get_visible(),
            layout_state: leaf.get_layout_state(),
            content_hash: Self::fnv1a_bytes_64(serialized.as_bytes()),
        };
        let _: Option<(AiNodeDigest, AiLayoutNode)> =
            out.insert(leaf.get_node_index(), (digest, leaf));
        for child in node.get_children().iter() {
            Self::flatten_node_digests(child, out);
        }
    }

    /// Verifies strict actionability (unique match, measured visible geometry, enabled state, and real hit-test occlusion check) for `selector`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `&UiSelector` - Target semantic selector.
    ///
    /// # Returns
    ///
    /// - `AiActionabilityReport` - Structured actionability and occlusion diagnosis.
    #[must_use]
    pub fn check_actionable(app: &App, selector: &UiSelector) -> AiActionabilityReport {
        let matches: Vec<AiLayoutNode> = Self::query_nodes_direct(app, selector);
        if matches.is_empty() {
            return AiActionabilityReport {
                unique: false,
                visible: false,
                enabled: false,
                hit_test_passed: false,
                occluded: false,
                target_node_index: None,
                hit_node_index: None,
                hit_test_id: None,
                center_x: 0.0,
                center_y: 0.0,
                code: AI_ACTIONABILITY_NOT_FOUND.to_string(),
                detail: ACTIONABILITY_DETAIL_ZERO.to_string(),
            };
        }
        if matches.len() > 1 {
            return AiActionabilityReport {
                unique: false,
                visible: true,
                enabled: false,
                hit_test_passed: false,
                occluded: false,
                target_node_index: None,
                hit_node_index: None,
                hit_test_id: None,
                center_x: 0.0,
                center_y: 0.0,
                code: AI_ACTIONABILITY_AMBIGUOUS.to_string(),
                detail: format!("matched {} visible nodes (unique required)", matches.len()),
            };
        }
        let target: &AiLayoutNode = &matches[0];
        let target_idx: u32 = target.get_node_index();
        let center: Point = target.get_screen_bounds().center();
        if target.get_layout_state() == AiLayoutState::Unmeasured || !target.get_visible() {
            return AiActionabilityReport {
                unique: true,
                visible: false,
                enabled: !target.get_disabled(),
                hit_test_passed: false,
                occluded: false,
                target_node_index: Some(target_idx),
                hit_node_index: None,
                hit_test_id: None,
                center_x: center.get_x(),
                center_y: center.get_y(),
                code: AI_ACTIONABILITY_UNMEASURED.to_string(),
                detail: ACTIONABILITY_DETAIL_UNMEASURED.to_string(),
            };
        }
        if target.get_disabled() {
            return AiActionabilityReport {
                unique: true,
                visible: true,
                enabled: false,
                hit_test_passed: false,
                occluded: false,
                target_node_index: Some(target_idx),
                hit_node_index: None,
                hit_test_id: None,
                center_x: center.get_x(),
                center_y: center.get_y(),
                code: AI_ACTIONABILITY_DISABLED.to_string(),
                detail: ACTIONABILITY_DETAIL_DISABLED.to_string(),
            };
        }
        let hit: AiHitTestResult = Self::hit_test_at(app, center.get_x(), center.get_y());
        let hit_idx: Option<u32> = hit.hit_node_index_value();
        let hit_in_target: bool =
            hit_idx.is_some() && hit.get_ancestor_indices().contains(&target_idx);
        if hit_in_target {
            return AiActionabilityReport {
                unique: true,
                visible: true,
                enabled: true,
                hit_test_passed: true,
                occluded: false,
                target_node_index: Some(target_idx),
                hit_node_index: hit_idx,
                hit_test_id: target.test_id_value().map(str::to_string),
                center_x: center.get_x(),
                center_y: center.get_y(),
                code: AI_ACTIONABILITY_OK.to_string(),
                detail: ACTIONABILITY_DETAIL_OK.to_string(),
            };
        }
        let occluder_test_id: Option<String> = hit_idx.and_then(|hidx: u32| {
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                    let raw_key: Option<&str> = keys.get(&hidx).map(String::as_str);
                    let a11y_opt: Option<&A11yProps> = tree
                        .get_nodes()
                        .get(hidx as usize)
                        .and_then(SceneNode::a11y_props_ref);
                    let (_, tid): (Option<&str>, Option<&str>) =
                        Self::resolve_node_identity_refs(raw_key, a11y_opt);
                    tid.map(str::to_string)
                },
                None,
            )
        });
        let detail: String = match (hit_idx, occluder_test_id.as_deref()) {
            (Some(hidx), Some(tid)) => format!(
                "occluded at ({:.1}, {:.1}) by node #{hidx} (test_id={tid})",
                center.get_x(),
                center.get_y()
            ),
            (Some(hidx), None) => format!(
                "occluded at ({:.1}, {:.1}) by node #{hidx} (role={})",
                center.get_x(),
                center.get_y(),
                hit.hit_role_value().unwrap_or(ROLE_CONTAINER)
            ),
            (None, _) => ACTIONABILITY_DETAIL_NO_HIT.to_string(),
        };
        AiActionabilityReport {
            unique: true,
            visible: true,
            enabled: true,
            hit_test_passed: false,
            occluded: true,
            target_node_index: Some(target_idx),
            hit_node_index: hit_idx,
            hit_test_id: occluder_test_id,
            center_x: center.get_x(),
            center_y: center.get_y(),
            code: AI_ACTIONABILITY_OCCLUDED.to_string(),
            detail,
        }
    }

    /// Captures a deterministic same-frame AI Schema v2 diagnostic bundle pairing `frame_id`, `scene_revision`, asset version, logical/layout/paint/a11y trees, masked sensitive regions, and optional redacted RGBA FNV-1a digest.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `bool` - Whether to include the full recursive `layout_tree`.
    /// - `bool` - Whether to compute an FNV-1a digest of the matching frame's redacted RGBA8 framebuffer.
    /// - `Option<&AiAppHooks>` - Optional host route/theme/game telemetry hooks.
    ///
    /// # Returns
    ///
    /// - `AiSameFrameCapture` - Synchronized same-frame snapshot, separated trees, masked regions, and optional pixel digest.
    #[must_use]
    pub fn capture_same_frame(
        app: &App,
        include_layout_tree: bool,
        include_rgba_hash: bool,
        hooks: Option<&AiAppHooks>,
    ) -> AiSameFrameCapture {
        let last_rendered_rev: u64 = app.get_last_rendered_revision();
        let snapshot: AiRuntimeSnapshot = Self::snapshot_v2(app, include_layout_tree, hooks);
        let frame_id: u64 = snapshot.get_frame_id();
        let scene_revision: u64 = snapshot.get_scene_revision();
        let asset_version: u64 = Self::compute_asset_version(app);
        let masked_regions: Vec<AiRedactedRegion> = Self::collect_redacted_regions(app);
        let logical_tree: Vec<AiLogicalNode> = if include_layout_tree {
            Self::logical_tree(app)
        } else {
            Vec::new()
        };
        let paint_tree: Vec<AiPaintNode> = if include_layout_tree {
            Self::paint_tree(app)
        } else {
            Vec::new()
        };
        let (rgba_fnv1a, raw_source_kind): (Option<u64>, AiCaptureSource) = if include_rgba_hash {
            match app.get_renderer().framebuffer() {
                Some(frame_pixels) => {
                    let src_kind: AiCaptureSource = match app.get_renderer().get_active_mode() {
                        RenderMode::Software | RenderMode::Hybrid => {
                            AiCaptureSource::SoftwareBuffer
                        }
                        RenderMode::Hardware | RenderMode::Auto => AiCaptureSource::GpuReadback,
                    };
                    let digest: u64 = if masked_regions.is_empty() {
                        frame_pixels.fnv1a_hash()
                    } else {
                        let mut masked: Vec<u8> = frame_pixels.get_pixels().clone();
                        Self::mask_rgba_regions(
                            &mut masked,
                            frame_pixels.get_width(),
                            frame_pixels.get_height(),
                            &masked_regions,
                        );
                        Self::fnv1a_bytes_64(&masked)
                    };
                    (Some(digest), src_kind)
                }
                None => (None, AiCaptureSource::Unsynced),
            }
        } else {
            (None, AiCaptureSource::Unsynced)
        };
        let synced: bool = if include_rgba_hash {
            rgba_fnv1a.is_some() && last_rendered_rev == scene_revision && frame_id > 0
        } else {
            last_rendered_rev == scene_revision && frame_id > 0
        };
        let capture_source_kind: AiCaptureSource = if synced {
            if include_rgba_hash {
                raw_source_kind
            } else {
                AiCaptureSource::SoftwareBuffer
            }
        } else {
            AiCaptureSource::Unsynced
        };
        AiSameFrameCapture {
            frame_id,
            scene_revision,
            asset_version,
            snapshot,
            rgba_fnv1a,
            capture_source: Self::capture_source_label(capture_source_kind).to_string(),
            capture_source_kind,
            synced,
            masked_regions,
            logical_tree,
            paint_tree,
        }
    }

    /// Executes a live hit test at logical coordinates `(x, y)` and returns the leaf + ancestor chain with sensitive content redacted.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `f32` - Logical X coordinate.
    /// - `f32` - Logical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `AiHitTestResult` - Hit node metadata and ancestor chain.
    #[must_use]
    pub fn hit_test_at(app: &App, pos_x: f32, pos_y: f32) -> AiHitTestResult {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let hit: Option<NodeId> =
                    LayoutEngine::hit_test_tree(tree, Point::new(pos_x, pos_y));
                let mut ancestors: Vec<u32> = Vec::new();
                let mut cursor: Option<NodeId> = hit;
                while let Some(nid) = cursor {
                    ancestors.push(nid.get_index());
                    cursor = tree.get_node(nid).and_then(SceneNode::parent_id);
                }
                let raw_key: Option<String> = hit
                    .and_then(|nid: NodeId| tree.get_node_mut(nid))
                    .and_then(|node: &mut SceneNode| node.get_mut_key().clone());
                let (role, text): (Option<String>, Option<String>) = match hit
                    .and_then(|nid: NodeId| tree.get_node(nid))
                {
                    Some(node) => {
                        let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
                        let a11y_label: Option<&str> = a11y_opt
                            .map(|alpha_val: &A11yProps| alpha_val.get_label().as_str())
                            .filter(|source_val: &&str| !source_val.is_empty());
                        let (_, test_id): (Option<&str>, Option<&str>) =
                            Self::resolve_node_identity_refs(raw_key.as_deref(), a11y_opt);
                        let sensitive: bool =
                            Self::is_sensitive_node(node, raw_key.as_deref(), test_id, a11y_label);
                        let txt: Option<String> = match node.get_kind() {
                            NodeKind::Text(blend_factor) => {
                                if sensitive && !blend_factor.is_empty() {
                                    Some(AI_SCHEMA_REDACTED_VALUE.to_string())
                                } else {
                                    Some(blend_factor.clone())
                                }
                            }
                            NodeKind::Input(item_index) => {
                                if sensitive && !item_index.get_value().is_empty() {
                                    Some(AI_SCHEMA_REDACTED_VALUE.to_string())
                                } else {
                                    Some(item_index.get_value().clone())
                                }
                            }
                            _ => None,
                        };
                        (Some(Self::infer_role_label(node).to_string()), txt)
                    }
                    None => (None, None),
                };
                AiHitTestResult::new(
                    hit.map(|target_node_id: NodeId| target_node_id.get_index()),
                    role,
                    text,
                    ancestors,
                )
            },
            AiHitTestResult::new(None, None, None, Vec::new()),
        )
    }

    /// Collects redacted candidate label preview for hit-test explanation output.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Evaluated scene node.
    /// - `Option<&str>` - Optional explicit reconciliation key.
    /// - `Option<&str>` - Optional resolved `test_id`.
    /// - `Option<&str>` - Optional explicit accessibility label.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Redacted label preview when available.
    #[must_use]
    fn hit_test_candidate_label(
        node: &SceneNode,
        raw_key: Option<&str>,
        test_id: Option<&str>,
        a11y_label: Option<&str>,
    ) -> Option<String> {
        let sensitive: bool = Self::is_sensitive_node(node, raw_key, test_id, a11y_label);
        if let Some(label) = a11y_label {
            return Some(label.to_string());
        }
        match node.get_kind() {
            NodeKind::Text(content) if !content.is_empty() => {
                if sensitive {
                    Some(AI_SCHEMA_REDACTED_VALUE.to_string())
                } else {
                    Some(content.clone())
                }
            }
            NodeKind::Input(input_state) if !input_state.get_value().is_empty() => {
                if sensitive {
                    Some(AI_SCHEMA_REDACTED_VALUE.to_string())
                } else {
                    Some(input_state.get_value().clone())
                }
            }
            _ => None,
        }
    }

    /// Recursively collects hit-test candidate records in exact front-to-back evaluation order.
    ///
    /// # Arguments
    ///
    /// - `(&SceneTree, &HashMap<u32, String>, &HashMap<u32, usize>)` - Scene tree, key map, and pre-order rank map.
    /// - `NodeId` - Current subtree root handle.
    /// - `Point` - Queried logical point.
    /// - `(Point, Option<Rect>, bool)` - `(scroll_offset, clip_rect, clip_empty)`.
    /// - `(bool, bool, bool, bool)` - `(in_portal_pass, ancestor_hidden, ancestor_pe_none, ancestor_zero_opacity)`.
    /// - `(&mut HashSet<u32>, &mut usize)` - Visited node index set and evaluation rank counter.
    /// - `&mut Vec<HitTestNodeRecord>` - Output candidate record buffer.
    fn collect_hit_test_records(
        ctx: (&SceneTree, &HashMap<u32, String>, &HashMap<u32, usize>),
        node_id: NodeId,
        point: Point,
        geom: (Point, Option<Rect>, bool),
        flags: (bool, bool, bool, bool),
        state: (&mut HashSet<u32>, &mut usize),
        out: &mut Vec<HitTestNodeRecord>,
    ) {
        let (tree, keys, preorder_map): (&SceneTree, &HashMap<u32, String>, &HashMap<u32, usize>) =
            ctx;
        let (scroll_offset, clip_rect, clip_empty): (Point, Option<Rect>, bool) = geom;
        let (in_portal_pass, ancestor_hidden, ancestor_pe_none, ancestor_zero_opacity): (
            bool,
            bool,
            bool,
            bool,
        ) = flags;
        let (visited, eval_counter): (&mut HashSet<u32>, &mut usize) = state;
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        let is_portal: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        if !in_portal_pass && is_portal {
            return;
        }
        if !visited.insert(node_id.get_index()) {
            return;
        }
        let self_display_none: bool = layout.get_display() == Display::None;
        let self_pe_none: bool = paint.get_pointer_events() == PointerEvents::None;
        let opacity: f32 = paint.get_opacity();
        let self_zero_opacity: bool = opacity <= 0.001;
        let eff_hidden: bool = ancestor_hidden || self_display_none;
        let eff_pe_none: bool = ancestor_pe_none || self_pe_none;
        let eff_zero_opacity: bool = ancestor_zero_opacity || self_zero_opacity;
        let xform: Transform2D = paint.get_transform();
        let raw_bounds: Rect = node.get_layout_box().get_bounds();
        let shifted: Rect = Self::shifted_node_rect(raw_bounds, scroll_offset, xform);
        let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
        let unmeasured_hint: bool = Self::has_unmeasured_hint(a11y_opt);
        let unmeasured: bool =
            unmeasured_hint || (raw_bounds.get_width() <= 0.0 && raw_bounds.get_height() <= 0.0);
        let clipped_out: bool =
            clip_empty || clip_rect.is_some_and(|clip: Rect| !clip.contains(point));
        let contains_point: bool = !unmeasured
            && shifted.get_width() > 0.0
            && shifted.get_height() > 0.0
            && shifted.contains(point);
        let is_clipped: bool = matches!(layout.get_overflow(), Overflow::Hidden | Overflow::Scroll);
        let (next_clip, next_clip_empty): (Option<Rect>, bool) = if is_clipped && !unmeasured {
            match clip_rect {
                Some(prev) => {
                    let inter: Option<Rect> = prev.intersect(shifted);
                    (inter, clip_empty || inter.is_none())
                }
                None => (Some(shifted), clip_empty),
            }
        } else {
            (clip_rect, clip_empty)
        };
        let node_scroll: Point = node.get_layout_box().get_scroll_offset();
        let child_scroll: Point = Point::new(
            scroll_offset.get_x() + node_scroll.get_x() - xform.get_translate_x(),
            scroll_offset.get_y() + node_scroll.get_y() - xform.get_translate_y(),
        );
        let mut children: Vec<(i32, usize, NodeId)> = tree
            .children_iter(node_id)
            .enumerate()
            .filter_map(|(order_idx, cid): (usize, NodeId)| {
                tree.get_node(cid).map(|cnode: &SceneNode| {
                    (cnode.style_ref().get_layout().get_z_index(), order_idx, cid)
                })
            })
            .collect();
        children.sort_by(
            |left: &(i32, usize, NodeId), right: &(i32, usize, NodeId)| {
                right.0.cmp(&left.0).then_with(|| right.1.cmp(&left.1))
            },
        );
        for (_, _, cid) in children.into_iter() {
            Self::collect_hit_test_records(
                ctx,
                cid,
                point,
                (child_scroll, next_clip, next_clip_empty),
                (in_portal_pass, eff_hidden, eff_pe_none, eff_zero_opacity),
                (visited, eval_counter),
                out,
            );
        }
        let raw_key: Option<&str> = keys.get(&node_id.get_index()).map(String::as_str);
        let a11y_label: Option<&str> = a11y_opt
            .map(|props: &A11yProps| props.get_label().as_str())
            .filter(|val: &&str| !val.is_empty());
        let (_, test_id_ref): (Option<&str>, Option<&str>) =
            Self::resolve_node_identity_refs(raw_key, a11y_opt);
        let label: Option<String> =
            Self::hit_test_candidate_label(node, raw_key, test_id_ref, a11y_label);
        let eval_rank: usize = *eval_counter;
        *eval_counter = eval_rank.saturating_add(1);
        out.push(HitTestNodeRecord {
            node_index: node_id.get_index(),
            generation: node_id.get_generation(),
            kind: Self::node_kind_label(node),
            role: Self::infer_role_label(node),
            test_id: test_id_ref.map(str::to_string),
            label,
            z_index: layout.get_z_index(),
            is_top_layer: in_portal_pass,
            preorder_rank: preorder_map.get(&node_id.get_index()).copied().unwrap_or(0),
            eval_rank,
            screen_bounds: shifted,
            clip_bounds: clip_rect,
            ancestor_hidden,
            self_display_none,
            pointer_events_none: eff_pe_none,
            self_pointer_events_none: self_pe_none,
            zero_opacity: eff_zero_opacity,
            opacity,
            unmeasured,
            clipped_out,
            contains_point,
        });
    }

    /// Returns `true` when `node_id` is strictly descended from `ancestor_index` inside `tree`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate descendant node handle.
    /// - `u32` - Potential ancestor node arena index.
    ///
    /// # Returns
    ///
    /// - `bool` - True when `ancestor_index` appears strictly above `node_id`.
    #[must_use]
    fn is_strict_descendant_of(tree: &SceneTree, node_id: NodeId, ancestor_index: u32) -> bool {
        let mut cursor: Option<NodeId> = tree.get_node(node_id).and_then(SceneNode::parent_id);
        while let Some(parent_id) = cursor {
            if parent_id.get_index() == ancestor_index {
                return true;
            }
            cursor = tree.get_node(parent_id).and_then(SceneNode::parent_id);
        }
        false
    }

    /// Explains why a hit test at logical coordinates `(pos_x, pos_y)` hit its winning node or missed `target_selector`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `f32` - Logical X coordinate.
    /// - `f32` - Logical Y coordinate.
    /// - `Option<&UiSelector>` - Optional target selector to evaluate and include in candidates.
    ///
    /// # Returns
    ///
    /// - `AiHitTestExplanation` - Ordered front-to-back hit-test diagnostic explanation.
    #[must_use]
    pub fn explain_hit_test_at(
        app: &App,
        pos_x: f32,
        pos_y: f32,
        target_selector: Option<&UiSelector>,
    ) -> AiHitTestExplanation {
        let hit: AiHitTestResult = Self::hit_test_at(app, pos_x, pos_y);
        let hit_idx: Option<u32> = hit.hit_node_index;
        let hit_ancestors: HashSet<u32> = hit.get_ancestor_indices().iter().copied().collect();
        let point: Point = Point::new(pos_x, pos_y);
        let (target_idx, candidates): (Option<u32>, Vec<AiHitTestCandidate>) =
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let keys: HashMap<u32, String> = Self::collect_live_node_keys(tree);
                    let target_id: Option<NodeId> = target_selector
                        .and_then(|sel: &UiSelector| Self::find_raw_node_in_tree(tree, &keys, sel));
                    let resolved_target_idx: Option<u32> =
                        target_id.map(|nid: NodeId| nid.get_index());
                    let mut preorder_map: HashMap<u32, usize> = HashMap::new();
                    let mut top_layers: Vec<(i32, usize, NodeId, bool, bool, bool)> = Vec::new();
                    let mut pre_stack: Vec<(NodeId, bool, bool, bool)> =
                        vec![(tree.get_root(), false, false, false)];
                    let mut next_pre: usize = 0;
                    while let Some((nid, anc_hid, anc_pe, anc_zero)) = pre_stack.pop() {
                        let Some(node) = tree.get_node(nid) else {
                            continue;
                        };
                        let rank: usize = next_pre;
                        next_pre = rank.saturating_add(1);
                        let _: Option<usize> = preorder_map.insert(nid.get_index(), rank);
                        let style: &Style = node.style_ref();
                        let layout: LayoutStyle = style.get_layout();
                        let paint: PaintStyle = style.get_paint();
                        let is_portal: bool = matches!(node.get_kind(), NodeKind::Portal)
                            || layout.get_position() == Position::Fixed;
                        if is_portal {
                            top_layers.push((
                                layout.get_z_index(),
                                rank,
                                nid,
                                anc_hid,
                                anc_pe,
                                anc_zero,
                            ));
                        }
                        let cur_hid: bool = anc_hid || layout.get_display() == Display::None;
                        let cur_pe: bool =
                            anc_pe || paint.get_pointer_events() == PointerEvents::None;
                        let cur_zero: bool = anc_zero || paint.get_opacity() <= 0.001;
                        for cid in tree.children_iter(nid).rev() {
                            pre_stack.push((cid, cur_hid, cur_pe, cur_zero));
                        }
                    }
                    top_layers.sort_by(
                        |left: &(i32, usize, NodeId, bool, bool, bool),
                         right: &(i32, usize, NodeId, bool, bool, bool)| {
                            right.0.cmp(&left.0).then_with(|| right.1.cmp(&left.1))
                        },
                    );
                    let mut visited: HashSet<u32> = HashSet::new();
                    let mut eval_counter: usize = 0;
                    let mut records: Vec<HitTestNodeRecord> = Vec::new();
                    let zero_pt: Point = Point::new(0.0, 0.0);
                    for (_, _, pid, anc_hid, anc_pe, anc_zero) in top_layers.into_iter() {
                        Self::collect_hit_test_records(
                            (tree, &keys, &preorder_map),
                            pid,
                            point,
                            (zero_pt, None, false),
                            (true, anc_hid, anc_pe, anc_zero),
                            (&mut visited, &mut eval_counter),
                            &mut records,
                        );
                    }
                    Self::collect_hit_test_records(
                        (tree, &keys, &preorder_map),
                        tree.get_root(),
                        point,
                        (zero_pt, None, false),
                        (false, false, false, false),
                        (&mut visited, &mut eval_counter),
                        &mut records,
                    );
                    let hit_meta: Option<(u32, i32, bool)> = hit_idx.and_then(|h_idx: u32| {
                        records
                            .iter()
                            .find(|rec: &&HitTestNodeRecord| rec.node_index == h_idx)
                            .map(|rec: &HitTestNodeRecord| {
                                (rec.node_index, rec.z_index, rec.is_top_layer)
                            })
                    });
                    records
                        .sort_by_key(|rec: &HitTestNodeRecord| (rec.eval_rank, rec.preorder_rank));
                    let mut out: Vec<AiHitTestCandidate> = Vec::new();
                    for rec in records.into_iter() {
                        let keep: bool = rec.contains_point
                            || Some(rec.node_index) == resolved_target_idx
                            || Some(rec.node_index) == hit_idx;
                        if !keep {
                            continue;
                        }
                        let rec_id: NodeId = NodeId::new(rec.node_index, rec.generation);
                        let (outcome, reason): (&str, String) = if Some(rec.node_index) == hit_idx {
                            (HIT_OUTCOME_HIT, HIT_REASON_WINNING.to_string())
                        } else if rec.self_display_none {
                            (
                                HIT_OUTCOME_DISPLAY_NONE,
                                HIT_REASON_DISPLAY_NONE_SELF.to_string(),
                            )
                        } else if rec.ancestor_hidden {
                            (
                                HIT_OUTCOME_DISPLAY_NONE,
                                HIT_REASON_DISPLAY_NONE_ANC.to_string(),
                            )
                        } else if rec.self_pointer_events_none {
                            (
                                HIT_OUTCOME_POINTER_NONE,
                                HIT_REASON_POINTER_NONE_SELF.to_string(),
                            )
                        } else if rec.pointer_events_none {
                            (
                                HIT_OUTCOME_POINTER_NONE,
                                HIT_REASON_POINTER_NONE_ANC.to_string(),
                            )
                        } else if rec.zero_opacity {
                            (
                                HIT_OUTCOME_ZERO_OPACITY,
                                HIT_REASON_ZERO_OPACITY.to_string(),
                            )
                        } else if rec.unmeasured {
                            (HIT_OUTCOME_UNMEASURED, HIT_REASON_UNMEASURED.to_string())
                        } else if rec.clipped_out {
                            (HIT_OUTCOME_CLIPPED_OUT, HIT_REASON_CLIPPED_OUT.to_string())
                        } else if !rec.contains_point {
                            (
                                HIT_OUTCOME_OUTSIDE_BOUNDS,
                                HIT_REASON_OUTSIDE_BOUNDS.to_string(),
                            )
                        } else if hit_ancestors.contains(&rec.node_index) {
                            (HIT_OUTCOME_ANCESTOR, HIT_REASON_ANCESTOR.to_string())
                        } else if hit_idx.is_some_and(|h_idx: u32| {
                            Self::is_strict_descendant_of(tree, rec_id, h_idx)
                        }) {
                            (HIT_OUTCOME_DESCENDANT, HIT_REASON_DESCENDANT.to_string())
                        } else {
                            let detail: String = match hit_meta {
                                Some((h_id, h_z, h_top)) => {
                                    format!("occluded by node #{h_id} (z={h_z}, top_layer={h_top})")
                                }
                                None => HIT_REASON_OCCLUDED_UNKNOWN.to_string(),
                            };
                            (HIT_OUTCOME_OCCLUDED, detail)
                        };
                        let pe_label: &str = if rec.self_pointer_events_none {
                            POINTER_EVENTS_NONE
                        } else {
                            POINTER_EVENTS_AUTO
                        };
                        out.push(AiHitTestCandidate {
                            node_index: rec.node_index,
                            generation: rec.generation,
                            kind: rec.kind.to_string(),
                            role: rec.role.to_string(),
                            test_id: rec.test_id,
                            label: rec.label,
                            z_index: rec.z_index,
                            is_top_layer: rec.is_top_layer,
                            screen_bounds: AiRect::from_rect(rec.screen_bounds),
                            clip_bounds: rec.clip_bounds.map(AiRect::from_rect),
                            pointer_events: pe_label.to_string(),
                            opacity: rec.opacity,
                            outcome: outcome.to_string(),
                            reason,
                        });
                    }
                    (resolved_target_idx, out)
                },
                (None, Vec::new()),
            );
        let target_hit: bool = target_idx.is_some_and(|tid: u32| hit_ancestors.contains(&tid));
        let summary: String = match (target_selector, target_idx, hit_idx) {
            (Some(_), None, Some(h_idx)) => format!(
                "point ({pos_x:.1}, {pos_y:.1}) hit node #{h_idx}, target selector matched no node"
            ),
            (Some(_), None, None) => {
                format!(
                    "point ({pos_x:.1}, {pos_y:.1}) missed all nodes, target selector matched no node"
                )
            }
            (Some(_), Some(t_idx), _) if target_hit => {
                format!("point ({pos_x:.1}, {pos_y:.1}) hit target node #{t_idx}")
            }
            (Some(_), Some(t_idx), _) => {
                let reason_text: &str = candidates
                    .iter()
                    .find(|cand: &&AiHitTestCandidate| cand.get_node_index() == t_idx)
                    .map(|cand: &AiHitTestCandidate| cand.get_reason().as_str())
                    .unwrap_or(HIT_REASON_OUTSIDE_BOUNDS);
                format!("point ({pos_x:.1}, {pos_y:.1}) missed target node #{t_idx}: {reason_text}")
            }
            (None, _, Some(h_idx)) => {
                format!("point ({pos_x:.1}, {pos_y:.1}) hit node #{h_idx}")
            }
            (None, _, None) => {
                format!("point ({pos_x:.1}, {pos_y:.1}) hit no node")
            }
        };
        AiHitTestExplanation {
            x: pos_x,
            y: pos_y,
            hit,
            target_selector: target_selector.cloned(),
            target_node_index: target_idx,
            target_hit,
            summary,
            candidates,
        }
    }

    /// Computes the active focus ring summary for the currently focused node in `app`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `Option<AiFocusRingSummary>` - Active focus ring summary when focused and styled.
    #[must_use]
    fn focused_node_focus_ring(app: &App) -> Option<AiFocusRingSummary> {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let focused_id: NodeId = tree.get_focus().focused_node()?;
                let node: &SceneNode = tree.get_node(focused_id)?;
                let mut scroll_x: f32 = 0.0;
                let mut scroll_y: f32 = 0.0;
                let mut cur: Option<NodeId> = Some(focused_id);
                while let Some(nid) = cur {
                    let Some(cur_node) = tree.get_node(nid) else {
                        break;
                    };
                    let is_top: bool = matches!(cur_node.get_kind(), NodeKind::Portal)
                        || cur_node.style_ref().get_layout().get_position() == Position::Fixed;
                    if is_top {
                        break;
                    }
                    if let Some(parent_id) = cur_node.parent_id() {
                        if let Some(parent_node) = tree.get_node(parent_id) {
                            let off: Point = parent_node.get_layout_box().get_scroll_offset();
                            scroll_x += off.get_x();
                            scroll_y += off.get_y();
                        }
                        cur = Some(parent_id);
                    } else {
                        break;
                    }
                }
                Self::compute_focus_ring(
                    &node.style_ref().get_paint(),
                    node.get_layout_box().get_bounds(),
                    Point::new(scroll_x, scroll_y),
                    true,
                )
            },
            None,
        )
    }

    /// Captures a comprehensive AI-friendly debug diagnostics bundle from `app`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `Option<&AiAppHooks>` - Optional host route/theme/game hooks.
    /// - `bool` - True to include the full recursive `layout_tree`.
    /// - `Option<(f32, f32)>` - Optional logical coordinates for an inline hit-test explanation.
    /// - `usize` - Maximum recent event breadcrumbs to return (`0` returns all buffered entries).
    ///
    /// # Returns
    ///
    /// - `AiDebugDiagnostics` - Structured runtime diagnostics bundle.
    #[must_use]
    pub fn inspect_diagnostics(
        app: &App,
        hooks: Option<&AiAppHooks>,
        include_layout_tree: bool,
        hit_point: Option<(f32, f32)>,
        max_events: usize,
    ) -> AiDebugDiagnostics {
        let snap: AiRuntimeSnapshot = Self::snapshot_versioned(
            app,
            include_layout_tree,
            hooks,
            AI_SCHEMA_V2_PROTOCOL_VERSION,
        );
        let frame_timing: AiFrameTimingSummary = Self::frame_timing_summary(app);
        let damage: AiDamageSummary = Self::damage_summary(app);
        let graph: ReactiveGraphMetrics = ReactiveRuntime::global_graph_metrics();
        let focus_ring: Option<AiFocusRingSummary> = Self::focused_node_focus_ring(app);
        let error_boundaries: Vec<AiErrorBoundarySummary> = Self::error_boundary_summaries(app);
        let active_route: Option<String> = hooks.and_then(AiAppHooks::read_route);
        let mut recent_events: Vec<RuntimeEventBreadcrumb> =
            capture_event_trace(Some(app), active_route.as_deref())
                .get_events()
                .clone();
        if max_events > 0 && recent_events.len() > max_events {
            let drop_count: usize = recent_events.len() - max_events;
            recent_events = recent_events.split_off(drop_count);
        }
        let anomaly_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
        let anomaly_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(app, &anomaly_cfg);
        let hit_test: Option<AiHitTestExplanation> =
            hit_point.map(|(hx, hy): (f32, f32)| Self::explain_hit_test_at(app, hx, hy, None));
        AiDebugDiagnostics {
            protocol_version: AI_SCHEMA_V2_PROTOCOL_VERSION.to_string(),
            frame_id: snap.frame_id,
            scene_revision: snap.scene_revision,
            platform: snap.runtime.platform,
            window: snap.window,
            performance: snap.performance,
            frame_timing,
            damage,
            reactive: snap.reactive,
            reactive_live_edges: graph.get_live_edges(),
            reactive_edge_alloc_count: graph.get_edge_alloc_count(),
            interaction: snap.interaction,
            focus_ring,
            error_boundaries,
            recent_events,
            anomaly_report,
            panic_count: PanicForensicsRecord::count(),
            layout_tree: snap.layout_tree,
            hit_test,
        }
    }

    /// Captures a redacted diagnostic PPM screenshot unconditionally or only on failure.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `bool` - True to skip capture unless a failure condition holds.
    /// - `bool` - Caller-supplied failure flag.
    /// - `Option<&str>` - Optional explicit output path.
    /// - `bool` - True to treat any strict anomaly audit error as a failure trigger.
    ///
    /// # Returns
    ///
    /// - `AiScreenshotCaptureResult` - Structured capture status and path when written.
    #[must_use]
    pub fn capture_screenshot_result(
        app: &App,
        only_on_failure: bool,
        failed: bool,
        path: Option<&str>,
        strict_anomalies: bool,
    ) -> AiScreenshotCaptureResult {
        let anomaly_failed: bool = if strict_anomalies {
            let strict_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::strict();
            UiAnomalyAuditor::audit_app(app, &strict_cfg).get_error_count() > 0
        } else {
            false
        };
        let eff_failed: bool = failed || anomaly_failed;
        let frame_id: u64 = app.get_renderer().get_frame_index();
        if only_on_failure && !eff_failed {
            return AiScreenshotCaptureResult::new(
                false,
                true,
                false,
                frame_id,
                None,
                SCREENSHOT_REASON_SKIPPED.to_string(),
            );
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match write_redacted_diagnostic_ppm(app, path.map(Path::new)) {
                Some(written) => AiScreenshotCaptureResult::new(
                    true,
                    only_on_failure,
                    eff_failed,
                    frame_id,
                    Some(written),
                    SCREENSHOT_REASON_CAPTURED.to_string(),
                ),
                None => AiScreenshotCaptureResult::new(
                    false,
                    only_on_failure,
                    eff_failed,
                    frame_id,
                    None,
                    SCREENSHOT_REASON_NO_FB.to_string(),
                ),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: Option<&str> = path;
            AiScreenshotCaptureResult::new(
                false,
                only_on_failure,
                eff_failed,
                frame_id,
                None,
                SCREENSHOT_REASON_UNSUPPORTED_WASM.to_string(),
            )
        }
    }

    /// Dispatches a typed `AiSchemaRequest` against `app` without custom host hooks.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `AiSchemaRequest` - AI Schema v1/v2 command.
    ///
    /// # Returns
    ///
    /// - `AiSchemaResponse` - Structured protocol response.
    pub fn handle(app: &mut App, request: AiSchemaRequest) -> AiSchemaResponse {
        Self::handle_with_hooks(app, request, None)
    }

    /// Dispatches a typed `AiSchemaRequest` against `app` with optional host `AiAppHooks`.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `AiSchemaRequest` - AI Schema v1/v2 command.
    /// - `Option<&AiAppHooks>` - Optional host route/theme/game control hooks.
    ///
    /// # Returns
    ///
    /// - `AiSchemaResponse` - Structured protocol response.
    pub fn handle_with_hooks(
        app: &mut App,
        request: AiSchemaRequest,
        hooks: Option<&AiAppHooks>,
    ) -> AiSchemaResponse {
        Self::handle_with_hooks_and_delta(app, request, hooks, None)
    }

    /// Captures a compact single-line snapshot with stable `e1..` references or a `~/+/-` semantic diff against `diff_since_seq`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `Option<&AiAppHooks>` - Optional host route/scheme/game hooks.
    /// - `&mut AiCompactTracker` - Stateful compact reference and history tracker.
    /// - `Option<u64>` - Optional prior sequence/revision to diff against.
    /// - `usize` - Maximum emitted lines (`0` = unbounded).
    /// - `bool` - Whether to include structured `nodes` ref mappings.
    ///
    /// # Returns
    ///
    /// - `AiCompactSnapshot` - Rendered compact snapshot or semantic diff payload.
    #[must_use]
    pub fn compact_snapshot(
        app: &App,
        hooks: Option<&AiAppHooks>,
        tracker: &mut AiCompactTracker,
        diff_since_seq: Option<u64>,
        max_nodes: usize,
        include_refs: bool,
    ) -> AiCompactSnapshot {
        let snap: AiRuntimeSnapshot = Self::snapshot_with_hooks(app, true, hooks);
        tracker.capture(
            &snap,
            snap.get_scene_revision(),
            diff_since_seq,
            max_nodes,
            include_refs,
        )
    }

    /// Dispatches a typed `AiSchemaRequest` against `app` with optional host `AiAppHooks` and stateful `AiDeltaTracker`.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `AiSchemaRequest` - AI Schema v1/v2 command.
    /// - `Option<&AiAppHooks>` - Optional host route/theme/game control hooks.
    /// - `Option<&mut AiDeltaTracker>` - Optional per-session delta tracker for incremental `QueryDelta`.
    ///
    /// # Returns
    ///
    /// - `AiSchemaResponse` - Structured protocol response.
    pub fn handle_with_hooks_and_delta(
        app: &mut App,
        request: AiSchemaRequest,
        hooks: Option<&AiAppHooks>,
        delta_tracker: Option<&mut AiDeltaTracker>,
    ) -> AiSchemaResponse {
        match request {
            AiSchemaRequest::DescribeSchema => {
                let spec: Value = from_str(AI_SCHEMA_JSON_SPEC).unwrap_or(Value::Null);
                AiSchemaResponse::success(spec)
            }
            AiSchemaRequest::Snapshot {
                include_layout_tree,
            } => {
                let snap: AiRuntimeSnapshot =
                    Self::snapshot_with_hooks(app, include_layout_tree, hooks);
                Self::serialize_json_response(&snap, false)
            }
            AiSchemaRequest::SnapshotV2 {
                include_layout_tree,
                include_rgba_hash,
            } => {
                let capture: AiSameFrameCapture =
                    Self::capture_same_frame(app, include_layout_tree, include_rgba_hash, hooks);
                Self::serialize_json_response(&capture, true)
            }
            AiSchemaRequest::AccessibilityTree => {
                let nodes: Vec<AiA11yNode> = Self::accessibility_tree(app);
                Self::serialize_json_response(&nodes, false)
            }
            AiSchemaRequest::GetConfig { keys } => {
                let config_spec: Value = Self::read_config(app, &keys, hooks);
                AiSchemaResponse::success_v2(config_spec)
            }
            AiSchemaRequest::QueryNodes { selector } => {
                let matches: Vec<AiLayoutNode> = Self::query_nodes_direct(app, &selector);
                Self::serialize_json_response(&matches, false)
            }
            AiSchemaRequest::QueryNodesProjected {
                selector,
                fields,
                offset,
                limit,
            } => {
                let matches: Vec<Value> =
                    Self::query_nodes_projected(app, &selector, &fields, offset, limit);
                Self::serialize_json_response(&matches, true)
            }
            AiSchemaRequest::QuerySubtree {
                root_selector,
                max_depth,
                fields,
            } => {
                let subtree: AiSubtreeResult =
                    Self::query_subtree(app, &root_selector, max_depth, &fields);
                Self::serialize_json_response(&subtree, true)
            }
            AiSchemaRequest::QueryDelta {
                since_revision,
                fields,
            } => {
                let delta: AiRevisionDelta = match delta_tracker {
                    Some(tracker) => tracker.diff(app, since_revision, &fields),
                    None => {
                        let frame_id: u64 = app.get_renderer().get_last_stats().get_frame_index();
                        let cur_rev: u64 = app
                            .get_scene()
                            .with_read(SceneTree::get_revision, app.get_last_rendered_revision());
                        let requires_full: bool = since_revision == 0 || since_revision != cur_rev;
                        AiRevisionDelta::new(
                            since_revision,
                            cur_rev,
                            frame_id,
                            requires_full,
                            Vec::new(),
                            Vec::new(),
                            Vec::new(),
                        )
                    }
                };
                Self::serialize_json_response(&delta, true)
            }
            AiSchemaRequest::CompactSnapshot {
                diff_since_seq,
                max_nodes,
                include_refs,
            } => {
                let compact: AiCompactSnapshot = match delta_tracker {
                    Some(tracker) => Self::compact_snapshot(
                        app,
                        hooks,
                        tracker.get_mut_compact_tracker(),
                        diff_since_seq,
                        max_nodes,
                        include_refs,
                    ),
                    None => {
                        let mut ephemeral: AiCompactTracker = AiCompactTracker::default();
                        Self::compact_snapshot(
                            app,
                            hooks,
                            &mut ephemeral,
                            diff_since_seq,
                            max_nodes,
                            include_refs,
                        )
                    }
                };
                Self::serialize_json_response(&compact, true)
            }
            AiSchemaRequest::CheckActionable { selector } => {
                let report: AiActionabilityReport = Self::check_actionable(app, &selector);
                Self::serialize_json_response(&report, true)
            }
            AiSchemaRequest::HitTest { x: pos_x, y: pos_y } => {
                let res: AiHitTestResult = Self::hit_test_at(app, pos_x, pos_y);
                Self::serialize_json_response(&res, false)
            }
            AiSchemaRequest::ExplainHitTest {
                x: pos_x,
                y: pos_y,
                selector,
            } => {
                let explained: AiHitTestExplanation =
                    Self::explain_hit_test_at(app, pos_x, pos_y, selector.as_ref());
                Self::serialize_json_response(&explained, true)
            }
            AiSchemaRequest::InspectDiagnostics {
                include_layout_tree,
                hit_test_x,
                hit_test_y,
                max_events,
            } => {
                let hit_point: Option<(f32, f32)> = match (hit_test_x, hit_test_y) {
                    (Some(hx), Some(hy)) => Some((hx, hy)),
                    _ => None,
                };
                let diag: AiDebugDiagnostics = Self::inspect_diagnostics(
                    app,
                    hooks,
                    include_layout_tree,
                    hit_point,
                    max_events,
                );
                Self::serialize_json_response(&diag, true)
            }
            AiSchemaRequest::AuditAnomalies {
                strict,
                include_ghost_diff,
                channel_tolerance,
            } => {
                let base_cfg: UiAnomalyAuditConfig = if strict {
                    UiAnomalyAuditConfig::strict()
                } else {
                    UiAnomalyAuditConfig::default()
                };
                let mut cfg: UiAnomalyAuditConfig = base_cfg;
                let _: &mut UiAnomalyAuditConfig = cfg
                    .set_check_stale_ghost_pixels(include_ghost_diff)
                    .set_ghost_channel_tolerance(channel_tolerance);
                let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(app, &cfg);
                Self::serialize_json_response(&report, true)
            }
            AiSchemaRequest::CaptureScreenshot {
                only_on_failure,
                failed,
                path,
                strict_anomalies,
            } => {
                let outcome: AiScreenshotCaptureResult = Self::capture_screenshot_result(
                    app,
                    only_on_failure,
                    failed,
                    path.as_deref(),
                    strict_anomalies,
                );
                Self::serialize_json_response(&outcome, true)
            }
            AiSchemaRequest::ExecuteAction { action } => {
                match Self::execute_single_action(app, action, hooks, false) {
                    Ok((custom_result, _)) => {
                        let snap: AiRuntimeSnapshot = Self::snapshot_with_hooks(app, false, hooks);
                        match to_value(snap) {
                            Ok(mut item_val_local) => {
                                if let Some(extra) = custom_result
                                    && let Some(obj) = item_val_local.as_object_mut()
                                {
                                    let _: Option<Value> =
                                        obj.insert(CONTROL_RESULT_FIELD.to_string(), extra);
                                }
                                AiSchemaResponse::success(item_val_local)
                            }
                            Err(err) => AiSchemaResponse::failure(err.to_string()),
                        }
                    }
                    Err(err) => AiSchemaResponse::failure(err.to_string()),
                }
            }
            AiSchemaRequest::ExecuteBatch {
                actions,
                step_after_each,
                include_snapshot,
            } => {
                let report: AiBatchReport =
                    Self::execute_batch(app, actions, step_after_each, include_snapshot, hooks);
                Self::serialize_json_response(&report, true)
            }
            AiSchemaRequest::RunTestScript { script } => {
                let mut auto: UiAutomator<'_> = UiAutomator::new(app);
                let report: UiTestReport = auto.run_script(&script);
                Self::serialize_json_response(&report, false)
            }
            AiSchemaRequest::RunE2eFlow {
                flow,
                run_id,
                app_build,
            } => {
                let eff_run_id: &str = if run_id.trim().is_empty() {
                    DEFAULT_E2E_RUN_ID
                } else {
                    run_id.as_str()
                };
                let eff_build: &str = if app_build.trim().is_empty() {
                    DEFAULT_E2E_APP_BUILD
                } else {
                    app_build.as_str()
                };
                let replayer: UiE2eReplayer = UiE2eReplayer::for_build(eff_build);
                let result: UiE2eResultV1 = replayer.replay_once(app, &flow, eff_run_id);
                Self::serialize_json_response(&result, true)
            }
            AiSchemaRequest::VerifyProtocol {
                suite,
                fail_fast,
                multi_viewport,
            } => {
                let mut config: VerifyRunConfig = VerifyRunConfig::default();
                let _: &mut VerifyRunConfig = config
                    .set_suite_filter(suite)
                    .set_fail_fast(fail_fast)
                    .set_multi_viewport(multi_viewport);
                let report: VerifyProtocolReportV1 =
                    run_live_verify_protocol_with_config(app, &config, hooks);
                Self::serialize_json_response(&report, true)
            }
            AiSchemaRequest::DisplaySnapshot => {
                let snap: VerifyDisplaySnapshotV1 = capture_display_snapshot(app);
                Self::serialize_json_response(&snap, true)
            }
            AiSchemaRequest::EventTrace => {
                let active_route: Option<String> =
                    hooks.and_then(|hook_ref: &AiAppHooks| hook_ref.read_route());
                let trace: VerifyEventTraceV1 =
                    capture_event_trace(Some(app), active_route.as_deref());
                Self::serialize_json_response(&trace, true)
            }
            AiSchemaRequest::RuntimeTelemetry => {
                let tele: VerifyRuntimeTelemetryV1 = capture_runtime_telemetry(app);
                Self::serialize_json_response(&tele, true)
            }
            AiSchemaRequest::PanicForensics => {
                let feed: VerifyPanicForensicsReportV1 = capture_panic_forensics_report();
                Self::serialize_json_response(&feed, true)
            }
        }
    }

    /// Reads active core and host-application configuration values without traversing the layout tree.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `&[String]` - Optional key whitelist (empty returns all exposed configuration keys).
    /// - `Option<&AiAppHooks>` - Optional host configuration reader hooks.
    ///
    /// # Returns
    ///
    /// - `Value` - Structured JSON object mapping configuration keys to their current values.
    #[must_use]
    pub fn read_config(app: &App, keys: &[String], hooks: Option<&AiAppHooks>) -> Value {
        let ws: WindowState = app.get_window_state();
        let stats: FrameStats = app.get_renderer().get_last_stats();
        let mut out: Map<String, Value> = Map::new();
        let _: Option<Value> = out.insert(
            CONFIG_KEY_FPS_LIMIT.to_string(),
            match app.fps_limit() {
                Some(fps) => Value::from(fps),
                None => Value::Null,
            },
        );
        let mut label_str: Map<String, Value> = Map::new();
        let _: Option<Value> = label_str.insert(
            CONFIG_FIELD_WIDTH.to_string(),
            Value::from(ws.get_logical_width()),
        );
        let _: Option<Value> = label_str.insert(
            CONFIG_FIELD_HEIGHT.to_string(),
            Value::from(ws.get_logical_height()),
        );
        let _: Option<Value> = label_str.insert(
            CONFIG_FIELD_SCALE.to_string(),
            Value::from(ws.get_scale_factor()),
        );
        let _: Option<Value> =
            out.insert(CONFIG_KEY_VIEWPORT.to_string(), Value::Object(label_str));
        let _: Option<Value> = out.insert(
            CONFIG_KEY_THEME_MODE.to_string(),
            Value::String(Self::theme_mode_label(app.get_context().theme_mode()).to_string()),
        );
        let _: Option<Value> = out.insert(
            CONFIG_KEY_RENDER_MODE.to_string(),
            Value::String(Self::render_mode_label(stats.get_active_mode()).to_string()),
        );
        let _: Option<Value> = out.insert(
            CONFIG_KEY_RENDER_BACKEND.to_string(),
            Value::String(Self::graphics_backend_label(stats.get_active_backend()).to_string()),
        );
        let _: Option<Value> = out.insert(
            CONFIG_KEY_PLATFORM.to_string(),
            Value::String(Self::platform_kind_label(app.platform_kind()).to_string()),
        );
        if let Some(route) = hooks.and_then(AiAppHooks::read_route) {
            let _: Option<Value> = out.insert(CONFIG_KEY_ROUTE.to_string(), Value::String(route));
        }
        if let Some(scheme) = hooks.and_then(AiAppHooks::read_scheme) {
            let _: Option<Value> =
                out.insert(CONFIG_KEY_THEME_SCHEME.to_string(), Value::String(scheme));
        }
        if let Some(Value::Object(host_map)) =
            hooks.and_then(|height_val: &AiAppHooks| height_val.read_config(keys))
        {
            for (entry_index, item_val) in host_map.into_iter() {
                let _: Option<Value> = out.insert(entry_index, item_val);
            }
        }
        if keys.is_empty() {
            return Value::Object(out);
        }
        let wanted: HashSet<&str> = keys.iter().map(String::as_str).collect();
        let mut filtered: Map<String, Value> = Map::new();
        for (axis_index, tex_v) in out.into_iter() {
            if wanted.contains(axis_index.as_str()) {
                let _: Option<Value> = filtered.insert(axis_index, tex_v);
            }
        }
        Value::Object(filtered)
    }

    /// Applies a single configuration key/value mutation to core `App` state or registered host hooks without stepping a frame.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `&str` - Dot-separated configuration key.
    /// - `&Value` - Target JSON configuration value.
    /// - `Option<&AiAppHooks>` - Optional host configuration hooks.
    ///
    /// # Returns
    ///
    /// - `Result<Value, AutomationError>` - Applied confirmation JSON value or error.
    fn apply_single_config(
        app: &mut App,
        key: &str,
        value: &Value,
        hooks: Option<&AiAppHooks>,
    ) -> Result<Value, AutomationError> {
        if key == CONFIG_KEY_FPS_LIMIT {
            let limit: Option<u32> = if value.is_null() {
                None
            } else if let Some(item_count) = value.as_u64() {
                if item_count == 0 {
                    None
                } else {
                    Some(item_count as u32)
                }
            } else {
                return Err(AutomationError::RuntimeError(
                    ERR_FPS_LIMIT_TYPE.to_string(),
                ));
            };
            app.set_fps_limit(limit);
            return Ok(match limit {
                Some(fps) => Value::from(fps),
                None => Value::Null,
            });
        }
        if key == CONFIG_KEY_VIEWPORT {
            let width: u32 = value
                .get(CONFIG_FIELD_WIDTH)
                .and_then(Value::as_u64)
                .map(|width_val: u64| width_val as u32)
                .ok_or_else(|| AutomationError::RuntimeError(ERR_VIEWPORT_TYPE.to_string()))?;
            let height: u32 = value
                .get(CONFIG_FIELD_HEIGHT)
                .and_then(Value::as_u64)
                .map(|height_val: u64| height_val as u32)
                .ok_or_else(|| AutomationError::RuntimeError(ERR_VIEWPORT_TYPE.to_string()))?;
            let scale: f32 = value
                .get(CONFIG_FIELD_SCALE)
                .and_then(Value::as_f64)
                .map(|source_val: f64| source_val as f32)
                .unwrap_or_else(|| app.get_window_state().get_scale_factor());
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::Resized(
                wid,
                width.max(64),
                height.max(64),
                scale,
            ));
            let mut res: Map<String, Value> = Map::new();
            let _: Option<Value> =
                res.insert(CONFIG_FIELD_WIDTH.to_string(), Value::from(width.max(64)));
            let _: Option<Value> =
                res.insert(CONFIG_FIELD_HEIGHT.to_string(), Value::from(height.max(64)));
            let _: Option<Value> = res.insert(CONFIG_FIELD_SCALE.to_string(), Value::from(scale));
            return Ok(Value::Object(res));
        }
        if let Some(span_height) = hooks
            && span_height.has_config_handler()
        {
            return span_height
                .invoke_set_config(key, value)
                .map_err(AutomationError::RuntimeError);
        }
        if key == CONFIG_KEY_ROUTE {
            let route: &str = value
                .as_str()
                .ok_or_else(|| AutomationError::RuntimeError(ERR_ROUTE_TYPE.to_string()))?;
            return match hooks {
                Some(half_extent) => half_extent
                    .invoke_navigate(route)
                    .map(|()| Value::String(route.to_string()))
                    .map_err(AutomationError::RuntimeError),
                None => Err(AutomationError::RuntimeError(
                    ERR_NO_NAVIGATE_HOOK.to_string(),
                )),
            };
        }
        if key == CONFIG_KEY_THEME_SCHEME {
            let scheme: &str = value
                .as_str()
                .ok_or_else(|| AutomationError::RuntimeError(ERR_THEME_SCHEME_TYPE.to_string()))?;
            return match hooks {
                Some(height_val_primary) => height_val_primary
                    .invoke_set_theme(Some(scheme), None)
                    .map(|()| Value::String(scheme.to_string()))
                    .map_err(AutomationError::RuntimeError),
                None => Err(AutomationError::RuntimeError(ERR_NO_THEME_HOOK.to_string())),
            };
        }
        if key == CONFIG_KEY_THEME_MODE {
            let mode: &str = value
                .as_str()
                .ok_or_else(|| AutomationError::RuntimeError(ERR_THEME_MODE_TYPE.to_string()))?;
            return match hooks {
                Some(height_val_secondary) => height_val_secondary
                    .invoke_set_theme(None, Some(mode))
                    .map(|()| Value::String(mode.to_string()))
                    .map_err(AutomationError::RuntimeError),
                None => {
                    let wid: WindowId = app.get_window_state().get_id();
                    let parsed: ThemeMode = if mode.eq_ignore_ascii_case(THEME_MODE_DARK) {
                        ThemeMode::Dark
                    } else {
                        ThemeMode::Light
                    };
                    app.dispatch_window_event(WindowEvent::ThemeChanged(wid, parsed));
                    Ok(Value::String(Self::theme_mode_label(parsed).to_string()))
                }
            };
        }
        Err(AutomationError::RuntimeError(
            ERR_NO_CONFIG_HOOK.to_string(),
        ))
    }

    /// Executes a single `AiAction`, optionally deferring the frame render step for coalesced batching.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `AiAction` - Action command to execute.
    /// - `Option<&AiAppHooks>` - Optional host route/theme/config/game hooks.
    /// - `bool` - When `true`, defers stepping the frame for state-only actions (`SetConfig`, `ApplyConfig`, `Navigate`, `SetTheme`, `SetFpsLimit`).
    ///
    /// # Returns
    ///
    /// - `Result<(Option<Value>, bool), AutomationError>` - `(optional_result_payload, deferred_frame_step_pending)`.
    fn execute_single_action(
        app: &mut App,
        action: AiAction,
        hooks: Option<&AiAppHooks>,
        defer_step: bool,
    ) -> Result<(Option<Value>, bool), AutomationError> {
        match action {
            AiAction::Click { selector } => UiAutomator::new(app)
                .click(&selector)
                .map(|_: FrameStats| (None, false)),
            AiAction::ClickAt { x: pos_x, y: pos_y } => UiAutomator::new(app)
                .click_at(pos_x, pos_y)
                .map(|_: FrameStats| (None, false)),
            AiAction::DoubleClick { selector } => UiAutomator::new(app)
                .double_click(&selector)
                .map(|_: FrameStats| (None, false)),
            AiAction::Hover { selector } => UiAutomator::new(app)
                .hover(&selector)
                .map(|_: FrameStats| (None, false)),
            AiAction::Focus { selector } => UiAutomator::new(app)
                .focus(&selector)
                .map(|_: FrameStats| (None, false)),
            AiAction::TypeText { selector, text } => UiAutomator::new(app)
                .type_text(&selector, &text)
                .map(|_: FrameStats| (None, false)),
            AiAction::ClearInput { selector } => UiAutomator::new(app)
                .clear_input(&selector)
                .map(|_: FrameStats| (None, false)),
            AiAction::Drag { from, to } => UiAutomator::new(app)
                .drag(&from, &to)
                .map(|_: FrameStats| (None, false)),
            AiAction::DragPoints {
                from_x,
                from_y,
                to_x,
                to_y,
            } => UiAutomator::new(app)
                .drag_points(from_x, from_y, to_x, to_y)
                .map(|_: FrameStats| (None, false)),
            AiAction::Gesture {
                gesture,
                x: coord_x,
                y: coord_y,
                dx,
                dy,
                scale,
            } => UiAutomator::new(app)
                .gesture(gesture, coord_x, coord_y, dx, dy, scale)
                .map(|_: FrameStats| (None, false)),
            AiAction::Scroll { selector, dx, dy } => UiAutomator::new(app)
                .scroll(&selector, dx, dy)
                .map(|_: FrameStats| (None, false)),
            AiAction::PressKey { key } => UiAutomator::new(app)
                .press_key_name(&key)
                .map(|_: FrameStats| (None, false)),
            AiAction::Resize {
                width,
                height,
                scale,
            } => {
                if defer_step {
                    let wid: WindowId = app.get_window_state().get_id();
                    app.dispatch_window_event(WindowEvent::Resized(
                        wid,
                        width.max(64),
                        height.max(64),
                        scale,
                    ));
                    Ok((None, true))
                } else {
                    UiAutomator::new(app)
                        .resize(width, height, scale)
                        .map(|_: FrameStats| (None, false))
                }
            }
            AiAction::StepFrames { count } => UiAutomator::new(app)
                .step_frames(count)
                .map(|_: FrameStats| (None, false)),
            AiAction::StepGame { dt_secs, frames } => UiAutomator::new(app)
                .step_game(dt_secs, frames)
                .map(|_: FrameStats| (None, false)),
            AiAction::SetFpsLimit { fps } => {
                if defer_step {
                    app.set_fps_limit(fps);
                    Ok((None, true))
                } else {
                    UiAutomator::new(app)
                        .set_fps_limit(fps)
                        .map(|_: FrameStats| (None, false))
                }
            }
            AiAction::Navigate { route } => match hooks {
                Some(height_val) => {
                    height_val
                        .invoke_navigate(&route)
                        .map_err(AutomationError::RuntimeError)?;
                    if defer_step {
                        Ok((None, true))
                    } else {
                        UiAutomator::new(app)
                            .step()
                            .map(|_: FrameStats| (None, false))
                    }
                }
                None => Err(AutomationError::RuntimeError(
                    ERR_NO_NAVIGATE_HOOK.to_string(),
                )),
            },
            AiAction::SetTheme { scheme, mode } => {
                match hooks {
                    Some(span_height) => {
                        span_height
                            .invoke_set_theme(scheme.as_deref(), mode.as_deref())
                            .map_err(AutomationError::RuntimeError)?;
                    }
                    None => {
                        if let Some(matrix_elems) = mode.as_deref() {
                            let wid: WindowId = app.get_window_state().get_id();
                            let parsed: ThemeMode =
                                if matrix_elems.eq_ignore_ascii_case(THEME_MODE_DARK) {
                                    ThemeMode::Dark
                                } else {
                                    ThemeMode::Light
                                };
                            app.dispatch_window_event(WindowEvent::ThemeChanged(wid, parsed));
                        } else {
                            return Err(AutomationError::RuntimeError(
                                ERR_NO_THEME_HOOK.to_string(),
                            ));
                        }
                    }
                }
                if defer_step {
                    Ok((None, true))
                } else {
                    UiAutomator::new(app)
                        .step()
                        .map(|_: FrameStats| (None, false))
                }
            }
            AiAction::SetConfig { key, value } => {
                let applied: Value = Self::apply_single_config(app, &key, &value, hooks)?;
                let mut map: Map<String, Value> = Map::new();
                let _: Option<Value> = map.insert(key, applied);
                if defer_step {
                    Ok((Some(Value::Object(map)), true))
                } else {
                    UiAutomator::new(app)
                        .step()
                        .map(|_: FrameStats| (Some(Value::Object(map)), false))
                }
            }
            AiAction::ApplyConfig { entries } => {
                let mut applied_map: Map<String, Value> = Map::new();
                for (key, value) in entries.into_iter() {
                    let applied: Value = Self::apply_single_config(app, &key, &value, hooks)?;
                    let _: Option<Value> = applied_map.insert(key, applied);
                }
                if defer_step {
                    Ok((Some(Value::Object(applied_map)), true))
                } else {
                    UiAutomator::new(app)
                        .step()
                        .map(|_: FrameStats| (Some(Value::Object(applied_map)), false))
                }
            }
            AiAction::GameControl { command, payload } => match hooks {
                Some(half_extent) => half_extent
                    .invoke_game_control(&command, &payload)
                    .map_err(AutomationError::RuntimeError)
                    .and_then(|val: Value| {
                        UiAutomator::new(app)
                            .step_game(1.0 / 60.0, 1)
                            .map(|_: FrameStats| (Some(val), false))
                    }),
                None => Err(AutomationError::RuntimeError(ERR_NO_GAME_HOOK.to_string())),
            },
            AiAction::RightClick { selector } => UiAutomator::new(app)
                .right_click(&selector)
                .map(|_: FrameStats| (None, false)),
            AiAction::RightClickAt { x: pos_x, y: pos_y } => UiAutomator::new(app)
                .right_click_at(pos_x, pos_y)
                .map(|_: FrameStats| (None, false)),
            AiAction::DoubleClickAt { x: pos_x, y: pos_y } => UiAutomator::new(app)
                .double_click_at(pos_x, pos_y)
                .map(|_: FrameStats| (None, false)),
            AiAction::HoverAt { x: pos_x, y: pos_y } => UiAutomator::new(app)
                .hover_at(pos_x, pos_y)
                .map(|_: FrameStats| (None, false)),
            AiAction::WheelAt {
                x: pos_x,
                y: pos_y,
                dx,
                dy,
            } => UiAutomator::new(app)
                .wheel_at(pos_x, pos_y, dx, dy)
                .map(|_: FrameStats| (None, false)),
            AiAction::ScrollToNode { selector } => UiAutomator::new(app)
                .scroll_to_node(&selector)
                .map(|_: FrameStats| (None, false)),
            AiAction::ReplaceText { selector, text } => UiAutomator::new(app)
                .replace_text(&selector, &text)
                .map(|_: FrameStats| (None, false)),
            AiAction::PressKeyWithModifiers {
                key,
                shift,
                ctrl,
                alt,
                meta,
            } => UiAutomator::new(app)
                .press_key_name_with_modifiers(&key, Modifiers::new(shift, ctrl, alt, meta))
                .map(|_: FrameStats| (None, false)),
            AiAction::PressKeyChord { chord } => UiAutomator::new(app)
                .press_chord(&chord)
                .map(|_: FrameStats| (None, false)),
            AiAction::ImePreedit { text, cursor } => UiAutomator::new(app)
                .ime_preedit(&text, cursor)
                .map(|_: FrameStats| (None, false)),
            AiAction::ImeCommit { text } => UiAutomator::new(app)
                .ime_commit(&text)
                .map(|_: FrameStats| (None, false)),
            AiAction::ImeDisable => UiAutomator::new(app)
                .ime_disable()
                .map(|_: FrameStats| (None, false)),
            AiAction::WaitForSelector {
                selector,
                max_frames,
            } => UiAutomator::new(app)
                .wait_until(&selector, max_frames.max(1))
                .map(|_: AiLayoutNode| (None, false)),
            AiAction::WaitForText {
                selector,
                expected,
                exact,
                max_frames,
            } => UiAutomator::new(app)
                .wait_for_text(selector.as_ref(), &expected, exact, max_frames)
                .map(|_: usize| (None, false)),
            AiAction::WaitForIdle { max_frames } => UiAutomator::new(app)
                .wait_for_idle(max_frames)
                .map(|_: usize| (None, false)),
            AiAction::SetDpr { scale } => {
                if defer_step {
                    let clamped: f32 = if scale.is_finite() {
                        scale.clamp(0.5, 8.0)
                    } else {
                        1.0
                    };
                    let ws: WindowState = app.get_window_state();
                    let wid: WindowId = ws.get_id();
                    let width: u32 = ws.get_logical_width().round().max(64.0) as u32;
                    let height: u32 = ws.get_logical_height().round().max(64.0) as u32;
                    app.dispatch_window_event(WindowEvent::Resized(wid, width, height, clamped));
                    Ok((None, true))
                } else {
                    UiAutomator::new(app)
                        .set_dpr(scale)
                        .map(|_: FrameStats| (None, false))
                }
            }
            AiAction::AssertVisible { selector } => UiAutomator::new(app)
                .assert_visible(&selector)
                .map(|()| (None, false)),
            AiAction::AssertNotVisible { selector } => UiAutomator::new(app)
                .assert_not_visible(&selector)
                .map(|()| (None, false)),
            AiAction::AssertText {
                selector,
                expected,
                exact,
            } => {
                let auto: UiAutomator<'_> = UiAutomator::new(app);
                let res: Result<(), AutomationError> = if exact {
                    auto.assert_text_equals(&selector, &expected)
                } else {
                    auto.assert_text_contains(&selector, &expected)
                };
                res.map(|()| (None, false))
            }
            AiAction::AssertBounds {
                selector,
                expected,
                tolerance_px,
            } => UiAutomator::new(app)
                .assert_bounds(&selector, expected, tolerance_px)
                .map(|()| (None, false)),
            AiAction::AssertNoAnomalies { strict } => {
                let auto: UiAutomator<'_> = UiAutomator::new(app);
                let res: Result<(), AutomationError> = if strict {
                    auto.assert_no_ui_anomalies_strict()
                } else {
                    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
                    auto.assert_no_ui_anomalies(&cfg)
                };
                res.map(|()| (None, false))
            }
            AiAction::AssertNoGhostDiff { channel_tolerance } => UiAutomator::new(app)
                .assert_no_ghost_diff(channel_tolerance)
                .map(|()| (None, false)),
            AiAction::CaptureFailScreenshot { failed, path } => UiAutomator::new(app)
                .capture_failure_screenshot(failed, path.as_deref())
                .map(|written: Option<String>| {
                    let payload: Option<Value> = written.map(|file_path: String| {
                        let mut map: Map<String, Value> = Map::new();
                        let _: Option<Value> = map.insert(
                            SCREENSHOT_RESULT_FIELD.to_string(),
                            Value::String(file_path),
                        );
                        Value::Object(map)
                    });
                    (payload, false)
                }),
        }
    }

    /// Returns `true` when `action` relies on fresh laid-out screen coordinates and requires any deferred config/route changes to flush first.
    ///
    /// # Arguments
    ///
    /// - `&AiAction` - Candidate action.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when layout must be up to date before executing `action`.
    #[must_use]
    fn action_requires_fresh_layout(action: &AiAction) -> bool {
        !matches!(
            action,
            AiAction::SetConfig { .. }
                | AiAction::ApplyConfig { .. }
                | AiAction::Navigate { .. }
                | AiAction::SetTheme { .. }
                | AiAction::SetFpsLimit { .. }
                | AiAction::Resize { .. }
                | AiAction::SetDpr { .. }
        )
    }

    /// Executes an ordered batch of actions in a single protocol call, coalescing consecutive config/route/theme updates into one render frame when `step_after_each == false`.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `Vec<AiAction>` - Ordered actions to execute.
    /// - `bool` - When `true`, steps a frame after every action; when `false`, coalesces consecutive state-only actions.
    /// - `bool` - When `true`, attaches a lightweight post-batch `AiRuntimeSnapshot` (without full layout tree).
    /// - `Option<&AiAppHooks>` - Optional host route/theme/config/game hooks.
    ///
    /// # Returns
    ///
    /// - `AiBatchReport` - Per-step execution outcomes, frame telemetry, layout anomalies, and optional snapshot.
    pub fn execute_batch(
        app: &mut App,
        actions: Vec<AiAction>,
        step_after_each: bool,
        include_snapshot: bool,
        hooks: Option<&AiAppHooks>,
    ) -> AiBatchReport {
        let total_steps: usize = actions.len();
        let mut steps: Vec<AiBatchStepResult> = Vec::with_capacity(total_steps);
        let mut completed_steps: usize = 0;
        let mut all_ok: bool = true;
        let mut pending_step: bool = false;
        for (idx, action) in actions.into_iter().enumerate() {
            if pending_step && Self::action_requires_fresh_layout(&action) {
                if let Err(err) = UiAutomator::new(app).step() {
                    steps.push(AiBatchStepResult::new(
                        idx,
                        false,
                        None,
                        Some(err.to_string()),
                    ));
                    all_ok = false;
                    pending_step = false;
                    break;
                }
                pending_step = false;
            }
            let defer: bool = !step_after_each;
            match Self::execute_single_action(app, action, hooks, defer) {
                Ok((res_val, deferred)) => {
                    if deferred {
                        pending_step = true;
                    }
                    completed_steps += 1;
                    steps.push(AiBatchStepResult::new(idx, true, res_val, None));
                }
                Err(err) => {
                    steps.push(AiBatchStepResult::new(
                        idx,
                        false,
                        None,
                        Some(err.to_string()),
                    ));
                    all_ok = false;
                    break;
                }
            }
        }
        if pending_step {
            let _: Result<FrameStats, AutomationError> = UiAutomator::new(app).step();
        }
        let ws: WindowState = app.get_window_state();
        let frame_id: u64 = app.get_renderer().get_last_stats().get_frame_index();
        let (scene_revision, anomalies): (u64, Vec<AiLayoutAnomaly>) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut found: Vec<AiLayoutAnomaly> = Vec::new();
                let mut scratch: Vec<(u32, AiRect)> = Vec::with_capacity(16);
                Self::detect_anomalies_direct(
                    tree,
                    tree.get_root(),
                    Point::new(0.0, 0.0),
                    ws.get_logical_width(),
                    (true, false),
                    &mut scratch,
                    &mut found,
                );
                (tree.get_revision(), found)
            },
            (app.get_last_rendered_revision(), Vec::new()),
        );
        let snapshot: Option<AiRuntimeSnapshot> = if include_snapshot {
            Some(Self::snapshot_with_hooks(app, false, hooks))
        } else {
            None
        };
        AiBatchReport {
            ok: all_ok,
            completed_steps,
            total_steps,
            frame_id,
            scene_revision,
            steps,
            anomalies,
            snapshot,
        }
    }

    /// Parses a cross-platform `euv://automation/...` deep-link URI into a typed `AiSchemaRequest`.
    ///
    /// Supported forms across Desktop, Web, Android, iOS, and HarmonyOS:
    /// - `euv://automation/config?route=/markdown&theme.mode=Dark&fps_limit=60`
    /// - `euv://automation/navigate?route=/charts`
    /// - `euv://automation/get_config?keys=route,theme.mode`
    /// - `euv://automation/request?json=<url-encoded-AiSchemaRequest>`
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw custom protocol URI.
    ///
    /// # Returns
    ///
    /// - `Option<AiSchemaRequest>` - Decoded request if `uri` matches the `euv://automation` scheme.
    #[must_use]
    pub fn parse_protocol_uri(uri: &str) -> Option<AiSchemaRequest> {
        let trimmed: &str = uri.trim();
        let rest: &str = trimmed
            .strip_prefix(URI_PREFIX_AUTOMATION)
            .or_else(|| trimmed.strip_prefix(URI_PREFIX_CONTROL))?;
        let (path_part, query_part): (&str, &str) = rest.split_once('?').unwrap_or((rest, ""));
        let command: &str = path_part.trim_matches('/');
        let mut params: BTreeMap<String, String> = BTreeMap::new();
        for pair in query_part.split('&') {
            if pair.is_empty() {
                continue;
            }
            if let Some((entry_index, item_val)) = pair.split_once('=') {
                let dk: String = Self::percent_decode(entry_index);
                let dv: String = Self::percent_decode(item_val);
                if !dk.is_empty() {
                    let _: Option<String> = params.insert(dk, dv);
                }
            }
        }
        match command {
            URI_CMD_REQUEST => {
                let raw_json: &String = params.get(URI_PARAM_JSON)?;
                from_str::<AiSchemaRequest>(raw_json).ok()
            }
            URI_CMD_SNAPSHOT => Some(AiSchemaRequest::Snapshot {
                include_layout_tree: params
                    .get(URI_PARAM_INCLUDE_LAYOUT_TREE)
                    .map(|val: &String| val != URI_BOOL_FALSE && val != URI_BOOL_ZERO)
                    .unwrap_or(true),
            }),
            URI_CMD_SNAPSHOT_V2 => Some(AiSchemaRequest::SnapshotV2 {
                include_layout_tree: params
                    .get(URI_PARAM_INCLUDE_LAYOUT_TREE)
                    .map(|val: &String| val != URI_BOOL_FALSE && val != URI_BOOL_ZERO)
                    .unwrap_or(true),
                include_rgba_hash: params
                    .get(URI_PARAM_INCLUDE_RGBA_HASH)
                    .map(|val: &String| val == URI_BOOL_TRUE || val == URI_BOOL_ONE)
                    .unwrap_or(false),
            }),
            URI_CMD_QUERY => {
                let selector: UiSelector = if let Some(tid) = params.get(URI_PARAM_TEST_ID) {
                    UiSelector::test_id(tid)
                } else if let Some(skey) = params.get(URI_PARAM_STABLE_KEY) {
                    UiSelector::stable_key(skey)
                } else if let Some(label_text) = params.get(URI_PARAM_LABEL) {
                    UiSelector::a11y_label(label_text)
                } else {
                    let txt: &String = params.get(URI_PARAM_TEXT)?;
                    UiSelector::text(txt)
                };
                Some(AiSchemaRequest::QueryNodes { selector })
            }
            URI_CMD_CLICK => {
                let selector: UiSelector = if let Some(tid) = params.get(URI_PARAM_TEST_ID) {
                    UiSelector::test_id(tid)
                } else if let Some(skey) = params.get(URI_PARAM_STABLE_KEY) {
                    UiSelector::stable_key(skey)
                } else {
                    let caption_label: &String = params.get(URI_PARAM_LABEL)?;
                    UiSelector::a11y_label(caption_label)
                };
                Some(AiSchemaRequest::ExecuteAction {
                    action: AiAction::Click { selector },
                })
            }
            URI_CMD_GET_CONFIG => {
                let keys: Vec<String> = params
                    .get(URI_PARAM_KEYS)
                    .map(|label_str: &String| {
                        label_str
                            .split(',')
                            .map(str::trim)
                            .filter(|axis_index: &&str| !axis_index.is_empty())
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                Some(AiSchemaRequest::GetConfig { keys })
            }
            URI_CMD_NAVIGATE => {
                let route: String = params.get(URI_PARAM_ROUTE)?.clone();
                Some(AiSchemaRequest::ExecuteAction {
                    action: AiAction::Navigate { route },
                })
            }
            URI_CMD_CONFIG => {
                if params.is_empty() {
                    return Some(AiSchemaRequest::GetConfig { keys: Vec::new() });
                }
                let mut entries: BTreeMap<String, Value> = BTreeMap::new();
                for (key_val, tex_v) in params.into_iter() {
                    let parsed: Value = from_str::<Value>(&tex_v).unwrap_or(Value::String(tex_v));
                    let _: Option<Value> = entries.insert(key_val, parsed);
                }
                Some(AiSchemaRequest::ExecuteAction {
                    action: AiAction::ApplyConfig { entries },
                })
            }
            _ => None,
        }
    }

    /// Decodes a minimal percent-encoded URI component (`%XX` and `+` -> space).
    ///
    /// # Arguments
    ///
    /// - `&str` - Percent-encoded slice.
    ///
    /// # Returns
    ///
    /// - `String` - Decoded UTF-8 string.
    #[must_use]
    fn percent_decode(input: &str) -> String {
        let bytes: &[u8] = input.as_bytes();
        let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
        let mut item_index: usize = 0;
        while item_index < bytes.len() {
            match bytes[item_index] {
                URI_BYTE_PLUS => {
                    out.push(URI_BYTE_SPACE);
                    item_index += 1;
                }
                URI_BYTE_PERCENT if item_index + 2 < bytes.len() => {
                    let hi: Option<u8> = Self::hex_nibble(bytes[item_index + 1]);
                    let lo: Option<u8> = Self::hex_nibble(bytes[item_index + 2]);
                    if let (Some(height_val), Some(line_item)) = (hi, lo) {
                        out.push((height_val << 4) | line_item);
                        item_index += 3;
                    } else {
                        out.push(URI_BYTE_PERCENT);
                        item_index += 1;
                    }
                }
                other => {
                    out.push(other);
                    item_index += 1;
                }
            }
        }
        String::from_utf8(out).unwrap_or_else(|_| input.to_string())
    }

    /// Converts a single ASCII hex digit byte into its numeric nibble value (`0..=15`).
    ///
    /// # Arguments
    ///
    /// - `u8` - ASCII byte.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Numeric value `0..=15` when valid hex.
    #[must_use]
    fn hex_nibble(blue_val: u8) -> Option<u8> {
        match blue_val {
            ASCII_BYTE_ZERO..=ASCII_BYTE_NINE => Some(blue_val - ASCII_BYTE_ZERO),
            ASCII_BYTE_LOWER_A..=ASCII_BYTE_LOWER_F => Some(blue_val - ASCII_BYTE_LOWER_A + 10),
            ASCII_BYTE_UPPER_A..=ASCII_BYTE_UPPER_F => Some(blue_val - ASCII_BYTE_UPPER_A + 10),
            _ => None,
        }
    }

    /// Parses a raw JSON `AiSchemaRequest`, executes it against `app`, and returns JSON output.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `&str` - Raw JSON request string.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized `AiSchemaResponse` JSON string.
    pub fn handle_json(app: &mut App, request_json: &str) -> String {
        Self::handle_json_with_hooks(app, request_json, None)
    }

    /// Parses a raw JSON `AiSchemaRequest`, executes it against `app` with optional `AiAppHooks`, and returns JSON output.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `&str` - Raw JSON request string.
    /// - `Option<&AiAppHooks>` - Optional host telemetry and control hooks.
    ///
    /// # Returns
    ///
    /// - `String` - Serialized `AiSchemaResponse` JSON string.
    pub fn handle_json_with_hooks(
        app: &mut App,
        request_json: &str,
        hooks: Option<&AiAppHooks>,
    ) -> String {
        let resp: AiSchemaResponse = match from_str::<AiSchemaRequest>(request_json) {
            Ok(req) => Self::handle_with_hooks(app, req, hooks),
            Err(err) => AiSchemaResponse::failure(format!("{ERR_INVALID_REQUEST_JSON}: {err}")),
        };
        to_string(&resp).unwrap_or_default()
    }

    /// Parses and executes a cross-platform `euv://automation/...` protocol URI against `app` with optional `AiAppHooks`.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `&str` - Raw custom protocol URI.
    /// - `Option<&AiAppHooks>` - Optional host telemetry and control hooks.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Serialized `AiSchemaResponse` JSON string if `uri` matched the automation protocol.
    pub fn handle_uri_with_hooks(
        app: &mut App,
        uri: &str,
        hooks: Option<&AiAppHooks>,
    ) -> Option<String> {
        let req: AiSchemaRequest = Self::parse_protocol_uri(uri)?;
        let resp: AiSchemaResponse = Self::handle_with_hooks(app, req, hooks);
        Some(to_string(&resp).unwrap_or_default())
    }

    /// Parses a JSON string into a `serde_json::Value` (falling back to `Value::Null` on error).
    ///
    /// # Arguments
    ///
    /// - `&str` - JSON payload string.
    ///
    /// # Returns
    ///
    /// - `Value` - Parsed JSON value.
    #[must_use]
    pub fn parse_json_value(raw: &str) -> Value {
        from_str(raw).unwrap_or(Value::Null)
    }

    /// Serializes a full pretty-printed `AiRuntimeSnapshot` JSON string for AI inspection.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `String` - Pretty-printed JSON snapshot string.
    #[must_use]
    pub fn snapshot_pretty_json(app: &App) -> String {
        Self::snapshot_pretty_json_with_hooks(app, None)
    }

    /// Serializes a full pretty-printed `AiRuntimeSnapshot` JSON string enriched with optional `AiAppHooks`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    /// - `Option<&AiAppHooks>` - Optional host telemetry hooks.
    ///
    /// # Returns
    ///
    /// - `String` - Pretty-printed JSON snapshot string.
    #[must_use]
    pub fn snapshot_pretty_json_with_hooks(app: &App, hooks: Option<&AiAppHooks>) -> String {
        let snap: AiRuntimeSnapshot = Self::snapshot_with_hooks(app, true, hooks);
        to_string_pretty(&snap).unwrap_or_default()
    }
}

/// Optional accessibility state accessors for `AiA11yNode`.
impl AiA11yNode {
    /// Returns the optional checked/toggled state for switches and checkboxes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility node reference.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Checked state if present.
    #[must_use]
    pub fn checked_state(&self) -> Option<bool> {
        let Self { checked, .. } = self;
        *checked
    }

    /// Returns the optional expanded/collapsed state for disclosures and accordions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility node reference.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Expanded state if present.
    #[must_use]
    pub fn expanded_state(&self) -> Option<bool> {
        let Self { expanded, .. } = self;
        *expanded
    }

    /// Returns the optional selected state for tabs, options, and tree items.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility node reference.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Selected state if present.
    #[must_use]
    pub fn selected_state(&self) -> Option<bool> {
        let Self { selected, .. } = self;
        *selected
    }

    /// Returns the optional `(min, max, now)` numeric range tuple.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Accessibility node reference.
    ///
    /// # Returns
    ///
    /// - `(Option<f32>, Option<f32>, Option<f32>)` - Optional numeric range bounds.
    #[must_use]
    pub fn value_range(&self) -> (Option<f32>, Option<f32>, Option<f32>) {
        let Self {
            value_min,
            value_max,
            value_now,
            ..
        } = self;
        (*value_min, *value_max, *value_now)
    }
}
