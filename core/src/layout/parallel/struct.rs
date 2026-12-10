use super::*;

/// Per-pass execution diagnostics recorded by `ParallelLayoutSolver`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, Ord, PartialEq, PartialOrd)]
pub struct ParallelLayoutStats {
    /// Whether this layout pass forked work onto `EngineWorkerPool` worker threads.
    #[get(type(copy))]
    pub(crate) used_parallel: bool,
    /// Total child subtree tasks dispatched across parallel fork-join waves.
    #[get(type(copy))]
    pub(crate) parallel_tasks_dispatched: usize,
    /// Total concurrent threads available (`1 + worker_count`) during this pass.
    #[get(type(copy))]
    pub(crate) worker_threads_available: usize,
    /// Number of nodes translated via SIMD `simd_translate_subtree_4x`.
    #[get(type(copy))]
    pub(crate) simd_translations: usize,
    /// Number of ASCII text measurements accelerated via `simd_measure_ascii_advance`.
    #[get(type(copy))]
    pub(crate) simd_text_measures: usize,
    /// Number of nodes laid out during this pass.
    #[get(type(copy))]
    pub(crate) nodes_computed: usize,
    /// Number of nodes whose final layout geometry changed.
    #[get(type(copy))]
    pub(crate) nodes_changed: usize,
}

/// Compact flex item scratch record indexed by BFS slot for lock-free parallel layout workers.
#[derive(Clone, Copy, Data, Debug, Default, New)]
pub(crate) struct ParallelFlexItem {
    /// Target child BFS node index.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) bfs_index: u32,
    /// Current resolved item size updated during grow/shrink and re-probe passes.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) size: Size,
    /// Outer margin insets copied from `LayoutStyle`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) margin: Edges,
    /// Flex grow factor copied from `LayoutStyle`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[new(skip)]
    pub(crate) flex_grow: f32,
    /// Flex shrink factor copied from `LayoutStyle`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[new(skip)]
    pub(crate) flex_shrink: f32,
    /// Minimum main-axis floor for CSS flex-shrink clamping.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[new(skip)]
    pub(crate) min_main: f32,
    /// Effective `align-self` copied from `LayoutStyle`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) align_self: AlignSelf,
    /// Overflow clipping behavior copied from `LayoutStyle`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) overflow: Overflow,
    /// Packed `FLEX_ITEM_*` constraint bits.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) flags: u16,
}

/// Reusable thread-private scratch buffers and L1 interval text cache owned by one `EngineWorkerPool` lane.
#[derive(Clone, Debug, Default)]
pub struct WorkerLayoutScratch {
    /// Stack of normal-flow child BFS indices for active container recursion frames.
    pub(crate) flow_scratch: Vec<u32>,
    /// Stack of absolute/fixed overlay child BFS indices for active container recursion frames.
    pub(crate) abs_scratch: Vec<u32>,
    /// Stack of flex item records for active flex recursion frames.
    pub(crate) flex_items_scratch: Vec<ParallelFlexItem>,
    /// Stack of flex line `(start, end)` ranges into `flex_items_scratch`.
    pub(crate) flex_lines_scratch: Vec<(usize, usize)>,
    /// Iterative subtree traversal stack collecting arena indices for SIMD batch translation.
    pub(crate) translate_arena_scratch: Vec<u32>,
    /// Iterative BFS traversal stack used to collect descendants without recursion.
    pub(crate) translate_bfs_scratch: Vec<u32>,
    /// Reusable pool of per-line flex item buffers for recursive `solve_flex_line_serial` frames.
    pub(crate) line_items_pool: Vec<Vec<ParallelFlexItem>>,
    /// Thread-local lock-free 2-way set-associative interval text measurement cache.
    pub(crate) text_size_cache: TextSizeCache,
    /// Count of nodes computed on this worker lane during the active pass.
    pub(crate) nodes_computed: usize,
    /// Count of nodes whose bounds changed on this worker lane during the active pass.
    pub(crate) nodes_changed: usize,
    /// Count of nodes shifted via SIMD translation on this worker lane.
    pub(crate) simd_translations: usize,
    /// Count of ASCII text spans measured via SIMD on this worker lane.
    pub(crate) simd_text_measures: usize,
}

