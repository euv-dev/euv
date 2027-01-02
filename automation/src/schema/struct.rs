use super::*;

/// Internal hit-test traversal snapshot used to rank and explain candidate nodes front-to-back.
#[derive(Clone, Debug)]
pub(crate) struct HitTestNodeRecord {
    /// Retained scene node arena index.
    pub(crate) node_index: u32,
    /// Retained scene node generation.
    pub(crate) generation: u32,
    /// Retained node kind label.
    pub(crate) kind: &'static str,
    /// Semantic role label.
    pub(crate) role: &'static str,
    /// Optional test identifier.
    pub(crate) test_id: Option<String>,
    /// Optional redacted display label preview.
    pub(crate) label: Option<String>,
    /// Stacking z-index.
    pub(crate) z_index: i32,
    /// Whether this node was evaluated in the top-layer portal or fixed pass.
    pub(crate) is_top_layer: bool,
    /// Pre-order traversal rank.
    pub(crate) preorder_rank: usize,
    /// Front-to-back evaluation rank matching `LayoutEngine::hit_test_tree`.
    pub(crate) eval_rank: usize,
    /// Transformed and scroll-shifted logical screen-space bounds.
    pub(crate) screen_bounds: Rect,
    /// Effective ancestor clip rectangle if clipped.
    pub(crate) clip_bounds: Option<Rect>,
    /// Whether an ancestor was hidden with `Display::None`.
    pub(crate) ancestor_hidden: bool,
    /// Whether this node itself has `Display::None`.
    pub(crate) self_display_none: bool,
    /// Whether this node or an ancestor has `PointerEvents::None`.
    pub(crate) pointer_events_none: bool,
    /// Whether this node itself has `PointerEvents::None`.
    pub(crate) self_pointer_events_none: bool,
    /// Whether this node or an ancestor has opacity at or below `0.001`.
    pub(crate) zero_opacity: bool,
    /// Node opacity value.
    pub(crate) opacity: f32,
    /// Whether an unmeasured hint or unlaid-out zero bounds apply.
    pub(crate) unmeasured: bool,
    /// Whether the queried point was clipped away by an ancestor clip rectangle.
    pub(crate) clipped_out: bool,
    /// Whether the queried point falls inside `screen_bounds`.
    pub(crate) contains_point: bool,
}

/// Scratch accumulator holding rebuilt short-reference maps and compact entries during tree flattening.
#[derive(Default)]
pub(crate) struct AiCompactBuildBuf {
    /// Active `(node_index, generation)` to short-reference lookup map for the current snapshot.
    pub(crate) key_to_ref: HashMap<u64, String>,
    /// Active short-reference to `(node_index, generation)` reverse lookup map.
    pub(crate) ref_to_key: HashMap<String, (u32, u32)>,
    /// Pre-order list of flattened compact node entries.
    pub(crate) entries: Vec<AiCompactNode>,
}

/// Serializable rectangle geometry `(x, y, width, height)` in logical or physical pixels.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiRect {
    /// Left coordinate.
    #[get(type(copy))]
    pub(crate) x: f32,
    /// Top coordinate.
    #[get(type(copy))]
    pub(crate) y: f32,
    /// Width.
    #[get(type(copy))]
    pub(crate) width: f32,
    /// Height.
    #[get(type(copy))]
    pub(crate) height: f32,
}

/// Serializable four-sided inset values `(top, right, bottom, left)` for margin and padding diagnostics.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiEdgesSummary {
    /// Top inset in logical pixels.
    #[get(type(copy))]
    pub(crate) top: f32,
    /// Right inset in logical pixels.
    #[get(type(copy))]
    pub(crate) right: f32,
    /// Bottom inset in logical pixels.
    #[get(type(copy))]
    pub(crate) bottom: f32,
    /// Left inset in logical pixels.
    #[get(type(copy))]
    pub(crate) left: f32,
}

/// Serializable 2D paint transform summary exported per `AiLayoutNode`.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiTransformSummary {
    /// Horizontal translation in logical pixels.
    #[get(type(copy))]
    pub(crate) translate_x: f32,
    /// Vertical translation in logical pixels.
    #[get(type(copy))]
    pub(crate) translate_y: f32,
    /// Horizontal scale factor (`1.0` = identity).
    #[get(type(copy))]
    pub(crate) scale_x: f32,
    /// Vertical scale factor (`1.0` = identity).
    #[get(type(copy))]
    pub(crate) scale_y: f32,
    /// Clockwise rotation in radians.
    #[get(type(copy))]
    pub(crate) rotation_rad: f32,
}

/// Serializable typography and text wrapping metadata exported per `AiLayoutNode`.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiFontSummary {
    /// Semantic font family label (`"Sans"`, `"Monospace"`, `"Serif"`).
    pub(crate) family: String,
    /// Font size in logical pixels.
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Font weight label (`"Light"`, `"Normal"`, `"Medium"`, `"SemiBold"`, `"Bold"`).
    pub(crate) font_weight: String,
    /// Line height multiplier.
    #[get(type(copy))]
    pub(crate) line_height: f32,
    /// Extra character tracking in logical pixels.
    #[get(type(copy))]
    pub(crate) letter_spacing: f32,
    /// Horizontal text alignment (`"Left"`, `"Center"`, `"Right"`).
    pub(crate) align: String,
    /// Text wrapping or truncation mode (`"Wrap"`, `"Clip"`, `"Ellipsis"`).
    pub(crate) overflow: String,
    /// Whether italic style is enabled.
    #[get(type(copy))]
    pub(crate) italic: bool,
}

/// Serializable layout constraints, flex/grid track config, spacing, and DPR-scaled physical bounds.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiLayoutConstraints {
    /// Authored width specification (`"Auto"`, `"120px"`, `"100%"`, etc.).
    pub(crate) width: String,
    /// Authored height specification.
    pub(crate) height: String,
    /// Minimum width constraint.
    pub(crate) min_width: String,
    /// Minimum height constraint.
    pub(crate) min_height: String,
    /// Maximum width constraint.
    pub(crate) max_width: String,
    /// Maximum height constraint.
    pub(crate) max_height: String,
    /// Outer margin insets.
    #[get(type(copy))]
    pub(crate) margin: AiEdgesSummary,
    /// Inner padding insets.
    #[get(type(copy))]
    pub(crate) padding: AiEdgesSummary,
    /// Vertical gap between flex/grid rows.
    #[get(type(copy))]
    pub(crate) row_gap: f32,
    /// Horizontal gap between flex/grid columns.
    #[get(type(copy))]
    pub(crate) column_gap: f32,
    /// Flex main-axis direction.
    pub(crate) flex_direction: String,
    /// Flex line wrapping mode.
    pub(crate) flex_wrap: String,
    /// Main-axis justification.
    pub(crate) justify_content: String,
    /// Cross-axis alignment for children.
    pub(crate) align_items: String,
    /// Per-item cross-axis alignment override.
    pub(crate) align_self: String,
    /// Flex grow weight.
    #[get(type(copy))]
    pub(crate) flex_grow: f32,
    /// Flex shrink weight.
    #[get(type(copy))]
    pub(crate) flex_shrink: f32,
    /// Explicit grid column track count.
    #[get(type(copy))]
    pub(crate) grid_columns: u16,
    /// Physical framebuffer pixel bounds (`screen_bounds * scale_factor`).
    #[get(type(copy))]
    pub(crate) physical_bounds: AiRect,
}

