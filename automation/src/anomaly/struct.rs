use super::*;

/// Internal descriptor for an enclosing bordered rounded parent card during Rule 1 traversal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ParentCardContext {
    /// Arena index of the bordered parent card.
    pub(crate) node_index: u32,
    /// Inner border rectangle (`bounds` inset by `border.width`).
    pub(crate) inner_rect: Rect,
}

/// Internal ancestor clip descriptor for Rule 2 (`Overflow::Hidden` non-`ScrollView`) traversal.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AncestorClipContext {
    /// Arena index of the clipping ancestor.
    pub(crate) node_index: u32,
    /// Effective screen-space clip rectangle.
    pub(crate) clip_rect: Rect,
}

/// Internal enclosing `ScrollView` descriptor for `DualScrollRegion` traversal.
#[derive(Clone, Copy, Data, Debug, New)]
pub(crate) struct AncestorScrollContext {
    /// Arena index of the enclosing `ScrollView`.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Maximum horizontal scroll travel in logical pixels.
    #[get(type(copy))]
    pub(crate) max_scroll_x: f32,
    /// Maximum vertical scroll travel in logical pixels.
    #[get(type(copy))]
    pub(crate) max_scroll_y: f32,
    /// Whether the enclosing `ScrollView` is a bounded widget/card scroller rather than a full-page scroller.
    #[get(type(copy))]
    pub(crate) bounded_widget_scroll: bool,
}

/// Internal per-node recursive traversal state threaded across `UiAnomalyAuditor` tree walks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AuditWalkState {
    /// Accumulated scroll offset from non-top-layer ancestor scroll containers.
    pub(crate) scroll_offset: Point,
    /// Accumulated remaining horizontal scroll capacity across enclosing non-top-layer `ScrollView` ancestors.
    pub(crate) ancestor_max_scroll_x: f32,
    /// Accumulated remaining vertical scroll capacity across enclosing non-top-layer `ScrollView` ancestors.
    pub(crate) ancestor_max_scroll_y: f32,
    /// Whether all ancestors are displayed (`Display != None` and `opacity > 0`).
    pub(crate) ancestor_displayed: bool,
    /// Accumulated ancestor opacity multiplier in `[0.0, 1.0]`.
    pub(crate) ancestor_opacity: f32,
    /// Whether an ancestor is disabled for accessibility contrast exemptions.
    pub(crate) ancestor_disabled: bool,
    /// Whether this subtree lives inside an overlay/portal/fixed/dialog layer.
    pub(crate) in_overlay_layer: bool,
    /// Alpha-composited effective background color inherited from ancestors.
    pub(crate) effective_bg: Color,
    /// Nearest enclosing bordered rounded parent card (reset inside `ScrollView` children and top-layer overlays).
    pub(crate) parent_card: Option<ParentCardContext>,
    /// Effective non-`ScrollView` `Overflow::Hidden` ancestor clip rect for Rule 2.
    pub(crate) non_scroll_clip: Option<AncestorClipContext>,
    /// Effective screen-space clip rect across ALL clipping ancestors (including `ScrollView`) for Rule 3 visible hit bounds.
    pub(crate) visible_clip: Option<Rect>,
    /// Nearest enclosing `ScrollView` context for `DualScrollRegion` checks.
    pub(crate) ancestor_scroll: Option<AncestorScrollContext>,
}

/// Internal sibling geometry record used for Rule 4 overlap and Rule 6 control height parity checks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SiblingAuditEntry {
    /// Arena index of the sibling node.
    pub(crate) node_index: u32,
    /// Screen-space bounds of the sibling node.
    pub(crate) rect: Rect,
}

/// Internal recorded `DrawCommand::TextRun` entry tracked during Rule 9 display-list Z-order analysis.
#[derive(Clone, Debug)]
pub(crate) struct RecordedTextRun {
    /// Command index inside `DisplayList::commands`.
    pub(crate) cmd_index: usize,
    /// Clipped visible text rectangle intersected with the audit `region`.
    pub(crate) visible_rect: Rect,
    /// Truncated UTF-8 text preview for diagnostics.
    pub(crate) text_preview: String,
    /// Prevents duplicate findings when multiple later fills cover the same text run.
    pub(crate) flagged: bool,
}