/// Lock-free array of per-lane `WorkerLayoutScratch` slots indexed exclusively by `EngineWorkerPool` lane ID.
#[derive(Debug)]
pub(crate) struct WorkerScratchBank {
    /// Fixed array of lane-exclusive scratch cells (`0` = caller, `1..=ENGINE_WORKER_MAX_THREADS` = workers).
    pub(crate) lanes: Vec<UnsafeCell<WorkerLayoutScratch>>,
}

/// Per-node metadata emitted into `ParallelOutputArena` for seamless `SplitLayoutCache` synchronization.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ParallelNodeResult {
    /// Committed border-box size prior to parent post-stretch.
    pub(crate) size: Size,
    /// Pre-stretch border-box rectangle preserved for `SplitLayoutCache` restoration.
    pub(crate) natural_bounds: Rect,
    /// Pre-stretch content-box rectangle preserved for `SplitLayoutCache` restoration.
    pub(crate) natural_content_bounds: Rect,
    /// Computed layout dependency mask (`LAYOUT_DEP_*`).
    pub(crate) dep_flags: u8,
    /// Invariant minimum available width for unwrapped text subtrees.
    pub(crate) min_avail_w: f32,
    /// Whether the parent post-stretched this node's final bounds.
    pub(crate) post_stretched: bool,
    /// Whether this node resolved under `Display::None`.
    pub(crate) hidden: bool,
    /// `ParallelOutputArena::pass_epoch` stamp identifying slots written during the active layout pass.
    pub(crate) written_epoch: u32,
    /// Precomputed 64-bit parent-facing `LayoutStyle` fingerprint populated in parallel on worker lanes.
    pub(crate) parent_facing_sig: u64,
    /// Whether any direct child has non-zero `z_index`.
    pub(crate) has_nonzero_z: bool,
}

/// Arena-indexed output buffers populated lock-free across pairwise-disjoint sibling subtrees.
#[derive(Clone, Debug, Default)]
pub(crate) struct ParallelOutputArena {
    /// Computed `LayoutBox` per arena slot.
    pub(crate) boxes: Vec<LayoutBox>,
    /// Computed `AvailableSpace` constraint per arena slot.
    pub(crate) constraints: Vec<Option<AvailableSpace>>,
    /// Computed conservative subtree bounding box per arena slot.
    pub(crate) subtree_bounds: Vec<Rect>,
    /// Computed per-node final metadata and `SplitLayoutCache` sync flags.
    pub(crate) results: Vec<ParallelNodeResult>,
    /// Active arena slot count for the current pass (`<= boxes.len()`).
    pub(crate) active_len: usize,
    /// Monotonic per-pass epoch eliminating per-pass zeroing of `constraints`, `subtree_bounds`, and `results`.
    pub(crate) pass_epoch: u32,
}

/// Raw disjoint-index writer handle shared across worker threads executing strictly disjoint sibling subtrees.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DisjointOutputView {
    /// Base pointer to `ParallelOutputArena::boxes`.
    pub(crate) boxes_ptr: *mut LayoutBox,
    /// Base pointer to `ParallelOutputArena::constraints`.
    pub(crate) constraints_ptr: *mut Option<AvailableSpace>,
    /// Base pointer to `ParallelOutputArena::subtree_bounds`.
    pub(crate) subtree_bounds_ptr: *mut Rect,
    /// Base pointer to `ParallelOutputArena::results`.
    pub(crate) results_ptr: *mut ParallelNodeResult,
    /// Arena slot length shared by all four output slices.
    pub(crate) arena_len: usize,
    /// Active pass epoch stamped onto every written `ParallelNodeResult`.
    pub(crate) pass_epoch: u32,
}