/// Virtualized scroll container metadata exposing logical scroll height and mounted child count.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiVirtualListMeta {
    /// Virtual scroll offset Y in logical pixels.
    #[get(type(copy))]
    pub(crate) virtual_scroll_y: f32,
    /// Full logical content height across mounted and unmounted virtual rows.
    #[get(type(copy))]
    pub(crate) total_content_height: f32,
    /// Number of currently mounted child row nodes.
    #[get(type(copy))]
    pub(crate) rendered_children: usize,
}

/// Auditable record of a sensitive region masked out of both snapshot text and screenshot pixels.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiRedactedRegion {
    /// Arena index of the redacted node.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Stable semantic key if present.
    #[get(skip)]
    pub(crate) stable_key: Option<String>,
    /// Author `test_id` if present.
    #[get(skip)]
    pub(crate) test_id: Option<String>,
    /// Logical screen-space bounding rectangle masked out.
    #[get(type(copy))]
    pub(crate) logical_bounds: AiRect,
    /// Physical pixel bounding rectangle masked out in the captured framebuffer.
    #[get(type(copy))]
    pub(crate) physical_bounds: AiRect,
    /// Auditable redaction classification reason (`"password_input"` or `"sensitive_identifier"`).
    pub(crate) reason: String,
}

/// Lightweight logical/semantic tree entry separated from computed layout and paint layers.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiLogicalNode {
    /// Retained scene node arena index.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Retained scene node generation.
    #[get(type(copy))]
    pub(crate) generation: u32,
    /// Parent arena index (`None` for root).
    #[get(skip)]
    pub(crate) parent_index: Option<u32>,
    /// Stable semantic key independent of arena index.
    #[get(skip)]
    pub(crate) stable_key: Option<String>,
    /// Author-declared test identifier.
    #[get(skip)]
    pub(crate) test_id: Option<String>,
    /// Author or framework component identifier.
    #[get(skip)]
    pub(crate) component_key: Option<String>,
    /// Business row key for virtualized/keyed list rows.
    #[get(skip)]
    pub(crate) row_key: Option<String>,
    /// Semantic role label.
    pub(crate) role: String,
    /// Optional dev-only `file:line` component source location.
    #[get(skip)]
    pub(crate) source_location: Option<String>,
    /// Layout measurement status (`Measured` vs `Unmeasured`).
    #[get(type(copy))]
    pub(crate) layout_state: AiLayoutState,
    /// Ordered child arena indices.
    pub(crate) children_indices: Vec<u32>,
}

/// Lightweight paint-layer entry recording stacking order, clip chain, visibility, and redaction.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiPaintNode {
    /// Retained scene node arena index.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Pre-order paint sequence number within the captured frame.
    #[get(type(copy))]
    pub(crate) paint_order: u32,
    /// Stacking z-index.
    #[get(type(copy))]
    pub(crate) z_index: i32,
    /// Whether this node renders in the top-layer portal/fixed pass.
    #[get(type(copy))]
    pub(crate) is_top_layer: bool,
    /// Logical screen-space bounds.
    #[get(type(copy))]
    pub(crate) screen_bounds: AiRect,
    /// Effective ancestor clip rectangle if clipped by `Overflow::Hidden`/`Scroll`.
    #[get(skip)]
    pub(crate) clip_bounds: Option<AiRect>,
    /// Whether the node remains visible after ancestor clipping.
    #[get(type(copy))]
    pub(crate) visible_after_clip: bool,
    /// Opacity in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) opacity: f32,
    /// Pointer events policy (`"Auto"` or `"None"`).
    pub(crate) pointer_events: String,
    /// Whether this node's content/pixels were redacted.
    #[get(type(copy))]
    pub(crate) redacted: bool,
}

/// Result returned by partial subtree queries (`AiSchemaRequest::QuerySubtree`).
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiSubtreeResult {
    /// Captured frame identifier.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Captured scene revision.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Total nodes emitted inside `root`.
    #[get(type(copy))]
    pub(crate) node_count: usize,
    /// Whether traversal stopped early due to `max_depth`.
    #[get(type(copy))]
    pub(crate) truncated: bool,
    /// Optional projected JSON representation of the matched subtree root.
    #[get(skip)]
    pub(crate) root: Option<Value>,
}

/// Compact per-node change digest retained by `AiDeltaTracker` for incremental revision diffs.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiNodeDigest {
    /// Arena index of the node.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Arena generation of the node.
    #[get(type(copy))]
    pub(crate) generation: u32,
    /// Logical screen bounds fingerprint.
    #[get(type(copy))]
    pub(crate) screen_bounds: AiRect,
    /// Visibility flag.
    #[get(type(copy))]
    pub(crate) visible: bool,
    /// Measurement status.
    #[get(type(copy))]
    pub(crate) layout_state: AiLayoutState,
    /// Deterministic FNV-1a digest of redacted text/value/identity/style summary.
    #[get(type(copy))]
    pub(crate) content_hash: u64,
}

/// Incremental scene delta computed between `from_revision` and `to_revision`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiRevisionDelta {
    /// Caller's baseline scene revision.
    #[get(type(copy))]
    pub(crate) from_revision: u64,
    /// Current scene revision.
    #[get(type(copy))]
    pub(crate) to_revision: u64,
    /// Current frame identifier.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// True when the baseline revision was absent or stale so the caller must request a full snapshot.
    #[get(type(copy))]
    pub(crate) requires_full_snapshot: bool,
    /// Projected JSON objects for newly added nodes.
    pub(crate) added: Vec<Value>,
    /// Projected JSON objects for modified nodes.
    pub(crate) updated: Vec<Value>,
    /// Arena indices of removed nodes.
    pub(crate) removed: Vec<u32>,
}

/// Single compact node summary binding a stable short reference (`e1..`) to its scene node and single-line text.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiCompactNode {
    /// Stable short reference identifier (`e1`, `e2`, ...).
    pub(crate) ref_id: String,
    /// Retained scene node arena index.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Retained scene node generation.
    #[get(type(copy))]
    pub(crate) generation: u32,
    /// Logical indentation depth after collapsing transparent layout wrappers.
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Single-line redacted semantic summary for this node without leading indentation.
    pub(crate) line: String,
}

