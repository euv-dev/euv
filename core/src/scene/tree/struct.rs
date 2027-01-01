use super::*;

/// Flat generation-indexed arena holding the entire retained UI scene graph with dense SoA metadata and intrusive child topology.
#[derive(CustomDebug, Data)]
pub struct SceneTree {
    /// Contiguous node storage vector.
    pub(crate) nodes: Vec<SceneNode>,
    /// Dense 8-byte SoA metadata parallel to `nodes` (generation, structural flags, dirty mask).
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) meta: Vec<NodeMeta>,
    /// Dense 24-byte SoA intrusive doubly-linked tree topology parallel to `nodes` (0 `Vec<NodeId>` heap allocations).
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) topology: Vec<NodeTopology>,
    /// Dense 32-byte SoA compact paint style array parallel to `nodes`.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) compact_paints: Vec<CompactPaintStyle>,
    /// Sparse slot-recycled table of rare paint effects (`Shadow`, `LinearGradient`, `Transform2D`, `focus_ring`, `backdrop_blur`).
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) effect_table: EffectTable,
    /// Recycled slot indices for O(1) node allocation.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) free_list: Vec<u32>,
    /// Incrementally maintained count of live nodes for O(1) `live_node_count()`.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) live_count: usize,
    /// Incrementally maintained count of attached `Lifecycle` observers for O(1) zero-lifecycle traversal skipping.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) live_lifecycle_count: usize,
    /// Root scene node handle.
    #[get(type(copy))]
    pub(crate) root: NodeId,
    /// Focus, hover, and pointer-press tracking state.
    #[get(type(copy))]
    pub(crate) focus: FocusManager,
    /// Monotonic structural/visual mutation counter.
    #[get(type(copy))]
    pub(crate) revision: u64,
    /// Monotonic tree-topology mutation counter bumped only on node attach, detach, reorder, replace, or creation.
    #[get(type(copy))]
    pub(crate) topology_revision: u64,
    /// Active paint/transform node transitions ticked on every frame until settled.
    pub(crate) transitions: Vec<NodeTransition>,
    /// Blinking visibility state of the focused text input caret (`true` = visible phase).
    #[get(type(copy))]
    pub(crate) caret_visible: bool,
    /// Incrementally maintained registry of live `NodeKind::Portal` and `Position::Fixed` nodes.
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) portal_nodes: Vec<NodeId>,
    /// Incrementally maintained registry of live `Overflow::Scroll` container nodes.
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) scroll_nodes: Vec<NodeId>,
    /// Bounded list of nodes marked paint/scroll dirty since the last `collect_paint_damage` pass.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) dirty_paint_nodes: Vec<NodeId>,
    /// Flag raised when structural/layout mutations or >64 dirty nodes require full viewport damage.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) full_damage_pending: bool,
    /// Flag raised when one or more layout/children/text mutations occurred since the last damage collection.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) layout_damage_pending: bool,
    /// Flag raised when `dirty_paint_nodes` exceeded `DIRTY_PAINT_FULL_THRESHOLD` since the last collection.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) full_damage_overflow: bool,
    /// Number of newly allocated nodes created since the last damage collection (promotes to overflow above threshold).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) created_since_damage: usize,
    /// Pre-mutation conservative logical screen rectangles for disposed, reparented, or shrinking-halo nodes.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) extra_logical_damage: Vec<Rect>,
    /// Active native text selection state across one or more selectable `NodeKind::Text` nodes, if any.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) text_selection: Option<SelectionState>,
    /// Precomputed ordered per-node `(node_id, start_char, end_char)` spans for the active `text_selection`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) text_selection_spans: Vec<(NodeId, usize, usize)>,
    /// Whether mobile touch-selection handles and floating Copy / Select All toolbar are currently active.
    #[get(type(copy))]
    pub(crate) touch_selection_active: bool,
    /// Whether a mobile touch-selection teardrop handle is actively being dragged (hides floating toolbar during drag).
    #[get(type(copy))]
    pub(crate) touch_selection_dragging: bool,
    /// Active `NodeKind::Input` node targeted by mobile touch selection when selecting inside an editable input.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) touch_selection_input_node: Option<NodeId>,
    /// Active project-aligned theme tokens for the floating touch-selection Copy / Select All toolbar and handles.
    #[get(type(copy))]
    pub(crate) touch_selection_theme: TouchSelectionToolbarTheme,
    /// Currently pressed action inside the floating touch-selection toolbar for concentric press-state highlight feedback.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) touch_selection_pressed: Option<TouchSelectionToolbarAction>,
    /// Registry of live nodes with active backdrop-blur radii `(node_id, blur_radius)` for effect-dependency damage propagation.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) backdrop_blur_nodes: Vec<(NodeId, f32)>,
    /// Cumulative count of genuine layout-invalidating mutations (`DIRTY_LAYOUT`, `DIRTY_CHILDREN`, `DIRTY_TEXT`, node creation).
    #[get(type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) layout_invalidations: u64,
    /// Whether the most recent `collect_surgical_paint_damage` pass observed only composite/scroll changes with zero layout or paint mutations.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) last_collect_composite_only: bool,
    /// Sparse generation-guarded theme ownership and origin snapshots keyed by arena slot index.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) theme_entries: HashMap<u32, ThemeNodeEntry>,
    /// Dense per-node monotonic paint epoch parallel to `nodes` for O(1) `PaintFragmentCache` invalidation.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) paint_epochs: Vec<u32>,
    /// Dense per-node monotonic subtree paint/layout/interaction epoch bumped along ancestors for O(1) fragment-cache validation.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) subtree_paint_epochs: Vec<u64>,
    /// Monotonic clock source for `subtree_paint_epochs`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) subtree_paint_clock: u64,
    /// Dense per-node monotonic mutation epoch parallel to `nodes` preserving lossless `SceneLayoutSoa` coherence across serial and paint dirty-clear passes.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) node_mutation_epochs: Vec<u32>,
    /// Monotonic counter bumped whenever a serial layout pass computes nodes or clears dirty layout flags.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) serial_layout_epoch: u64,
    /// Dense per-node `(layout_sig, text_metric_sig)` fingerprints parallel to `nodes` for automatic dirty-flag promotion on direct style mutations.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) style_sigs: Vec<(u64, u64)>,
    /// Flag raised when `LayoutEngine` skips a `Display::None` node carrying `DIRTY_SUBTREE_LAYOUT` so `mark_dirty` never breaks early on stale descendant bits.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) has_stale_hidden_dirty: bool,
    /// Bounded queue of target nodes awaiting post-layout ancestor `ScrollView` viewport reveal.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) pending_scroll_into_view: Vec<NodeId>,
    /// Active embedded WebView viewport container node synchronized with the host overlay while visible.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) active_webview_node: Option<NodeId>,
    /// True when the host platform suppresses all graphical overlay scrollbars (mobile, tablet, wearable, miniapp).
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) scrollbars_suppressed: bool,
    /// Active soft-keyboard height in logical dp (`0.0` when hidden).
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) keyboard_inset_height: f32,
    /// Logical viewport height paired with `keyboard_inset_height`.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) keyboard_viewport_height: f32,
    /// Logical top safe-area inset paired with `keyboard_inset_height`.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) keyboard_safe_top: f32,
    /// Flag requesting post-layout keyboard visibility adjustment for the currently focused editable input.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) keyboard_avoidance_pending: bool,
    /// Temporary vertical lift `(overlay_node, lift_dp)` applied to a bottom-anchored overlay panel while a soft keyboard is visible.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) keyboard_lifted_overlay: Option<(NodeId, f32)>,
    /// Dense per-node conservative subtree visual/hit bounding boxes in unscrolled layout space, synced by layout passes and preserved across paint/scroll revisions.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) subtree_bounds: Vec<Rect>,
    /// Dense per-node generation stamps validating `subtree_bounds[idx]` (`== nodes[idx].generation` when valid, `0` when invalidated).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) subtree_bounds_gen: Vec<u32>,
    /// Sparse O(log N) monotonic spatial child indices keyed by container arena index for large containers (`child_count >= SPATIAL_INDEX_MIN_CHILDREN`).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) spatial_indices: HashMap<u32, SpatialChildIndex>,
    /// Bounded list of nodes marked layout/text/children dirty since the last layout pass for O(dirty + depth) bottom-up relayout.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) dirty_layout_nodes: Vec<NodeId>,
    /// Flag raised when `dirty_layout_nodes` exceeded `DIRTY_LAYOUT_QUEUE_MAX` since the last layout pass.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) dirty_layout_overflow: bool,
    /// Monotonic counter bumped only on non-layout mutations (`DIRTY_PAINT`/`DIRTY_SCROLL`/`DIRTY_COMPOSITE` without layout flags) so `SceneLayoutSoa` can sync sparse layout-only dirties in O(dirty).
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) paint_only_revision: u64,
    /// Deferred `PointerLeave`, `PointerCancel`, and `Blur` callbacks queued when a hovered, pressed, or focused subtree is hidden, detached, or disposed.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) pending_interaction_events: Vec<(EventHandler, Event)>,
    /// Sparse registry of mounted scene-tree error boundary hosts (`0` heap bytes allocated until a boundary mounts).
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) error_boundaries: HashMap<NodeId, Rc<ErrorBoundaryTripper>>,
    /// Reusable generation-stamp array (`index -> epoch`) providing zero-alloc O(1) child keep-set lookups during `replace_children`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) replace_keep_stamps: Vec<u32>,
    /// Monotonic epoch counter paired with `replace_keep_stamps`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) replace_keep_epoch: u32,
    /// Reusable old-children scratch buffer avoiding per-call `Vec<NodeId>` allocations in `replace_children` / `replace_children_safe`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) replace_old_scratch: Vec<NodeId>,
    /// Reusable traversal scratch stack for `dispose_subtree_collect_into`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) dispose_stack_scratch: Vec<NodeId>,
}