/// Per-task subtree translation specification dispatched across `EngineWorkerPool` after parallel child sizing.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ParallelShiftTask {
    /// Target child BFS root whose disjoint subtree will be translated.
    pub(crate) bfs_index: u32,
    /// Horizontal translation delta in logical pixels.
    pub(crate) delta_x: f32,
    /// Vertical translation delta in logical pixels.
    pub(crate) delta_y: f32,
}

/// Per-task placement record written back by parallel Grid or single-pass Flex workers.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ParallelChildOutcome {
    /// Computed border-box size returned by `solve_node_soa`.
    pub(crate) size: Size,
    /// Computed layout dependency mask.
    pub(crate) dep_flags: u8,
    /// Invariant minimum available width.
    pub(crate) min_avail_w: f32,
}

/// Per-task input specification dispatched for parallel Grid or Flex child subtrees.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ParallelChildTask {
    /// Target child BFS node index.
    pub(crate) bfs_index: u32,
    /// Incoming constraint space (local `(0, 0)` origin for pre-translation passes or final origin for Flex Pass 3).
    pub(crate) space: AvailableSpace,
    /// Execution run mode (`ComputeSize` or `PerformLayout`).
    pub(crate) mode: LayoutRunMode,
}

/// Disjoint raw-pointer view into `ParallelLayoutSolver::child_outcomes` for lock-free per-task writes.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct DisjointOutcomeView {
    /// Base pointer to contiguous per-task `ParallelChildOutcome` slots.
    pub(crate) outcomes_ptr: *mut ParallelChildOutcome,
    /// Total allocated task outcome count.
    pub(crate) outcomes_len: usize,
}

/// Shared fork-join execution context passed down the caller-thread parallel dispatch tree.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct ParallelForkContext<'a> {
    /// Read-only `Send + Sync` layout SoA slab.
    pub(crate) soa: &'a SceneLayoutSoa,
    /// Disjoint arena output writer shared across sibling workers.
    pub(crate) output_view: DisjointOutputView,
    /// Lane-exclusive worker scratch bank.
    pub(crate) scratch_bank: &'a WorkerScratchBank,
    /// Unified work-stealing worker pool.
    pub(crate) pool: &'a EngineWorkerPool,
    /// Reusable task list for the active parallel wave.
    pub(crate) child_tasks: &'a mut Vec<ParallelChildTask>,
    /// Reusable per-task outcome buffer for the active parallel wave.
    pub(crate) child_outcomes: &'a mut Vec<ParallelChildOutcome>,
    /// Reusable stack of normal-flow child BFS indices for caller-thread dispatch frames.
    pub(crate) dispatch_flow_scratch: &'a mut Vec<u32>,
    /// Reusable stack of absolute/fixed child BFS indices for caller-thread dispatch frames.
    pub(crate) dispatch_abs_scratch: &'a mut Vec<u32>,
    /// Reusable stack of post-stretch candidate records for single-pass flex dispatch frames.
    pub(crate) stretched_records_scratch: &'a mut Vec<(usize, Size, Edges)>,
    /// Reusable batch of disjoint child subtree translation tasks executed across `EngineWorkerPool`.
    pub(crate) shift_tasks_scratch: &'a mut Vec<ParallelShiftTask>,
    /// Reusable ordered flow-child buffer for two-pass parallel flex dispatch.
    pub(crate) two_pass_ordered_scratch: &'a mut Vec<u32>,
    /// Reusable flex item record buffer for two-pass parallel flex dispatch.
    pub(crate) two_pass_records_scratch: &'a mut Vec<ParallelFlexItem>,
    /// Reusable prepared flex item metadata buffer for two-pass parallel flex dispatch.
    pub(crate) two_pass_meta_scratch: &'a mut Vec<PreparedFlexItemMeta>,
    /// Reusable flex line range buffer for two-pass parallel flex dispatch.
    pub(crate) two_pass_lines_scratch: &'a mut Vec<(usize, usize)>,
    /// Reusable Pass-3 placement metadata buffer for parallel flex lines.
    pub(crate) placement_meta_scratch: &'a mut Vec<FlexPlacementMeta>,
    /// Cumulative dispatched parallel task counter for this pass.
    pub(crate) dispatched_tasks: &'a mut usize,
}