/// Compact single-line snapshot or incremental `~/+/-` semantic diff returned for low-token automation polling.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiCompactSnapshot {
    /// Monotonic observation sequence or scene revision identifying this capture.
    #[get(type(copy))]
    pub(crate) seq: u64,
    /// Requested baseline sequence (`0` for an unconditional full compact snapshot).
    #[get(type(copy))]
    pub(crate) base_seq: u64,
    /// Captured frame identifier.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Captured scene revision.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// True when `text` contains incremental `~/+/-` diff lines rather than a full compact tree.
    #[get(type(copy))]
    pub(crate) is_diff: bool,
    /// True when `diff_since_seq` was absent or evicted so `text` contains a full compact snapshot fallback.
    #[get(type(copy))]
    pub(crate) requires_full_snapshot: bool,
    /// Total significant visible nodes before `max_nodes` truncation.
    #[get(type(copy))]
    pub(crate) total_nodes: usize,
    /// True when `max_nodes` capped the emitted lines.
    #[get(type(copy))]
    pub(crate) truncated: bool,
    /// Number of omitted lines when `truncated` is `true`.
    #[get(type(copy))]
    pub(crate) remaining_count: usize,
    /// Number of added (`+`) nodes in diff mode.
    #[get(type(copy))]
    pub(crate) added_count: usize,
    /// Number of modified (`~`) nodes in diff mode.
    #[get(type(copy))]
    pub(crate) changed_count: usize,
    /// Number of removed (`-`) nodes in diff mode.
    #[get(type(copy))]
    pub(crate) removed_count: usize,
    /// Intermediate published observation frames dropped since the previous read (`0` for direct snapshot queries).
    #[get(type(copy))]
    pub(crate) dropped_since_last_read: u64,
    /// True when one or more intermediate published observation frames were coalesced before this read.
    #[get(type(copy))]
    pub(crate) gap_detected: bool,
    /// Auditable count of sensitive fields redacted in the underlying snapshot.
    #[get(type(copy))]
    pub(crate) redacted_field_count: usize,
    /// Compact single-line tree or newline-separated `~/+/-` semantic diff payload.
    pub(crate) text: String,
    /// Optional structured ref-to-node entries populated only when `include_refs` is `true`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) nodes: Vec<AiCompactNode>,
}

/// Bounded stateful tracker maintaining stable `e1..` short references and recent compact snapshots for `~/+/-` diffs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AiCompactTracker {
    /// Monotonic counter used to mint fresh short reference identifiers.
    pub(crate) next_ref: u64,
    /// Mapping from packed `(node_index, generation)` key to its active short reference.
    pub(crate) key_to_ref: HashMap<u64, String>,
    /// Reverse mapping from active short reference back to `(node_index, generation)`.
    pub(crate) ref_to_key: HashMap<String, (u32, u32)>,
    /// Bounded FIFO history of `(seq, entries)` used as semantic-diff baselines.
    pub(crate) history: VecDeque<(u64, Vec<AiCompactNode>)>,
}

/// Stateful per-session delta tracker computing added/updated/removed node diffs without resending full trees.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct AiDeltaTracker {
    /// Scene revision of the cached baseline digest map (`0` when uninitialized).
    #[get(type(copy))]
    pub(crate) last_revision: u64,
    /// Per-node compact digests captured at `last_revision`.
    pub(crate) digests: HashMap<u32, AiNodeDigest>,
    /// Per-session compact ref and semantic-diff tracker for `AiSchemaRequest::CompactSnapshot`.
    pub(crate) compact_tracker: AiCompactTracker,
}

/// Strict pre-action actionability verification report including real hit-test occlusion diagnostics.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiActionabilityReport {
    /// True when exactly one visible node matched the selector.
    #[get(type(copy))]
    pub(crate) unique: bool,
    /// True when the matched node is measured and visible with positive bounds.
    #[get(type(copy))]
    pub(crate) visible: bool,
    /// True when the matched node is not disabled.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// True when live `hit_test` at `(center_x, center_y)` hits the target node or its descendant.
    #[get(type(copy))]
    pub(crate) hit_test_passed: bool,
    /// True when another unrelated node or top-layer overlay intercepts clicks at `(center_x, center_y)`.
    #[get(type(copy))]
    pub(crate) occluded: bool,
    /// Target node arena index when uniquely resolved.
    #[get(skip)]
    pub(crate) target_node_index: Option<u32>,
    /// Actual topmost node hit at `(center_x, center_y)`.
    #[get(skip)]
    pub(crate) hit_node_index: Option<u32>,
    /// Resolved `test_id` of the occluding/hit node when available.
    #[get(skip)]
    pub(crate) hit_test_id: Option<String>,
    /// Evaluated logical hit-test X coordinate.
    #[get(type(copy))]
    pub(crate) center_x: f32,
    /// Evaluated logical hit-test Y coordinate.
    #[get(type(copy))]
    pub(crate) center_y: f32,
    /// Stable actionability code (`"OK"`, `"LOCATOR_NOT_FOUND"`, `"AMBIGUOUS_LOCATOR"`, `"DISABLED"`, `"OCCLUDED"`, `"UNMEASURED"`).
    pub(crate) code: String,
    /// Human- and AI-readable diagnostic detail.
    pub(crate) detail: String,
}

/// Serializable window and viewport state exported to AI agents.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiWindowInfo {
    /// Window identifier.
    #[get(type(copy))]
    pub(crate) window_id: u64,
    /// Window title.
    pub(crate) title: String,
    /// Logical viewport width in points/CSS pixels.
    #[get(type(copy))]
    pub(crate) logical_width: f32,
    /// Logical viewport height in points/CSS pixels.
    #[get(type(copy))]
    pub(crate) logical_height: f32,
    /// Physical framebuffer width in pixels.
    #[get(type(copy))]
    pub(crate) physical_width: u32,
    /// Physical framebuffer height in pixels.
    #[get(type(copy))]
    pub(crate) physical_height: u32,
    /// Active DPI display scale factor.
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// Active responsive breakpoint label (`"Compact"`, `"Medium"`, `"Expanded"`).
    pub(crate) breakpoint: String,
    /// Active OS/app theme mode label (`"Light"`, `"Dark"`).
    pub(crate) theme_mode: String,
    /// Optional active application route reported via `AiAppHooks`.
    #[get(skip)]
    pub(crate) active_route: Option<String>,
    /// Optional active design scheme reported via `AiAppHooks`.
    #[get(skip)]
    pub(crate) active_scheme: Option<String>,
    /// Window focus state.
    #[get(type(copy))]
    pub(crate) focused: bool,
    /// Whether immersive fullscreen mode is currently active in `Context`.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) immersive_fullscreen: bool,
    /// Active OS window fullscreen mode label (`"Windowed"`, `"Borderless"`, or `"Exclusive"`).
    #[serde(default)]
    pub(crate) window_fullscreen_mode: String,
    /// Count of currently visible active `Z_INDEX_FULLSCREEN` portal layers in `SceneTree`.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) visible_fullscreen_portals: usize,
}