/// Compact zero-allocation-on-query spatial child index for monotonic large containers (`child_count >= SPATIAL_INDEX_MIN_CHILDREN`).
#[derive(Clone, Debug, Default)]
pub(crate) struct SpatialChildIndex {
    /// Live `NodeId::generation` of the indexed container guarding against slot reuse.
    pub(crate) node_gen: u32,
    /// `SceneTree::topology_revision` captured when this index was constructed.
    pub(crate) topology_revision: u64,
    /// Primary monotonic axis (`SPATIAL_AXIS_Y` or `SPATIAL_AXIS_X`).
    pub(crate) axis: u8,
    /// Maximum conservative paint halo (shadow/focus ring) across indexed direct children.
    pub(crate) max_paint_halo: f32,
    /// Contiguous visible direct child handles in exact paint order.
    pub(crate) child_ids: Vec<NodeId>,
    /// Container-relative child start coordinate along `axis` (monotonically non-decreasing).
    pub(crate) starts: Vec<f32>,
    /// Container-relative prefix-maximum child end coordinate along `axis` (monotonically non-decreasing).
    pub(crate) prefix_max_ends: Vec<f32>,
}

/// Zero-allocation double-ended iterator over a node's direct children in `SceneTree`'s intrusive SoA topology.
#[derive(Clone, Debug)]
pub struct SceneChildIter<'a> {
    /// Shared slice of scene metadata carrying slot generations.
    pub(crate) meta: &'a [NodeMeta],
    /// Shared slice of intrusive sibling links.
    pub(crate) topology: &'a [NodeTopology],
    /// Current forward cursor slot index (`NODE_INDEX_NONE` when exhausted).
    pub(crate) head: u32,
    /// Current backward cursor slot index (`NODE_INDEX_NONE` when exhausted).
    pub(crate) tail: u32,
    /// Remaining unyielded direct children count.
    pub(crate) remaining: usize,
}