/// Resolved container box sizing, clamping, chrome, and content origin parameters.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ResolvedNodeConstraints {
    /// Own layout dependency flags (`LAYOUT_DEP_*`).
    pub(crate) own_deps: u8,
    /// Resolved outer width (explicit or stretched).
    pub(crate) resolved_w: Option<f32>,
    /// Resolved outer height (explicit or stretched).
    pub(crate) resolved_h: Option<f32>,
    /// Explicit CSS outer width prior to stretching.
    pub(crate) explicit_w: Option<f32>,
    /// Whether outer width came from parent stretch rather than explicit style.
    pub(crate) stretched_w: bool,
    /// Minimum outer width floor.
    pub(crate) min_w: f32,
    /// Maximum outer width ceiling.
    pub(crate) max_w: f32,
    /// Minimum outer height floor.
    pub(crate) min_h: f32,
    /// Maximum outer height ceiling.
    pub(crate) max_h: f32,
    /// Horizontal padding plus border width.
    pub(crate) chrome_h: f32,
    /// Vertical padding plus border width.
    pub(crate) chrome_v: f32,
    /// Inner available width for descendants.
    pub(crate) inner_avail_w: f32,
    /// Inner available height for descendants.
    pub(crate) inner_avail_h: f32,
    /// Logical X origin of the content box.
    pub(crate) content_origin_x: f32,
    /// Logical Y origin of the content box.
    pub(crate) content_origin_y: f32,
}

/// Precomputed Pass-1 flex item probe metadata returned by `prepare_flex_item`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PreparedFlexItemMeta {
    /// Known direct fixed/zero-basis size when Pass-1 probing can be skipped in O(1).
    pub(crate) zero_basis_size: Option<Size>,
    /// Resolved `flex-basis` override in logical pixels.
    pub(crate) explicit_basis_main: Option<f32>,
    /// Resolved minimum main-axis clamp in logical pixels.
    pub(crate) explicit_min_main: Option<f32>,
    /// Resolved maximum main-axis clamp in logical pixels.
    pub(crate) explicit_max_main: Option<f32>,
    /// Whether child is a `Text` node with `TextOverflow::Clip`.
    pub(crate) is_unwrapped_clip_text: bool,
    /// Whether child specifies a `Length::Number` main-axis dimension.
    pub(crate) has_px_main: bool,
}

/// Per-item Pass-3 placement metadata retained across the parallel flex line wave.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct FlexPlacementMeta {
    /// Target resolved width prior to post-join refinement.
    pub(crate) target_w: f32,
    /// Target resolved height prior to post-join refinement.
    pub(crate) target_h: f32,
    /// Available cross-axis slot after outer margin deduction.
    pub(crate) avail_item_cross: f32,
    /// Initial cross-axis alignment offset before auto-cross refinement.
    pub(crate) cross_offset: f32,
    /// Effective cross-axis alignment resolved from `align-self`/`align-items`.
    pub(crate) align: AlignItems,
    /// Whether this item has auto cross dimension under grow/shrink main-axis resizing.
    pub(crate) auto_cross_grow: bool,
    /// Whether this item was resized along the main axis via `flex-grow` or `flex-shrink`.
    pub(crate) main_resized_item: bool,
}