/// Internal per-line native painted text bounds tracked during `PaintedTextOverlap` analysis.
#[derive(Clone, Debug)]
pub(crate) struct PaintedTextLineRecord {
    /// Display-list layer identifier (`0` base layer, `1` portal overlay layer).
    pub(crate) layer: usize,
    /// Display-list command index of the originating `DrawCommand::TextRun`.
    pub(crate) cmd_index: usize,
    /// Clipped visible painted ink rectangle of this single wrapped text line.
    pub(crate) visible_rect: Rect,
    /// Truncated UTF-8 line preview for diagnostics.
    pub(crate) text_preview: String,
    /// Native OS-measured painted line width in logical pixels.
    pub(crate) native_width: f32,
    /// Declared layout box width of the `TextRun` in logical pixels.
    pub(crate) box_width: f32,
    /// Prevents duplicate error floods for the same colliding painted line.
    pub(crate) flagged: bool,
}

/// Internal display-list scrollbar thumb candidate tracked during `ScrollbarAlignmentDrift` auditing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RenderedScrollbarThumb {
    /// True when the thumb was emitted in the top-layer portal slice (`cmd_index >= portal_split_index`).
    pub(crate) in_portal_layer: bool,
    /// Unclipped logical draw rectangle emitted for the scrollbar thumb.
    pub(crate) raw_rect: Rect,
    /// Visible logical rectangle after intersecting with active `PushClip` stack and viewport, or `None` if clipped away.
    pub(crate) clipped_rect: Option<Rect>,
    /// True when geometry matches a vertical scrollbar thumb (`width <= 6.0 && height > width`).
    pub(crate) is_vertical: bool,
    /// True when geometry matches a horizontal scrollbar thumb (`height <= 8.0 && width > height`).
    pub(crate) is_horizontal: bool,
}

/// Internal scroll container target descriptor gathered for `audit_scrollbar_scroll_invariance`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScrollInvarianceTarget {
    /// Target scrollable scene node handle.
    pub(crate) node_id: NodeId,
    /// Original scroll offset restored after probing.
    pub(crate) orig_offset: Point,
    /// Maximum horizontal scroll travel in logical pixels.
    pub(crate) max_scroll_x: f32,
    /// Maximum vertical scroll travel in logical pixels.
    pub(crate) max_scroll_y: f32,
    /// Enclosing same-layer vertical scroll driver `(node_id, orig_offset, max_scroll_y)` when `node_id` fills its height.
    pub(crate) enclosing_v: Option<(NodeId, Point, f32)>,
    /// Enclosing same-layer horizontal scroll driver `(node_id, orig_offset, max_scroll_x)` when `node_id` fills its width.
    pub(crate) enclosing_h: Option<(NodeId, Point, f32)>,
}

/// Single UI logic or visual anomaly finding emitted by `UiAnomalyAuditor`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct UiAnomalyFinding {
    /// Rule that detected this anomaly.
    #[get(type(copy))]
    pub(crate) rule: UiAnomalyRule,
    /// Severity level (`Warning` or `Error`).
    #[get(type(copy))]
    pub(crate) severity: UiAnomalySeverity,
    /// Optional primary offending scene node index (or display-list command index for `DisplayListZOrder`).
    #[get(skip)]
    pub(crate) node_index: Option<u32>,
    /// Optional related ancestor, sibling, or occluding command index.
    #[get(skip)]
    pub(crate) related_node_index: Option<u32>,
    /// Screen-space bounds of the offending node or draw command.
    #[get(type(copy))]
    pub(crate) bounds: AiRect,
    /// Human- and AI-readable diagnostic summary explaining the violation.
    pub(crate) message: String,
}