/// Serializable rendering and scene performance metrics exported to AI agents.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiPerfInfo {
    /// Monotonic frame counter.
    #[get(type(copy))]
    pub(crate) frame_index: u64,
    /// Active resolved render mode.
    pub(crate) active_mode: String,
    /// Active resolved graphics backend.
    pub(crate) active_backend: String,
    /// Live measured frames-per-second telemetry.
    #[get(type(copy))]
    pub(crate) measured_fps: f32,
    /// Most recent frame delta duration in milliseconds.
    #[get(type(copy))]
    pub(crate) frame_time_ms: f32,
    /// Active optional runtime FPS limiter (`None` = unlimited).
    #[get(skip)]
    pub(crate) fps_limit: Option<u32>,
    /// Whether animations, inertial scrolling, or blinking carets are currently active.
    #[get(type(copy))]
    pub(crate) has_active_animations: bool,
    /// Scene nodes laid out in the previous frame.
    #[get(type(copy))]
    pub(crate) layout_nodes: usize,
    /// Clean layout subtrees skipped via cache.
    #[get(type(copy))]
    pub(crate) layout_skipped: usize,
    /// Display list draw command count.
    #[get(type(copy))]
    pub(crate) draw_commands: usize,
    /// GPU batches or dirty software tiles updated.
    #[get(type(copy))]
    pub(crate) draw_batches: usize,
    /// Framebuffer pixels shaded in the previous frame.
    #[get(type(copy))]
    pub(crate) pixels_shaded: usize,
    /// Deterministic frame digest.
    #[get(type(copy))]
    pub(crate) frame_hash: u64,
    /// Total live retained scene nodes.
    #[get(type(copy))]
    pub(crate) live_node_count: usize,
    /// Current retained scene mutation revision.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
}

/// Serializable reactive graph telemetry exported from `euv::ReactiveRuntime::global_stats()`.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiReactiveInfo {
    /// Active signal count in the current thread runtime.
    #[get(type(copy))]
    pub(crate) live_signals: usize,
    /// Active memo count in the current thread runtime.
    #[get(type(copy))]
    pub(crate) live_memos: usize,
    /// Active effect count in the current thread runtime.
    #[get(type(copy))]
    pub(crate) live_effects: usize,
    /// Active reactive ownership scope count.
    #[get(type(copy))]
    pub(crate) live_scopes: usize,
    /// Monotonic global reactive write clock.
    #[get(type(copy))]
    pub(crate) clock: u64,
}

/// Serializable semantic accessibility node exported from `App::a11y_tree()`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiA11yNode {
    /// Corresponding scene node arena index.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Semantic assistive role name (e.g. `"Button"`, `"Switch"`, `"TextInput"`).
    pub(crate) role: String,
    /// Primary accessible label spoken by screen readers.
    pub(crate) label: String,
    /// Supplemental assistive hint string.
    pub(crate) hint: String,
    /// Current human-readable control value (redacted for sensitive inputs).
    pub(crate) value: String,
    /// Optional checked/toggled state for switches and checkboxes.
    #[get(skip)]
    pub(crate) checked: Option<bool>,
    /// Whether the control is disabled.
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Whether this node holds keyboard focus.
    #[get(type(copy))]
    pub(crate) focused: bool,
    /// Heading level (`1..=6`) for heading roles, or `0`.
    #[get(type(copy))]
    pub(crate) heading_level: u8,
    /// ARIA live-region politeness (`"off"`, `"polite"`, or `"assertive"`).
    pub(crate) live_region: String,
    /// Optional expanded/collapsed state for disclosures, accordions, and comboboxes.
    #[get(skip)]
    pub(crate) expanded: Option<bool>,
    /// Optional selected state for tabs, options, and tree items.
    #[get(skip)]
    pub(crate) selected: Option<bool>,
    /// Whether this dialog traps keyboard focus as a modal surface.
    #[get(type(copy))]
    pub(crate) modal: bool,
    /// Optional numeric range minimum value.
    #[get(skip)]
    pub(crate) value_min: Option<f32>,
    /// Optional numeric range maximum value.
    #[get(skip)]
    pub(crate) value_max: Option<f32>,
    /// Optional numeric range current value.
    #[get(skip)]
    pub(crate) value_now: Option<f32>,
    /// Logical screen-space bounds.
    #[get(type(copy))]
    pub(crate) bounds: AiRect,
    /// Ordered accessible child scene node indices.
    pub(crate) children: Vec<u32>,
}

/// Serializable pointer, focus, hover, and cursor interaction snapshot.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct AiInteractionInfo {
    /// Currently hovered node arena index, if any.
    #[get(skip)]
    pub(crate) hovered_node: Option<u32>,
    /// Currently focused node arena index, if any.
    #[get(skip)]
    pub(crate) focused_node: Option<u32>,
    /// Currently pressed node arena index, if any.
    #[get(skip)]
    pub(crate) pressed_node: Option<u32>,
    /// Active OS/Web cursor icon label.
    pub(crate) cursor: String,
    /// Latest pointer logical X coordinate.
    #[get(type(copy))]
    pub(crate) pointer_x: f32,
    /// Latest pointer logical Y coordinate.
    #[get(type(copy))]
    pub(crate) pointer_y: f32,
}

/// Serializable platform capabilities and registered dynamic OTA metadata.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct AiRuntimeMeta {
    /// Active platform target name.
    pub(crate) platform: String,
    /// Whether hardware GPU acceleration is supported.
    #[get(type(copy))]
    pub(crate) hardware_gpu: bool,
    /// Whether multi-touch input is supported.
    #[get(type(copy))]
    pub(crate) touch_input: bool,
    /// Registered custom URI protocol schemes.
    pub(crate) registered_protocols: Vec<String>,
    /// Total accessibility nodes compiled in the latest A11y tree.
    #[get(type(copy))]
    pub(crate) accessibility_node_count: usize,
}