/// Lock-free parallel CPU dirty-subtree layout solver backed by `EngineWorkerPool` and SIMD micro-kernels.
#[derive(Debug)]
pub struct ParallelLayoutSolver {
    /// Reusable per-worker lane scratch bank eliminating allocations and mutexes during parallel waves.
    pub(crate) scratch_bank: WorkerScratchBank,
    /// Reusable output arena written lock-free by workers and committed to `SceneTree` and `SplitLayoutCache`.
    pub(crate) output_arena: ParallelOutputArena,
    /// Reusable scratch slice of parallel child dispatch tasks for the active top-level wave.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) child_tasks: Vec<ParallelChildTask>,
    /// Reusable scratch slice of per-task outcomes written to disjoint indices by workers.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) child_outcomes: Vec<ParallelChildOutcome>,
    /// Reusable stack of normal-flow child BFS indices for caller-thread dispatch frames.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) dispatch_flow_scratch: Vec<u32>,
    /// Reusable stack of absolute/fixed child BFS indices for caller-thread dispatch frames.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) dispatch_abs_scratch: Vec<u32>,
    /// Reusable stack of post-stretch candidate records for single-pass flex dispatch frames.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) stretched_records_scratch: Vec<(usize, Size, Edges)>,
    /// Reusable batch of disjoint child subtree translation tasks executed across `EngineWorkerPool`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) shift_tasks_scratch: Vec<ParallelShiftTask>,
    /// Reusable ordered flow-child buffer for two-pass parallel flex dispatch.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) two_pass_ordered_scratch: Vec<u32>,
    /// Reusable flex item record buffer for two-pass parallel flex dispatch.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) two_pass_records_scratch: Vec<ParallelFlexItem>,
    /// Reusable prepared flex item metadata buffer for two-pass parallel flex dispatch.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) two_pass_meta_scratch: Vec<PreparedFlexItemMeta>,
    /// Reusable flex line range buffer for two-pass parallel flex dispatch.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) two_pass_lines_scratch: Vec<(usize, usize)>,
    /// Reusable Pass-3 placement metadata buffer for parallel flex lines.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) placement_meta_scratch: Vec<FlexPlacementMeta>,
    /// Diagnostics captured from the most recent `compute_tree` invocation.
    pub(crate) last_stats: ParallelLayoutStats,
}

/// Raw disjoint pointer view enabling multi-core parallel writeback of `ParallelOutputArena` into `SceneTree`, `SceneLayoutSoa`, and `SplitLayoutCache`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct DisjointTreeCommitView {
    /// Raw mutable pointer to `SceneLayoutSoa::layout_boxes`.
    pub(crate) soa_boxes_ptr: *mut LayoutBox,
    /// Raw mutable pointer to `SceneLayoutSoa::dirty_masks`.
    pub(crate) soa_dirty_ptr: *mut u16,
    /// Length of `soa_boxes` and `soa_dirty`.
    pub(crate) soa_len: usize,
    /// Raw mutable pointer to `SceneLayoutSoa::gpu_outputs`.
    pub(crate) gpu_out_ptr: *mut GpuLayoutNodeOutput,
    /// Length of `gpu_outputs`.
    pub(crate) gpu_out_len: usize,
    /// Raw mutable pointer to `SceneTree::nodes`.
    pub(crate) tree_nodes_ptr: *mut SceneNode,
    /// Length of `SceneTree::nodes`.
    pub(crate) tree_nodes_len: usize,
    /// Raw mutable pointer to `SceneTree::meta`.
    pub(crate) tree_meta_ptr: *mut NodeMeta,
    /// Length of `SceneTree::meta`.
    pub(crate) tree_meta_len: usize,
    /// Raw mutable pointer to `SceneTree::subtree_bounds`.
    pub(crate) tree_sub_bounds_ptr: *mut Rect,
    /// Raw mutable pointer to `SceneTree::subtree_bounds_gen`.
    pub(crate) tree_sub_gen_ptr: *mut u32,
    /// Guaranteed length of `SceneTree::subtree_bounds`.
    pub(crate) tree_sub_len: usize,
    /// Disjoint per-slot `SplitLayoutCache` writer view.
    pub(crate) cache_view: DisjointSplitCacheView,
}