/// Shared scene storage pairing interior-mutable `SceneTree` access with a zero-steady-state-allocation deferred write queue.
#[derive(CustomDebug)]
pub(crate) struct SceneHandleInner {
    /// Interior-mutable retained UI scene tree.
    pub(crate) tree: RefCell<SceneTree>,
    /// Fast-path flag indicating at least one deferred mutation is queued (avoids `RefCell` touch in steady state).
    pub(crate) has_deferred: Cell<bool>,
    /// Fast-path flag mirroring `!tree.error_boundaries.is_empty()` (1-cycle zero-borrow check for event dispatch).
    pub(crate) has_error_boundaries: Cell<bool>,
    /// Fast-path flag mirroring `!tree.pending_interaction_events.is_empty()` (zero-borrow check for `take_pending_interaction_events`).
    pub(crate) has_pending_interactions: Cell<bool>,
    /// Lazily populated queue of re-entrant scene mutations deferred while `tree` is actively borrowed.
    #[debug(skip)]
    pub(crate) deferred_writes: RefCell<Vec<DeferredSceneWrite>>,
}

/// RAII guard tracking active `SceneTree` borrow nesting depth on the current thread.
#[derive(Debug)]
pub(crate) struct SceneBorrowGuard;

/// RAII guard restoring a temporarily suspended `ACTIVE_MOUNT_TREE` slot on closure exit or unwind.
#[derive(Debug)]
pub(crate) struct MountBatchRestoreGuard {
    /// Previously suspended `(inner_addr, tree_ptr)` batch slot to reinstate on drop.
    pub(crate) saved: Option<(usize, NonNull<SceneTree>)>,
}

/// RAII guard clearing the outer `ACTIVE_MOUNT_TREE` slot when `SceneHandle::with_mount_batch` exits or unwinds.
#[derive(Debug)]
pub(crate) struct MountBatchOuterGuard {
    /// Outer slot value present before entering this mount batch.
    pub(crate) previous: Option<(usize, NonNull<SceneTree>)>,
}