/// Compact visual style summary attached to each `AiLayoutNode`.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiStyleSummary {
    /// CSS display mode (`"Flex"`, `"Grid"`, `"Block"`, `"None"`).
    pub(crate) display: String,
    /// Positioning scheme (`"Relative"`, `"Absolute"`, `"Fixed"`).
    pub(crate) position: String,
    /// Overflow policy (`"Visible"`, `"Hidden"`, `"Scroll"`).
    pub(crate) overflow: String,
    /// Stacking z-index.
    #[get(type(copy))]
    pub(crate) z_index: i32,
    /// Opacity in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) opacity: f32,
    /// Optional hex RGBA background color string (`"#RRGGBBAA"`).
    #[get(skip)]
    pub(crate) background_hex: Option<String>,
    /// Structural border stroke width in logical pixels.
    #[get(type(copy))]
    pub(crate) border_width: f32,
    /// Structural border color hex string (`"#RRGGBBAA"`).
    pub(crate) border_hex: String,
    /// Top-left corner radius in logical pixels.
    #[get(type(copy))]
    pub(crate) radius: f32,
    /// Foreground text hex color string (`"#RRGGBBAA"`).
    pub(crate) text_color_hex: String,
    /// Font size in logical pixels.
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Font weight label (`"Normal"`, `"Medium"`, `"SemiBold"`, `"Bold"`).
    pub(crate) font_weight: String,
    /// Cursor icon name.
    pub(crate) cursor: String,
}

/// Hierarchical scene and layout node exported by AI Schema v1/v2.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiLayoutNode {
    /// Arena index of the retained scene node.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Generation counter of the retained scene node.
    #[get(type(copy))]
    pub(crate) generation: u32,
    /// Retained node kind (`"View"`, `"Text"`, `"Input"`, `"ScrollView"`, `"Canvas"`, `"Portal"`).
    pub(crate) kind: String,
    /// Semantic accessibility role (explicit `A11yProps` role when present, otherwise inferred).
    pub(crate) role: String,
    /// Measurement state (`Measured` vs `Unmeasured` for hidden/unmounted nodes).
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) layout_state: AiLayoutState,
    /// Arena-independent stable semantic key resolved from node key, `test_id`, or explicit accessibility label.
    #[serde(default)]
    #[get(skip)]
    pub(crate) stable_key: Option<String>,
    /// Author-declared test identifier resolved from `test_id:` hint or node reconciliation key.
    #[serde(default)]
    #[get(skip)]
    pub(crate) test_id: Option<String>,
    /// Author or framework component identifier resolved from `component:` hint.
    #[serde(default)]
    #[get(skip)]
    pub(crate) component_key: Option<String>,
    /// Stable business row identifier resolved from `row_key:` hint or `orders.row.*` key.
    #[serde(default)]
    #[get(skip)]
    pub(crate) row_key: Option<String>,
    /// Optional dev-only `file:line` source location resolved from `src:` hint.
    #[serde(default)]
    #[get(skip)]
    pub(crate) source_location: Option<String>,
    /// Whether sensitive text or input value on this node was masked with `[REDACTED]`.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) redacted: bool,
    /// Explicit accessibility label when set on the node.
    #[get(skip)]
    pub(crate) a11y_label: Option<String>,
    /// Explicit accessibility hint when set on the node.
    #[get(skip)]
    pub(crate) a11y_hint: Option<String>,
    /// Whether the control is marked disabled in accessibility or input state.
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Optional static text content (redacted when node key indicates a secret).
    #[get(skip)]
    pub(crate) text: Option<String>,
    /// Optional input placeholder text.
    #[get(skip)]
    pub(crate) placeholder: Option<String>,
    /// Optional current input value (redacted when masked as password or secret-keyed).
    #[get(skip)]
    pub(crate) value: Option<String>,
    /// Screen-space logical bounding rectangle (after ancestor scroll offsets).
    #[get(type(copy))]
    pub(crate) screen_bounds: AiRect,
    /// Conservative logical paint bounding rectangle including transform, shadow, focus ring, and text overhang.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) paint_bounds: AiRect,
    /// Whether this node's paint bounds intersected the latest rendered frame damage region.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) damage_intersected: bool,
    /// Raw laid-out bounding rectangle in parent flow space.
    #[get(type(copy))]
    pub(crate) layout_bounds: AiRect,
    /// Intrinsic aggregate content size `(width, height)`.
    #[get(type(copy))]
    pub(crate) content_size: AiRect,
    /// Active scroll offset `(x, y)` for scroll containers.
    #[get(type(copy))]
    pub(crate) scroll_x: f32,
    /// Active scroll offset Y.
    #[get(type(copy))]
    pub(crate) scroll_y: f32,
    /// Maximum horizontal scroll extent.
    #[get(type(copy))]
    pub(crate) max_scroll_x: f32,
    /// Maximum vertical scroll extent.
    #[get(type(copy))]
    pub(crate) max_scroll_y: f32,
    /// Whether the node is visible (`Display != None`, `opacity > 0`, positive dimensions).
    #[get(type(copy))]
    pub(crate) visible: bool,
    /// Whether the node accepts pointer clicks, input, or pointer cursor interaction.
    #[get(type(copy))]
    pub(crate) interactive: bool,
    /// Whether the pointer is currently hovering this node.
    #[get(type(copy))]
    pub(crate) hovered: bool,
    /// Whether this node holds keyboard focus.
    #[get(type(copy))]
    pub(crate) focused: bool,
    /// Whether this node is actively pressed.
    #[get(type(copy))]
    pub(crate) pressed: bool,
    /// Pre-order paint sequence number within the frame.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) paint_order: u32,
    /// Pointer hit-testing participation policy (`"Auto"` or `"None"`).
    #[serde(default)]
    pub(crate) pointer_events: String,
    /// Whether this node is visible, non-clipped, and accepts pointer hit-testing.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) hit_testable: bool,
    /// Effective ancestor clip intersection rectangle if clipped.
    #[serde(default)]
    #[get(skip)]
    pub(crate) clip_bounds: Option<AiRect>,
    /// 2D visual paint transform applied to this node.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) transform: AiTransformSummary,
    /// Detailed layout constraints, flex/grid tracks, spacing, and DPR-scaled physical bounds.
    #[serde(default)]
    pub(crate) layout_constraints: AiLayoutConstraints,
    /// Detailed typography and wrapping metadata.
    #[serde(default)]
    pub(crate) font: AiFontSummary,
    /// Measured text layout metrics when this node is a measured `Text` or `Input` node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) text_metrics: Option<AiTextMetricsSummary>,
    /// Caret, selection, and IME preedit geometry when this node is a measured `Input` node.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) caret_selection: Option<AiCaretSelectionSummary>,
    /// Focus ring geometry when this node defines a focus ring border.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) focus_ring: Option<AiFocusRingSummary>,
    /// Virtualized list scroll metrics when this node hosts virtualized rows.
    #[serde(default)]
    #[get(skip)]
    pub(crate) virtual_list: Option<AiVirtualListMeta>,
    /// Compact visual style summary.
    pub(crate) style: AiStyleSummary,
    /// Ordered child layout nodes.
    pub(crate) children: Vec<AiLayoutNode>,
}

