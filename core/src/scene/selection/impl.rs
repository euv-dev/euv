use super::*;

/// Character-range queries and text extraction helpers for `SelectionState`.
impl SelectionState {
    /// Constructs a single-node character-range selection on `node_id`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Target `NodeKind::Text` node handle.
    /// - `usize` - Anchor character index.
    /// - `usize` - Focus character index.
    ///
    /// # Returns
    ///
    /// - `Self` - Single-node selection state.
    #[must_use]
    #[inline(always)]
    pub const fn single(node_id: NodeId, anchor_char: usize, focus_char: usize) -> Self {
        Self {
            anchor_node: node_id,
            anchor_char,
            focus_node: node_id,
            focus_char,
        }
    }

    /// Returns the anchor `NodeId` (matching the single selected node when `is_single_node()` holds).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Selection state reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Anchor text node handle.
    #[must_use]
    #[inline(always)]
    pub const fn get_node_id(&self) -> NodeId {
        let Self { anchor_node, .. } = *self;
        anchor_node
    }

    /// Returns `true` when both endpoints of the selection reside on the same `NodeId`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Selection state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `anchor_node == focus_node`.
    #[must_use]
    #[inline(always)]
    pub fn is_single_node(&self) -> bool {
        let Self {
            anchor_node,
            focus_node,
            ..
        } = *self;
        anchor_node == focus_node
    }

    /// Returns the normalized `(start_char, end_char)` range with `start_char <= end_char` for single-node selections.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Selection state reference.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Ordered character index bounds.
    #[must_use]
    #[inline(always)]
    pub const fn ordered_range(&self) -> (usize, usize) {
        let Self {
            anchor_char,
            focus_char,
            ..
        } = *self;
        if anchor_char <= focus_char {
            (anchor_char, focus_char)
        } else {
            (focus_char, anchor_char)
        }
    }

    /// Returns `true` when the selection is collapsed (same node and equal character offset).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Selection state reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `anchor_node == focus_node && anchor_char == focus_char`.
    #[must_use]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        let Self {
            anchor_char,
            focus_char,
            ..
        } = *self;
        self.is_single_node() && anchor_char == focus_char
    }

    /// Extracts the selected UTF-8 slice from `text` for a single-node selection, safely clamping to valid character boundaries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Selection state reference.
    /// - `&'a str` - Source UTF-8 text string of the selected node.
    ///
    /// # Returns
    ///
    /// - `&'a str` - Selected substring slice (empty when collapsed).
    #[must_use]
    pub fn extract_from<'a>(&self, text: &'a str) -> &'a str {
        let (start_char, end_char): (usize, usize) = self.ordered_range();
        extract_char_range(text, start_char, end_char)
    }
}

/// Default project-aligned Neutral Light floating toolbar theme for `TouchSelectionToolbarTheme`.
impl Default for TouchSelectionToolbarTheme {
    /// Builds the neutral light toolbar tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Theme for an uncustomized selection toolbar.
    fn default() -> Self {
        Self {
            background: TOUCH_SELECTION_TOOLBAR_BG,
            foreground: TOUCH_SELECTION_TOOLBAR_TEXT,
            border: TOUCH_SELECTION_TOOLBAR_BORDER,
            divider: TOUCH_SELECTION_TOOLBAR_DIVIDER,
            active_bg: TOUCH_SELECTION_TOOLBAR_ACTIVE_BG,
            active_fg: TOUCH_SELECTION_TOOLBAR_TEXT,
            shadow: Shadow::new(0.0, 4.0, 12.0, -2.0, TOUCH_SELECTION_TOOLBAR_SHADOW_COLOR),
            accent: TOUCH_SELECTION_ACCENT_FALLBACK,
            handle_core: TOUCH_SELECTION_HANDLE_CORE,
            outer_radius: TOUCH_SELECTION_TOOLBAR_RADIUS_DP,
            inner_radius: TOUCH_SELECTION_TOOLBAR_INNER_RADIUS_DP,
            border_width: TOUCH_SELECTION_TOOLBAR_BORDER_WIDTH_DP,
            inset: TOUCH_SELECTION_TOOLBAR_INSET_DP,
            button_height: TOUCH_SELECTION_TOOLBAR_BUTTON_HEIGHT_DP,
            button_padding_x: TOUCH_SELECTION_TOOLBAR_BUTTON_PADDING_X_DP,
            font_size: TOUCH_SELECTION_TOOLBAR_FONT_SIZE_DP,
            gap: TOUCH_SELECTION_TOOLBAR_GAP_DP,
            margin: TOUCH_SELECTION_TOOLBAR_MARGIN_DP,
        }
    }
}

/// Hit-testing helpers for `TouchSelectionOverlayGeometry`.
impl TouchSelectionOverlayGeometry {
    /// Hit-tests `pos` against the visible floating Copy / Select All toolbar buttons.
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical pointer coordinates.
    /// - `f32` - Extra outer hit padding in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Option<TouchSelectionToolbarAction>` - Matched toolbar action when hit and visible.
    #[must_use]
    pub fn hit_test_toolbar(
        &self,
        pos: Point,
        padding: f32,
    ) -> Option<TouchSelectionToolbarAction> {
        if !self.get_toolbar_visible() {
            return None;
        }
        let pad: f32 = padding.max(0.0);
        let tb: Rect = self.get_toolbar_rect();
        if pos.get_x() < tb.get_x() - pad
            || pos.get_x() > tb.right() + pad
            || pos.get_y() < tb.get_y() - pad
            || pos.get_y() > tb.bottom() + pad
        {
            return None;
        }
        if pos.get_x() <= self.get_divider_x() {
            return Some(TouchSelectionToolbarAction::Copy);
        }
        Some(TouchSelectionToolbarAction::SelectAll)
    }

    /// Hit-tests `pos` against the start and end teardrop handles using a generous `>= 36x36px` touch radius.
    ///
    /// # Arguments
    ///
    /// - `Point` - Logical pointer coordinates.
    ///
    /// # Returns
    ///
    /// - `Option<TouchSelectionHandleKind>` - Closest handle within hit radius, if any.
    #[must_use]
    pub fn hit_test_handle(&self, pos: Point) -> Option<TouchSelectionHandleKind> {
        let start_center: Point = self.get_start_handle_center();
        let end_center: Point = self.get_end_handle_center();
        let d_start_bulb: f32 =
            (pos.get_x() - start_center.get_x()).hypot(pos.get_y() - start_center.get_y());
        let d_start_tip: f32 =
            (pos.get_x() - self.get_start_x()).hypot(pos.get_y() - self.get_start_bottom_y());
        let d_start: f32 = d_start_bulb.min(d_start_tip);
        let d_end_bulb: f32 =
            (pos.get_x() - end_center.get_x()).hypot(pos.get_y() - end_center.get_y());
        let d_end_tip: f32 =
            (pos.get_x() - self.get_end_x()).hypot(pos.get_y() - self.get_end_bottom_y());
        let d_end: f32 = d_end_bulb.min(d_end_tip);
        let hit_r: f32 = TOUCH_SELECTION_HANDLE_HIT_RADIUS_DP;
        if d_start <= hit_r && d_end <= hit_r {
            if d_start <= d_end {
                Some(TouchSelectionHandleKind::Start)
            } else {
                Some(TouchSelectionHandleKind::End)
            }
        } else if d_start <= hit_r {
            Some(TouchSelectionHandleKind::Start)
        } else if d_end <= hit_r {
            Some(TouchSelectionHandleKind::End)
        } else {
            None
        }
    }
}