/// Owned scene payloads detached during `App::drop` so drops, cleanups, and lifecycle hooks run outside any tree borrow.
#[derive(Default)]
pub(crate) struct SceneDropPayload {
    /// Imperative cleanup callbacks collected from live nodes in the scene arena.
    pub(crate) cleanups: Vec<Box<dyn FnOnce()>>,
    /// Lifecycle observers collected from live nodes in the scene arena.
    pub(crate) observers: Vec<(NodeId, Rc<dyn Lifecycle>)>,
    /// Raw owner scope tags collected from live nodes in the scene arena for zero-closure disposal.
    pub(crate) owner_tags: Vec<u64>,
    /// Unboxed node extras removed from live nodes for post-borrow drop.
    pub(crate) extras: Vec<NodeExtras>,
    /// Pending interaction callbacks drained from the scene tree.
    pub(crate) interaction_events: Vec<(EventHandler, Event)>,
    /// Mounted error boundary trippers drained and marked disposed outside the borrow.
    pub(crate) error_boundaries: HashMap<NodeId, Rc<ErrorBoundaryTripper>>,
    /// Whether an active embedded WebView node was cleared during teardown.
    pub(crate) had_webview: bool,
}

/// Shared handle wrapping a `SceneTree` so UI code and external bridges can inspect or patch nodes directly.
#[derive(Clone, CustomDebug)]
pub struct SceneHandle {
    /// Shared interior-mutable scene storage and deferred mutation queue.
    pub(crate) inner: Rc<SceneHandleInner>,
}

/// Non-owning weak handle referencing a `SceneTree` so callbacks avoid forming reference cycles.
#[derive(Clone, CustomDebug, Default)]
pub struct WeakSceneHandle {
    /// Weak reference to shared scene storage and deferred mutation queue.
    pub(crate) inner: Weak<SceneHandleInner>,
}

/// Inline-first active touch contact buffer keeping up to 8 simultaneous pointers allocation-free.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ActiveTouchBuffer {
    /// Stack-inline sorted touch storage for the common `<= 8` pointer case.
    pub(crate) inline: [(u64, Point); 8],
    /// Number of valid entries stored in `inline`.
    pub(crate) inline_len: u8,
    /// Heap overflow storage used only when more than 8 pointers are active simultaneously.
    pub(crate) overflow: Vec<(u64, Point)>,
}

/// Plain imperative runtime state stored inside `ContextShared` with zero reactive allocations.
#[derive(Clone, CustomDebug)]
pub(crate) struct ContextState {
    /// Current viewport logical breakpoint.
    pub(crate) breakpoint: Breakpoint,
    /// Current logical viewport dimensions.
    pub(crate) viewport_size: Size,
    /// Current OS/app theme mode (`Light` / `Dark`).
    pub(crate) theme_mode: ThemeMode,
    /// Whether the host OS currently prefers Dark appearance.
    pub(crate) system_prefers_dark: bool,
    /// Active display safe-area insets.
    pub(crate) safe_area: SafeAreaInsets,
    /// Most recent recognized cross-platform gesture event.
    pub(crate) gesture: Option<GestureEvent>,
    /// Live horizontal touch-swipe drag displacement in logical pixels.
    pub(crate) swipe_drag_offset: f32,
    /// Monotonic counter incremented on OS Back button / Escape / edge-back triggers.
    pub(crate) system_back: u64,
    /// Optional target FPS cap (`None` = unlimited).
    pub(crate) fps_limit: Option<u32>,
    /// Smoothed live rendered frames-per-second telemetry.
    pub(crate) live_fps: f32,
    /// Idle-aware active presented frames-per-second telemetry.
    pub(crate) present_fps: f32,
    /// Whether the frame loop is currently idle.
    pub(crate) is_idle: bool,
    /// Native hardware display refresh rate in Hertz.
    pub(crate) display_refresh_rate: f32,
    /// Inline-first snapshot of currently active touch/pointer contacts `(pointer_id, position)` avoiding heap allocation for up to 8 pointers.
    pub(crate) active_touches: ActiveTouchBuffer,
    /// Whether the application has requested graceful termination.
    pub(crate) exit_requested: bool,
    /// Canonical cross-platform application lifecycle state.
    pub(crate) app_state: AppState,
    /// Live network reachability status.
    pub(crate) network_status: NetworkStatus,
    /// Whether the soft virtual keyboard / IME is currently visible.
    pub(crate) keyboard_visible: bool,
    /// Current soft virtual keyboard height in logical pixels.
    pub(crate) keyboard_height: f32,
    /// Current screen or window orientation.
    pub(crate) orientation: ScreenOrientation,
    /// Whether OS battery saver / low-power mode is currently enabled.
    pub(crate) low_power_mode: bool,
    /// Active OS/browser preferred BCP-47 locale string.
    pub(crate) locale: String,
    /// Whether the primary application window currently holds keyboard/input focus.
    pub(crate) window_focused: bool,
    /// Whether immersive fullscreen mode is active across app chrome and OS system bars.
    pub(crate) immersive_fullscreen: bool,
    /// Live screen-aligned 6-DOF gravity, linear acceleration, and gyroscope sensor sample.
    pub(crate) device_motion: DeviceMotionSample,
    /// Most recently received custom-scheme or universal deep link event.
    pub(crate) deep_link: Option<DeepLinkEvent>,
}