/// Automatically detected layout or visual anomaly reported in `AiRuntimeSnapshot`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct AiLayoutAnomaly {
    /// Classification of the detected anomaly.
    #[get(type(copy))]
    pub(crate) kind: AiAnomalyKind,
    /// Affected node arena index.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Human- and AI-readable diagnostic message.
    pub(crate) message: String,
    /// Screen-space bounds of the offending node.
    #[get(type(copy))]
    pub(crate) bounds: AiRect,
}

/// Complete AI Schema v1/v2 (`euv.ai.schema.v1` / `euv.ai.schema.v2`) runtime snapshot.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiRuntimeSnapshot {
    /// Protocol version tag (`"euv.ai.schema.v1"` or `"euv.ai.schema.v2"`).
    pub(crate) protocol_version: String,
    /// Explicit schema version field (`"euv.ai.schema.v1"` or `"euv.ai.schema.v2"`).
    #[serde(default)]
    pub(crate) schema_version: String,
    /// Deterministic frame identifier bound to this snapshot capture boundary.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Retained scene tree mutation revision bound to this snapshot capture boundary.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Auditable count of sensitive fields redacted in this snapshot.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) redacted_field_count: usize,
    /// Window and viewport metrics.
    pub(crate) window: AiWindowInfo,
    /// Rendering, FPS, and layout telemetry.
    pub(crate) performance: AiPerfInfo,
    /// Live reactive signal/memo/effect/scope telemetry.
    #[get(type(copy))]
    pub(crate) reactive: AiReactiveInfo,
    /// Pointer, focus, hover, and cursor state.
    pub(crate) interaction: AiInteractionInfo,
    /// Platform capabilities and accessibility counts.
    pub(crate) runtime: AiRuntimeMeta,
    /// Optional structured 3D/2D game engine telemetry reported via `AiAppHooks`.
    #[get(skip)]
    pub(crate) game_stats: Option<Value>,
    /// Full semantic accessibility tree compiled from `App::a11y_tree()`.
    pub(crate) accessibility_tree: Vec<AiA11yNode>,
    /// Optional hierarchical scene & layout tree.
    #[get(skip)]
    pub(crate) layout_tree: Option<AiLayoutNode>,
    /// Automatically detected layout/visual anomalies.
    pub(crate) anomalies: Vec<AiLayoutAnomaly>,
}

/// Same-frame diagnostic bundle pairing `frame_id`, `scene_revision`, asset version, logical/layout/paint/a11y trees, masked screenshot regions, and optional redacted RGBA FNV-1a digest.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiSameFrameCapture {
    /// Monotonic frame identifier shared across snapshot and pixel capture.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Scene mutation revision shared across snapshot and pixel capture.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Deterministic asset/font/scale version bound to this captured frame.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) asset_version: u64,
    /// AI Schema v2 runtime & layout snapshot captured at the same frame boundary.
    pub(crate) snapshot: AiRuntimeSnapshot,
    /// Optional deterministic FNV-1a hash of the redacted RGBA8 framebuffer captured at the same frame boundary.
    #[get(skip)]
    pub(crate) rgba_fnv1a: Option<u64>,
    /// Source of the pixel digest (`"software_buffer"`, `"gpu_readback"`, `"os_window"`, or `"unsynced"`).
    pub(crate) capture_source: String,
    /// Strongly typed capture source classification.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) capture_source_kind: AiCaptureSource,
    /// Whether pixel state and scene tree revision are verified synchronized on the same rendered frame.
    #[get(type(copy))]
    pub(crate) synced: bool,
    /// Auditable regions masked out of both snapshot values and captured screenshot pixels.
    #[serde(default)]
    pub(crate) masked_regions: Vec<AiRedactedRegion>,
    /// Separated logical/semantic tree bound to this frame.
    #[serde(default)]
    pub(crate) logical_tree: Vec<AiLogicalNode>,
    /// Separated paint/clip/z-order tree bound to this frame.
    #[serde(default)]
    pub(crate) paint_tree: Vec<AiPaintNode>,
}

/// Optional host-application telemetry and interactive control hooks bound to `AiSchemaProtocol` or `DevAutomationBridge`.
#[derive(Clone, CustomDebug, Default, New)]
pub struct AiAppHooks {
    /// Callback returning active route path.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) route_getter: Option<Rc<dyn Fn() -> String>>,
    /// Callback returning active design scheme label.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) scheme_getter: Option<Rc<dyn Fn() -> String>>,
    /// Callback returning structured 3D/2D game engine telemetry JSON.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) game_stats_getter: Option<Rc<dyn Fn() -> Value>>,
    /// Callback navigating to a requested route string.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) navigate_handler: Option<AiNavigateHandler>,
    /// Callback updating active scheme and/or mode.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) theme_handler: Option<AiThemeHandler>,
    /// Callback dispatching structured game engine controls.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) game_control_handler: Option<AiGameControlHandler>,
    /// Callback mutating any host-application runtime configuration key.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) config_handler: Option<AiConfigHandler>,
    /// Callback reading active host-application configuration values.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) config_reader: Option<AiConfigReader>,
    /// Callback reading host process idle CPU percentage for live verification gates.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) idle_cpu_getter: Option<AiIdleCpuGetter>,
    /// Callback reading host process idle resident set size in bytes for live verification gates.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) idle_rss_getter: Option<AiIdleRssGetter>,
}

/// Per-action execution outcome entry emitted inside `AiBatchReport`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiBatchStepResult {
    /// Zero-based index of the action in the submitted batch.
    #[get(type(copy))]
    pub(crate) step_index: usize,
    /// Whether this step succeeded.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Optional structured result payload returned by `SetConfig`, `ApplyConfig`, or `GameControl`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) result: Option<Value>,
    /// Optional error message when `ok == false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) error: Option<String>,
}

/// Aggregated result returned by `AiSchemaRequest::ExecuteBatch`.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiBatchReport {
    /// True when every action in the batch succeeded.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Number of actions completed successfully.
    #[get(type(copy))]
    pub(crate) completed_steps: usize,
    /// Total actions submitted in the batch.
    #[get(type(copy))]
    pub(crate) total_steps: usize,
    /// Current frame identifier after executing the batch.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Current scene revision after executing the batch.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Per-step execution outcomes.
    pub(crate) steps: Vec<AiBatchStepResult>,
    /// Post-batch layout anomalies detected without building a full layout tree.
    pub(crate) anomalies: Vec<AiLayoutAnomaly>,
    /// Optional lightweight post-batch runtime snapshot when `include_snapshot == true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) snapshot: Option<AiRuntimeSnapshot>,
}