/// Tunable rule thresholds and toggles controlling `UiAnomalyAuditor`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct UiAnomalyAuditConfig {
    /// Minimum inset in logical pixels between a bordered rounded parent card and a nested bordered child panel/table.
    #[get(type(copy))]
    pub(crate) min_nested_inset: f32,
    /// Tolerance in logical pixels before a nested bordered child extending past parent inner bounds is flagged.
    #[get(type(copy))]
    pub(crate) edge_protrusion_tolerance: f32,
    /// Tolerance in logical pixels before visible content extending past an `Overflow::Hidden` non-`ScrollView` clip is flagged.
    #[get(type(copy))]
    pub(crate) clip_overflow_tolerance: f32,
    /// Tolerance in logical pixels for top/bottom safe-area collision checks.
    #[get(type(copy))]
    pub(crate) safe_area_tolerance: f32,
    /// Intersection width and height threshold in logical pixels beyond which in-flow siblings are flagged as overlapping.
    #[get(type(copy))]
    pub(crate) sibling_overlap_tolerance: f32,
    /// Intersection width and height threshold in logical pixels beyond which painted display-list text lines are flagged as overlapping.
    #[get(type(copy))]
    pub(crate) painted_text_overlap_tolerance: f32,
    /// Minimum WCAG 2.1 contrast ratio below which `ContrastFloor` emits `UiAnomalySeverity::Error`.
    #[get(type(copy))]
    pub(crate) min_contrast_error: f32,
    /// Normal body text WCAG 2.1 AA contrast threshold below which `ContrastFloor` emits `UiAnomalySeverity::Warning`.
    #[get(type(copy))]
    pub(crate) min_contrast_normal_text: f32,
    /// Maximum allowed height divergence in logical pixels between sibling controls in a horizontal `FlexDirection::Row` bar.
    #[get(type(copy))]
    pub(crate) max_control_height_delta: f32,
    /// Maximum allowed vertical center drift in logical pixels between sibling controls in a single-line horizontal row.
    #[get(type(copy))]
    pub(crate) max_row_alignment_drift: f32,
    /// Maximum allowed top blank void in logical pixels before visible body content begins.
    #[get(type(copy))]
    pub(crate) max_top_blank_void: f32,
    /// Maximum allowed vertical interior blank void in logical pixels inside a styled card.
    #[get(type(copy))]
    pub(crate) max_interior_blank_void: f32,
    /// Minimum fraction of card inner height a blank vertical gap must cover before flagging `InteriorBlankVoid`.
    #[get(type(copy))]
    pub(crate) min_interior_void_ratio: f32,
    /// Maximum vertical gap in logical pixels between a single-line input and a stacked orphan action button below it.
    #[get(type(copy))]
    pub(crate) max_orphan_input_button_gap: f32,
    /// Per-channel RGBA8 tolerance when comparing live and fresh-reference framebuffers for `StaleGhostPixels`.
    #[get(type(copy))]
    pub(crate) ghost_channel_tolerance: u8,
    /// Maximum fraction (`0.0..=1.0`) of viewport area a portal/overlay `DrawCommand::BackdropBlur` may cover before flagging `ExcessiveBackdropBlur`.
    #[get(type(copy))]
    pub(crate) max_portal_blur_area_ratio: f32,
    /// Enables Rule 1 (`EdgeFlushInset`).
    #[get(type(copy))]
    pub(crate) check_edge_flush_inset: bool,
    /// Enables Rule 2 (`ClippedOrOverflowingContent`).
    #[get(type(copy))]
    pub(crate) check_clipped_overflow: bool,
    /// Enables Rule 3 (`SafeAreaCollision`).
    #[get(type(copy))]
    pub(crate) check_safe_area_collision: bool,
    /// Enables Rule 4 (`SiblingOverlap`).
    #[get(type(copy))]
    pub(crate) check_sibling_overlap: bool,
    /// Enables Rule 5 (`ContrastFloor`).
    #[get(type(copy))]
    pub(crate) check_contrast_floor: bool,
    /// Enables Rule 6 (`SiblingControlHeightParity`).
    #[get(type(copy))]
    pub(crate) check_sibling_control_height_parity: bool,
    /// Enables Rule 7 static tree audit (`ScrollTrapWithoutChaining`).
    #[get(type(copy))]
    pub(crate) check_scroll_trap_without_chaining: bool,
    /// Enables Rule 9 (`DisplayListZOrder`) when auditing a live `App`.
    #[get(type(copy))]
    pub(crate) check_display_list_z_order: bool,
    /// Enables `DualScrollRegion` checks preventing nested same-axis or competing widget scrollbars.
    #[get(type(copy))]
    pub(crate) check_dual_scroll_region: bool,
    /// Enables `PaintedTextOverlap` display-list checks verifying native-painted text runs never collide visually.
    #[get(type(copy))]
    pub(crate) check_painted_text_overlap: bool,
    /// Enables `ViewportHorizontalOverflow` checks catching unscrollable horizontal viewport protrusion.
    #[get(type(copy))]
    pub(crate) check_viewport_horizontal_overflow: bool,
    /// Enables `RowControlAlignmentDrift` checks catching vertically unaligned sibling row controls.
    #[get(type(copy))]
    pub(crate) check_row_control_alignment_drift: bool,
    /// Enables `TextNativeBoxOverflow` display-list checks verifying native text runs fit inside their layout boxes.
    #[get(type(copy))]
    pub(crate) check_text_native_box_overflow: bool,
    /// Enables `ExcessiveBlankVoid` top-gap auditing during scene tree traversal.
    #[get(type(copy))]
    pub(crate) check_excessive_blank_void: bool,
    /// Enables `StaleGhostPixels` live-vs-fresh software framebuffer diffing during `audit_app`.
    #[get(type(copy))]
    pub(crate) check_stale_ghost_pixels: bool,
    /// Enables `OrphanInputActionButton` checks enforcing inline trailing input action buttons.
    #[get(type(copy))]
    pub(crate) check_orphan_input_action_button: bool,
    /// Enables `InteriorBlankVoid` checks detecting oversized empty voids inside styled cards.
    #[get(type(copy))]
    pub(crate) check_interior_blank_void: bool,
    /// Enables `FullscreenStateParity` checks enforcing 1:1 agreement between OS/Context fullscreen state and visible active fullscreen portals.
    #[get(type(copy))]
    pub(crate) check_fullscreen_state_parity: bool,
    /// Enables `ExcessiveBackdropBlur` checks flagging oversized (`>= 25%` viewport) backdrop blurs in portal/overlay display-list slices.
    #[get(type(copy))]
    pub(crate) check_excessive_backdrop_blur: bool,
    /// Enables `OccludedInteractiveControl` checks verifying visible buttons inside active portals pass center hit-test actionability.
    #[get(type(copy))]
    pub(crate) check_occluded_interactive_control: bool,
    /// Enables `ContinuousDirtyFrames` checks for static surface idle-settle auditing.
    #[get(type(copy))]
    pub(crate) check_continuous_dirty_frames: bool,
    /// Enables `ScrollbarAlignmentDrift` checks verifying horizontal and vertical scrollbar pinning, clip survival, and corner non-overlap.
    #[get(type(copy))]
    pub(crate) check_scrollbar_alignment_drift: bool,
    /// When `true`, `UiAnomalyReport::assert_clean_for` treats warnings as failures as well.
    #[get(type(copy))]
    pub(crate) fail_on_warnings: bool,
}