/// Ambient framework-managed imperative UI context binding the active `SceneHandle`, platform state, and typed extensions.
#[derive(Clone, CustomDebug, Data)]
pub struct Context {
    /// Shared scene tree handle for creating and mutating retained scene nodes.
    pub(crate) scene: SceneHandle,
    /// Active platform kind for capability-aware adaptation.
    #[get(type(copy))]
    pub(crate) platform: PlatformKind,
    /// Shared dynamic update hub enabling ambient component-level and page-level live updates.
    pub(crate) dynamic_hub: DynamicUpdateHub,
    /// Shared reference-counted context state, clock, timers, storage, listeners, and typed extensions.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) shared: Rc<ContextShared>,
}

/// Non-owning weak handle to `ContextShared` allowing external bridges to synchronize state without reference cycles.
#[derive(Clone, CustomDebug, Default)]
pub struct WeakContextState {
    /// Weak reference to shared context state.
    #[debug(skip)]
    pub(crate) shared: Weak<ContextShared>,
}

/// Single pending one-shot timeout entry scheduled on a `Context`.
#[derive(CustomDebug)]
pub(crate) struct ContextTimeoutEntry {
    /// Unique monotonic timeout identifier enabling cancellation prior to firing.
    pub(crate) id: u64,
    /// Wall-clock monotonic deadline in milliseconds (used by real Native/WASM sleep loops).
    pub(crate) due_wall_ms: u64,
    /// Deterministic logical clock deadline in milliseconds (used by headless/stepped frame tests).
    pub(crate) due_clock_ms: u64,
    /// One-shot closure invoked outside any `ContextShared` borrow once due.
    #[debug(skip)]
    pub(crate) callback: ContextTimeoutCallback,
}

/// Shared interior-mutable imperative context state, change listeners, typed extensions, timers, and storage.
#[derive(CustomDebug)]
pub(crate) struct ContextShared {
    /// Plain imperative state fields updated without reactive allocations.
    pub(crate) state: RefCell<ContextState>,
    /// Monotonic identifier counter for `Context::on_state_change` listeners.
    pub(crate) next_listener_id: Cell<u64>,
    /// Registered imperative change listeners notified whenever a `ContextState` field mutates.
    #[debug(skip)]
    pub(crate) state_listeners: RefCell<Vec<(u64, ContextStateChangeCallback)>>,
    /// Typed per-context extension storage allowing external layers (such as `euv-binding`) to attach lazy state.
    #[debug(skip)]
    pub(crate) extensions: RefCell<HashMap<TypeId, Rc<dyn Any>>>,
    /// Nested immersive fullscreen entry counter enabling balanced RAII enter/exit calls.
    pub(crate) fullscreen_depth: Cell<u32>,
    /// Monotonic runtime clock in milliseconds advanced deterministically by `App` frame steps.
    pub(crate) clock_ms: Cell<u64>,
    /// Monotonic counter generating unique timeout handles for `Context::schedule_timeout`.
    pub(crate) next_timer_id: Cell<u64>,
    /// Pending one-shot context timeout entries drained cleanly on frame ticks or idle wakeups.
    #[debug(skip)]
    pub(crate) pending_timers: RefCell<Vec<ContextTimeoutEntry>>,
    /// Cross-platform persistent key-value storage handle bound by `App::with_platform` (defaults to isolated in-memory storage).
    #[debug(skip)]
    pub(crate) storage: RefCell<PlatformStorageHandle>,
}

/// RAII scope guard restoring the previous ambient `Context` on drop.
#[derive(CustomDebug, New)]
pub struct ContextGuard {
    /// Previously bound ambient context to restore when leaving scope.
    pub(crate) previous: Option<Context>,
}