/// Result of an AI Schema `HitTest` query at logical coordinates `(x, y)`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct AiHitTestResult {
    /// Hit node arena index if any node matched `(x, y)`.
    #[get(skip)]
    pub(crate) hit_node_index: Option<u32>,
    /// Hit node semantic role.
    #[get(skip)]
    pub(crate) hit_role: Option<String>,
    /// Hit node text or value if present (redacted for sensitive nodes).
    #[get(skip)]
    pub(crate) hit_text: Option<String>,
    /// Ancestor chain of node indices from hit leaf up to root.
    pub(crate) ancestor_indices: Vec<u32>,
}

/// Unified AI Schema v1/v2 JSON response envelope.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct AiSchemaResponse {
    /// Protocol version (`"euv.ai.schema.v1"` or `"euv.ai.schema.v2"`).
    pub(crate) protocol_version: String,
    /// Whether the request succeeded.
    #[get(type(copy))]
    pub(crate) ok: bool,
    /// Optional error message when `ok == false`.
    #[get(skip)]
    pub(crate) error: Option<String>,
    /// Structured JSON payload matching the executed operation.
    pub(crate) data: Value,
    /// Optional machine-readable error code (e.g. `"BACKPRESSURE"`).
    #[new(skip)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) code: Option<String>,
}

/// Measured deterministic text layout summary attached to measured `Text` and `Input` nodes.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiTextMetricsSummary {
    /// Measured logical text block width in pixels.
    #[get(type(copy))]
    pub(crate) measured_width: f32,
    /// Measured logical text block height in pixels.
    #[get(type(copy))]
    pub(crate) measured_height: f32,
    /// Computed logical line height in pixels.
    #[get(type(copy))]
    pub(crate) line_height_px: f32,
    /// Number of laid-out text lines.
    #[get(type(copy))]
    pub(crate) line_count: usize,
    /// Whether the laid-out text was truncated or exceeded its container bounds.
    #[get(type(copy))]
    pub(crate) truncated: bool,
}

/// Caret, selection, and IME composition diagnostics exported for measured `Input` nodes.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiCaretSelectionSummary {
    /// Unicode scalar caret index within the input value.
    #[get(type(copy))]
    pub(crate) caret_char_index: usize,
    /// Clamped UTF-8 byte offset of the caret within the input value.
    #[get(type(copy))]
    pub(crate) caret_byte_index: usize,
    /// Whether the caret is currently focused and in its visible blink phase.
    #[get(type(copy))]
    pub(crate) caret_visible: bool,
    /// Logical screen-space bounding rectangle of the caret when measurable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) caret_bounds: Option<AiRect>,
    /// Inclusive starting Unicode scalar index of the active selection when non-empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) selection_start_char: Option<usize>,
    /// Exclusive ending Unicode scalar index of the active selection when non-empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) selection_end_char: Option<usize>,
    /// Logical screen-space bounding rectangles covering the active text selection.
    pub(crate) selection_bounds: Vec<AiRect>,
    /// Active IME composition string (redacted for sensitive inputs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) preedit_text: Option<String>,
    /// Whether non-empty IME composition text is currently active.
    #[get(type(copy))]
    pub(crate) preedit_active: bool,
    /// Whether the input allows multiple lines.
    #[get(type(copy))]
    pub(crate) multiline: bool,
    /// Whether the input masks characters as a password field.
    #[get(type(copy))]
    pub(crate) password: bool,
}

/// Focus ring border geometry exported on focusable nodes and top-level debug diagnostics.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiFocusRingSummary {
    /// Whether the owning node currently holds keyboard focus.
    #[get(type(copy))]
    pub(crate) active: bool,
    /// Focus ring stroke width in logical pixels.
    #[get(type(copy))]
    pub(crate) width: f32,
    /// Focus ring stroke color formatted as `#rrggbbaa`.
    pub(crate) color_hex: String,
    /// Outer logical screen-space bounding rectangle of the focus ring.
    #[get(type(copy))]
    pub(crate) bounds: AiRect,
}

/// Latest frame damage region normalized to logical viewport coordinates.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiDamageSummary {
    /// Whether the frame promoted to full-viewport damage.
    #[get(type(copy))]
    pub(crate) full_damage: bool,
    /// Fraction of physical viewport area rasterized (`0.0..=1.0`).
    #[get(type(copy))]
    pub(crate) dirty_area_ratio: f32,
    /// Diagnostic reason explaining any full-viewport redraw promotion.
    pub(crate) full_redraw_reason: String,
    /// Number of active disjoint damage rectangles recorded.
    #[get(type(copy))]
    pub(crate) active_rect_count: usize,
    /// Aggregate damage bounding box in logical pixels when non-empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) bounds: Option<AiRect>,
    /// Clamped disjoint damage rectangles in logical pixels.
    pub(crate) rects: Vec<AiRect>,
}

/// Per-phase frame timing breakdown and submission path telemetry exported in debug diagnostics.
#[derive(Clone, Copy, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiFrameTimingSummary {
    /// Whether opt-in per-phase timing instrumentation is enabled on the runtime.
    #[get(type(copy))]
    pub(crate) telemetry_enabled: bool,
    /// Input polling and dispatch duration in microseconds.
    #[get(type(copy))]
    pub(crate) input_us: u64,
    /// Reactive flush, animation tick, and damage collection duration in microseconds.
    #[get(type(copy))]
    pub(crate) reactive_us: u64,
    /// Layout computation duration in microseconds.
    #[get(type(copy))]
    pub(crate) layout_us: u64,
    /// Display-list compilation duration in microseconds.
    #[get(type(copy))]
    pub(crate) paint_list_us: u64,
    /// Rasterization or GPU command encoding duration in microseconds.
    #[get(type(copy))]
    pub(crate) raster_us: u64,
    /// Presentation duration in microseconds.
    #[get(type(copy))]
    pub(crate) present_us: u64,
    /// Whether the frame executed the composite-only fast path.
    #[get(type(copy))]
    pub(crate) composite_only: bool,
    /// Whether the frame executed on the GPU direct-draw path without a CPU RGBA mirror.
    #[get(type(copy))]
    pub(crate) gpu_direct_draw: bool,
    /// Total CPU RGBA upload bytes emitted on the latest frame.
    #[get(type(copy))]
    pub(crate) cpu_rgba_upload_bytes: usize,
}

/// Last intercepted panic record exported inside `AiErrorBoundarySummary`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiErrorBoundaryFaultSummary {
    /// Monotonic boundary-local fault sequence number.
    #[get(type(copy))]
    pub(crate) sequence: u64,
    /// Execution category where the panic was intercepted.
    pub(crate) origin: String,
    /// Human-readable scope or widget identifier.
    pub(crate) scope: String,
    /// Extracted panic payload message.
    pub(crate) message: String,
    /// Monotonic timestamp recorded in milliseconds.
    #[get(type(copy))]
    pub(crate) timestamp_ms: u64,
}