/// Structured audit report returned by `UiAnomalyAuditor` and `UiAutomator::audit_ui_anomalies`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct UiAnomalyReport {
    /// Active rendered frame index at audit time (`0` for standalone `SceneTree` audits).
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Retained scene tree mutation revision at audit time.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Logical viewport width in pixels.
    #[get(type(copy))]
    pub(crate) viewport_width: f32,
    /// Logical viewport height in pixels.
    #[get(type(copy))]
    pub(crate) viewport_height: f32,
    /// Number of live scene nodes traversed during the audit.
    #[get(type(copy))]
    pub(crate) nodes_scanned: usize,
    /// Number of `UiAnomalySeverity::Error` findings.
    #[get(type(copy))]
    pub(crate) error_count: usize,
    /// Number of `UiAnomalySeverity::Warning` findings.
    #[get(type(copy))]
    pub(crate) warning_count: usize,
    /// All detected anomaly findings in deterministic traversal order.
    pub(crate) findings: Vec<UiAnomalyFinding>,
}

/// Stateless unified UI logic anomaly detection engine operating across `App`, `SceneTree`, `DisplayList`, and `Framebuffer`.
#[derive(Clone, Copy, Debug, Default)]
pub struct UiAnomalyAuditor;

/// Single inspected text or viewport region summarized inside `GhostPixelDiffReport`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct GhostDiffRegion {
    /// Optional originating scene node index when the region maps to a specific node.
    #[get(skip)]
    pub(crate) node_index: Option<u32>,
    /// Short human- and AI-readable label or text preview for the inspected region.
    pub(crate) label: String,
    /// Logical screen-space bounding rectangle inspected against the fresh reference framebuffer.
    #[get(type(copy))]
    pub(crate) bounds: AiRect,
    /// Number of physical pixels whose RGBA8 delta exceeded `channel_tolerance`.
    #[get(type(copy))]
    pub(crate) mismatched_pixels: usize,
    /// Subset of `mismatched_pixels` that stayed closer to the pre-update framebuffer than to the fresh reference.
    #[get(type(copy))]
    pub(crate) stale_from_before_pixels: usize,
    /// Largest single-channel absolute RGBA8 difference observed inside `bounds`.
    #[get(type(copy))]
    pub(crate) max_channel_delta: u8,
}

/// Structured result of comparing a live framebuffer against a fresh full-redraw software reference for stale ghost pixels.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct GhostPixelDiffReport {
    /// Active rendered frame index at inspection time.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Physical framebuffer width in pixels.
    #[get(type(copy))]
    pub(crate) physical_width: u32,
    /// Physical framebuffer height in pixels.
    #[get(type(copy))]
    pub(crate) physical_height: u32,
    /// Logical-to-physical display scale factor applied to inspected rects.
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Number of watched logical regions compared against the fresh reference.
    #[get(type(copy))]
    pub(crate) inspected_rects: usize,
    /// Total distinct physical pixels mismatched across inspected regions and the full framebuffer.
    #[get(type(copy))]
    pub(crate) total_mismatched_pixels: usize,
    /// Total distinct physical pixels matching or closer to the pre-update framebuffer than the fresh reference.
    #[get(type(copy))]
    pub(crate) total_stale_pixels: usize,
    /// Maximum single-channel RGBA8 delta across the entire frame comparison.
    #[get(type(copy))]
    pub(crate) max_channel_delta: u8,
    /// Per-region breakdown for every inspected region with mismatches or watched text changes.
    pub(crate) regions: Vec<GhostDiffRegion>,
    /// Emitted `UiAnomalyFinding` entries (`UiAnomalyRule::StaleGhostPixels`) whenever mismatches occurred.
    pub(crate) findings: Vec<UiAnomalyFinding>,
}

/// Scoped canvas vector primitive tracked during graphic-over-text overlap auditing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CanvasShapeRecord {
    /// Active clip-scope identifier owning this shape.
    pub(crate) scope_id: usize,
    /// Display-list command index of the shape.
    pub(crate) cmd_index: usize,
    /// Clipped logical bounding rectangle of the shape.
    pub(crate) bounds: Rect,
    /// Human-readable command label for diagnostic reports.
    pub(crate) label: &'static str,
    /// Optional exact stroked line geometry `(from, to, half_width)` for segment clipping.
    pub(crate) line_segment: Option<(Point, Point, f32)>,
}