/// Active error boundary health and fault counter summary exported from `SceneTree`.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiErrorBoundarySummary {
    /// Arena index of the error boundary host node.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Logical error boundary name.
    pub(crate) name: String,
    /// Current boundary state (`"Healthy"`, `"Degraded"`, or `"Tripped"`).
    pub(crate) state: String,
    /// Total faults caught across the boundary lifetime.
    #[get(type(copy))]
    pub(crate) total_faults: u64,
    /// Consecutive faults since the last success or recovery.
    #[get(type(copy))]
    pub(crate) consecutive_faults: u32,
    /// Total explicit recoveries back to `Healthy`.
    #[get(type(copy))]
    pub(crate) recoveries: u64,
    /// Total guarded invocations that completed without panicking.
    #[get(type(copy))]
    pub(crate) successful_invocations: u64,
    /// Number of recent fault records currently retained in history.
    #[get(type(copy))]
    pub(crate) history_len: usize,
    /// Most recent intercepted fault record when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) last_fault: Option<AiErrorBoundaryFaultSummary>,
}

/// Single evaluated candidate node reported inside `AiHitTestExplanation`.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct AiHitTestCandidate {
    /// Retained scene node arena index.
    #[get(type(copy))]
    pub(crate) node_index: u32,
    /// Retained scene node generation.
    #[get(type(copy))]
    pub(crate) generation: u32,
    /// Retained node kind label.
    pub(crate) kind: String,
    /// Semantic role label.
    pub(crate) role: String,
    /// Author-declared test identifier when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) test_id: Option<String>,
    /// Redacted accessibility label, text, or input value preview when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) label: Option<String>,
    /// Stacking z-index.
    #[get(type(copy))]
    pub(crate) z_index: i32,
    /// Whether this node participates in a top-layer portal or fixed pass.
    #[get(type(copy))]
    pub(crate) is_top_layer: bool,
    /// Transformed and scroll-shifted logical screen-space bounds.
    #[get(type(copy))]
    pub(crate) screen_bounds: AiRect,
    /// Effective ancestor clip rectangle when clipped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) clip_bounds: Option<AiRect>,
    /// Pointer events participation policy (`"Auto"` or `"None"`).
    pub(crate) pointer_events: String,
    /// Node opacity in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) opacity: f32,
    /// Machine-readable hit-test classification for this candidate.
    pub(crate) outcome: String,
    /// Human- and AI-readable explanation for why this candidate hit or missed.
    pub(crate) reason: String,
}

/// Structured hit-test trace explaining why a click at `(x, y)` hit a node or missed an optional target selector.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiHitTestExplanation {
    /// Evaluated logical X coordinate.
    #[get(type(copy))]
    pub(crate) x: f32,
    /// Evaluated logical Y coordinate.
    #[get(type(copy))]
    pub(crate) y: f32,
    /// Authoritative live hit-test result from `LayoutEngine::hit_test_tree`.
    pub(crate) hit: AiHitTestResult,
    /// Optional target selector evaluated against the hit-test outcome.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) target_selector: Option<UiSelector>,
    /// Arena index of the first node matched by `target_selector`, if found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) target_node_index: Option<u32>,
    /// True when the hit node equals or descends from `target_node_index`.
    #[get(type(copy))]
    pub(crate) target_hit: bool,
    /// Concise summary explaining the hit-test outcome.
    pub(crate) summary: String,
    /// Ordered front-to-back candidates covering `(x, y)` plus the optional target node.
    pub(crate) candidates: Vec<AiHitTestCandidate>,
}

/// Comprehensive AI-friendly runtime diagnostics bundle combining timings, damage, reactive metrics, error boundaries, events, and anomalies.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiDebugDiagnostics {
    /// Protocol version tag (`"euv.ai.schema.v2"`).
    pub(crate) protocol_version: String,
    /// Latest rendered frame identifier.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Latest retained scene mutation revision.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Active platform target label.
    pub(crate) platform: String,
    /// Window and viewport state.
    pub(crate) window: AiWindowInfo,
    /// Rendering, FPS, and layout summary metrics.
    pub(crate) performance: AiPerfInfo,
    /// Per-phase frame timing breakdown and backend submission flags.
    #[get(type(copy))]
    pub(crate) frame_timing: AiFrameTimingSummary,
    /// Latest frame damage summary normalized to logical pixels.
    pub(crate) damage: AiDamageSummary,
    /// Live reactive signal, memo, effect, and scope counts.
    #[get(type(copy))]
    pub(crate) reactive: AiReactiveInfo,
    /// Currently linked reactive dependency edges.
    #[get(type(copy))]
    pub(crate) reactive_live_edges: usize,
    /// Monotonic total reactive dependency edge allocations.
    #[get(type(copy))]
    pub(crate) reactive_edge_alloc_count: u64,
    /// Pointer, hover, focus, pressed, and cursor interaction snapshot.
    pub(crate) interaction: AiInteractionInfo,
    /// Active focus ring summary for the currently focused node, if configured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) focus_ring: Option<AiFocusRingSummary>,
    /// Ordered summaries of all active non-disposed error boundaries.
    pub(crate) error_boundaries: Vec<AiErrorBoundarySummary>,
    /// Recent chronological runtime event breadcrumbs.
    pub(crate) recent_events: Vec<RuntimeEventBreadcrumb>,
    /// Default unified UI anomaly audit report.
    pub(crate) anomaly_report: UiAnomalyReport,
    /// Total retained panic forensics records.
    #[get(type(copy))]
    pub(crate) panic_count: usize,
    /// Optional full recursive layout tree when `include_layout_tree == true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) layout_tree: Option<AiLayoutNode>,
    /// Optional hit-test explanation when coordinates were requested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) hit_test: Option<AiHitTestExplanation>,
}

/// Outcome returned by fail-only or explicit redacted diagnostic screenshot capture requests.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiScreenshotCaptureResult {
    /// True when a redacted PPM diagnostic artifact was written.
    #[get(type(copy))]
    pub(crate) captured: bool,
    /// True when capture was gated to run only on failure.
    #[get(type(copy))]
    pub(crate) only_on_failure: bool,
    /// Effective failure condition evaluated before writing the artifact.
    #[get(type(copy))]
    pub(crate) failed: bool,
    /// Rendered frame identifier at capture time.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Output filesystem path when `captured == true`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[get(skip)]
    pub(crate) path: Option<String>,
    /// Machine-readable capture status reason.
    pub(crate) reason: String,
}

/// Stateless AI Schema v1/v2 protocol dispatcher and runtime inspector facade.
#[derive(Clone, Copy, Debug, Default)]
pub struct AiSchemaProtocol;
