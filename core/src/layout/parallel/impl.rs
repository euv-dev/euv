use super::*;

/// Per-lane scratch initialization and SIMD text measurement helpers for `WorkerLayoutScratch`.
impl WorkerLayoutScratch {
    /// Resets per-pass counters and clears transient traversal stacks while retaining heap capacity and L1 text cache.
    pub(crate) fn begin_pass(&mut self) {
        let Self {
            flow_scratch,
            abs_scratch,
            flex_items_scratch,
            flex_lines_scratch,
            translate_arena_scratch,
            translate_bfs_scratch,
            nodes_computed,
            nodes_changed,
            simd_translations,
            simd_text_measures,
            ..
        } = self;
        flow_scratch.clear();
        abs_scratch.clear();
        flex_items_scratch.clear();
        flex_lines_scratch.clear();
        translate_arena_scratch.clear();
        translate_bfs_scratch.clear();
        *nodes_computed = 0;
        *nodes_changed = 0;
        *simd_translations = 0;
        *simd_text_measures = 0;
    }

    /// Measures `text` with `text_style` using SIMD ASCII fast-path or `DeterministicTextMeasurer` backed by thread-local `TextSizeCache` and precomputed 128-bit text hash.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text payload.
    /// - `(u64, u64)` - Precomputed 128-bit `(hash_a, hash_b)` identity from `SceneLayoutSoa::text_hashes`.
    /// - `bool` - `true` when `text` contains only ASCII bytes.
    /// - `TextStyle` - Active typography style.
    /// - `Option<f32>` - Optional maximum wrapping width in logical pixels.
    ///
    /// # Returns
    ///
    /// - `TextSizeMeasurement` - Measured bounding size and wrap-invariance metadata.
    pub(crate) fn measure_text_cached(
        &mut self,
        text: &str,
        text_hash: (u64, u64),
        is_ascii: bool,
        text_style: TextStyle,
        max_width: Option<f32>,
    ) -> TextSizeMeasurement {
        let (hash_a, hash_b): (u64, u64) = text_hash;
        let Self {
            text_size_cache,
            simd_text_measures,
            ..
        } = self;
        let mut used_simd: bool = false;
        let measured: TextSizeMeasurement = text_size_cache.get_or_measure_hashed(
            text,
            (hash_a, hash_b, text.len() as u32),
            text_style,
            max_width,
            |sample_text: &str, sample_style: TextStyle, width_limit: Option<f32>| -> Size {
                let (measured_size, hit_simd): (Size, bool) =
                    measure_text_simd_or_fallback(sample_text, is_ascii, sample_style, width_limit);
                if hit_simd {
                    used_simd = true;
                }
                measured_size
            },
        );
        if used_simd {
            *simd_text_measures = simd_text_measures.saturating_add(1);
        }
        measured
    }
}

/// Thread-safe lane-exclusive scratch bank (`Sync` invariant: each lane is accessed solely by its unique `EngineWorkerPool` lane ID).
unsafe impl Sync for WorkerScratchBank {}

/// Default bank starting empty and growing lazily on the first parallel layout pass to avoid cold-start `TextSizeCache` overhead.
impl Default for WorkerScratchBank {
    /// Creates an empty `WorkerScratchBank` that allocates scratch lanes on demand.
    ///
    /// # Returns
    ///
    /// - `Self` - Lazily initialized scratch bank.
    fn default() -> Self {
        Self { lanes: Vec::new() }
    }
}

/// Deep clone producing independent scratch lanes for cloned `LayoutEngine` instances.
impl Clone for WorkerScratchBank {
    /// Clones this scratch bank into fresh unaliased per-lane scratch buffers.
    ///
    /// # Returns
    ///
    /// - `Self` - Fresh cloned scratch bank.
    fn clone(&self) -> Self {
        Self::default()
    }
}

/// Lane lookup and counter aggregation for `WorkerScratchBank`.
impl WorkerScratchBank {
    /// Ensures at least `needed_lanes` lane-exclusive scratch buffers exist and resets transient stacks and counters prior to a layout pass.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of active worker lanes required for this pass (clamped to `1..=PARALLEL_SCRATCH_LANES`).
    pub(crate) fn begin_pass(&mut self, needed_lanes: usize) {
        let Self { lanes } = self;
        let target: usize = needed_lanes.clamp(1, PARALLEL_SCRATCH_LANES);
        if lanes.len() < target {
            lanes.reserve(target - lanes.len());
            while lanes.len() < target {
                lanes.push(UnsafeCell::new(WorkerLayoutScratch::default()));
            }
        }
        for lane_cell in lanes.iter_mut() {
            lane_cell.get_mut().begin_pass();
        }
    }

    /// Returns a raw mutable pointer to `lane_index`'s exclusive `WorkerLayoutScratch`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Unique active lane index (`0` = caller, `1..=worker_count` = worker thread).
    ///
    /// # Returns
    ///
    /// - `*mut WorkerLayoutScratch`: Raw exclusive lane scratch pointer.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) fn lane_ptr(&self, lane_index: usize) -> *mut WorkerLayoutScratch {
        let Self { lanes } = self;
        let clamped: usize = lane_index.min(lanes.len().saturating_sub(1));
        lanes[clamped].get()
    }

    /// Aggregates `(nodes_computed, nodes_changed, simd_translations, simd_text_measures)` across all lanes.
    ///
    /// # Returns
    ///
    /// - `(usize, usize, usize, usize)` - Summed per-pass metrics across all worker lanes.
    pub(crate) fn aggregate_metrics(&mut self) -> (usize, usize, usize, usize) {
        let Self { lanes } = self;
        let mut computed_total: usize = 0;
        let mut changed_total: usize = 0;
        let mut simd_trans_total: usize = 0;
        let mut simd_text_total: usize = 0;
        for lane_cell in lanes.iter_mut() {
            let lane: &WorkerLayoutScratch = lane_cell.get_mut();
            computed_total = computed_total.saturating_add(lane.nodes_computed);
            changed_total = changed_total.saturating_add(lane.nodes_changed);
            simd_trans_total = simd_trans_total.saturating_add(lane.simd_translations);
            simd_text_total = simd_text_total.saturating_add(lane.simd_text_measures);
        }
        (
            computed_total,
            changed_total,
            simd_trans_total,
            simd_text_total,
        )
    }
}

/// Arena sizing and preparation helpers for `ParallelOutputArena`.
impl ParallelOutputArena {
    /// Ensures output vectors cover `soa.layout_boxes.len()` and advances `pass_epoch` in O(1) without per-pass zeroing.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Synced layout SoA holding arena slot length.
    pub(crate) fn prepare_from_soa(&mut self, soa: &SceneLayoutSoa) {
        let arena_len: usize = soa.get_layout_boxes().len();
        let Self {
            boxes,
            constraints,
            subtree_bounds,
            results,
            active_len,
            pass_epoch,
        } = self;
        *active_len = arena_len;
        let next_epoch: u32 = pass_epoch.wrapping_add(1);
        if next_epoch == 0 {
            *pass_epoch = 1;
            for slot in results.iter_mut() {
                slot.written_epoch = 0;
            }
        } else {
            *pass_epoch = next_epoch;
        }
        if boxes.len() < arena_len {
            boxes.resize(arena_len, LayoutBox::default());
        }
        if constraints.len() < arena_len {
            constraints.resize(arena_len, None);
        }
        if subtree_bounds.len() < arena_len {
            subtree_bounds.resize(arena_len, Rect::default());
        }
        if results.len() < arena_len {
            results.resize(arena_len, ParallelNodeResult::default());
        }
    }

    /// Builds a raw disjoint-index output view covering all active arena slots for this pass.
    ///
    /// # Returns
    ///
    /// - `DisjointOutputView` - Raw disjoint output view valid for the active parallel wave.
    pub(crate) fn as_disjoint_view(&mut self) -> DisjointOutputView {
        let Self {
            boxes,
            constraints,
            subtree_bounds,
            results,
            active_len,
            pass_epoch,
        } = self;
        DisjointOutputView {
            boxes_ptr: boxes.as_mut_ptr(),
            constraints_ptr: constraints.as_mut_ptr(),
            subtree_bounds_ptr: subtree_bounds.as_mut_ptr(),
            results_ptr: results.as_mut_ptr(),
            arena_len: *active_len,
            pass_epoch: *pass_epoch,
        }
    }
}

/// Disjoint arena writer is `Send` across parallel sibling subtree workers.
unsafe impl Send for DisjointOutputView {}

/// Disjoint arena writer is `Sync` across parallel sibling subtree workers touching disjoint arena slots.
unsafe impl Sync for DisjointOutputView {}

/// Disjoint commit writer is `Send` across parallel BFS writeback chunks.
#[cfg(not(target_arch = "wasm32"))]
unsafe impl Send for DisjointTreeCommitView {}

/// Disjoint commit writer is `Sync` across parallel BFS writeback chunks touching bijective arena slots.
#[cfg(not(target_arch = "wasm32"))]
unsafe impl Sync for DisjointTreeCommitView {}

/// Disjoint per-node read/write helpers for `DisjointOutputView`.
impl DisjointOutputView {
    /// Reads the current `LayoutBox` at `arena_index`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target arena slot index.
    ///
    /// # Returns
    ///
    /// - `LayoutBox` - Current layout box value.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn read_box(&self, arena_index: usize) -> LayoutBox {
        let Self {
            boxes_ptr,
            arena_len,
            ..
        } = self;
        if arena_index >= *arena_len {
            return LayoutBox::default();
        }
        // SAFETY: Caller guarantees `arena_index` belongs solely to this worker's subtree.
        unsafe { *boxes_ptr.add(arena_index) }
    }

    /// Writes `next_box` into `arena_index`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target arena slot index.
    /// - `LayoutBox` - Updated layout box.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn write_box(&self, arena_index: usize, next_box: LayoutBox) {
        let Self {
            boxes_ptr,
            arena_len,
            ..
        } = self;
        if arena_index < *arena_len {
            // SAFETY: Caller guarantees exclusive access to `arena_index`.
            unsafe {
                *boxes_ptr.add(arena_index) = next_box;
            }
        }
    }

    /// Writes `space` into `constraints[arena_index]`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target arena slot index.
    /// - `AvailableSpace` - Committed constraint space.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn write_constraint(&self, arena_index: usize, space: AvailableSpace) {
        let Self {
            constraints_ptr,
            arena_len,
            ..
        } = self;
        if arena_index < *arena_len {
            // SAFETY: Caller guarantees exclusive access to `arena_index`.
            unsafe {
                *constraints_ptr.add(arena_index) = Some(space);
            }
        }
    }

    /// Reads `constraints[arena_index]`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target arena slot index.
    ///
    /// # Returns
    ///
    /// - `Option<AvailableSpace>` - Stored constraint space if written.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn read_constraint(&self, arena_index: usize) -> Option<AvailableSpace> {
        let Self {
            constraints_ptr,
            arena_len,
            ..
        } = self;
        if arena_index >= *arena_len {
            return None;
        }
        // SAFETY: Caller guarantees exclusive access to `arena_index`.
        unsafe { *constraints_ptr.add(arena_index) }
    }

    /// Reads `subtree_bounds[arena_index]`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target arena slot index.
    ///
    /// # Returns
    ///
    /// - `Rect` - Conservative subtree bounding box.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn read_subtree_bounds(&self, arena_index: usize) -> Rect {
        let Self {
            subtree_bounds_ptr,
            arena_len,
            ..
        } = self;
        if arena_index >= *arena_len {
            return Rect::default();
        }
        // SAFETY: Caller guarantees exclusive access to `arena_index`.
        unsafe { *subtree_bounds_ptr.add(arena_index) }
    }

    /// Writes `bounds` into `subtree_bounds[arena_index]`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target arena slot index.
    /// - `Rect` - Updated conservative subtree bounding box.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn write_subtree_bounds(&self, arena_index: usize, bounds: Rect) {
        let Self {
            subtree_bounds_ptr,
            arena_len,
            ..
        } = self;
        if arena_index < *arena_len {
            // SAFETY: Caller guarantees exclusive access to `arena_index`.
            unsafe {
                *subtree_bounds_ptr.add(arena_index) = bounds;
            }
        }
    }

    /// Reads `results[arena_index]`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target arena slot index.
    ///
    /// # Returns
    ///
    /// - `ParallelNodeResult` - Stored final node metadata.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn read_result(&self, arena_index: usize) -> ParallelNodeResult {
        let Self {
            results_ptr,
            arena_len,
            ..
        } = self;
        if arena_index >= *arena_len {
            return ParallelNodeResult::default();
        }
        // SAFETY: Caller guarantees exclusive access to `arena_index`.
        unsafe { *results_ptr.add(arena_index) }
    }

    /// Writes `result` into `results[arena_index]`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Target arena slot index.
    /// - `ParallelNodeResult` - Updated node metadata.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn write_result(&self, arena_index: usize, result: ParallelNodeResult) {
        let Self {
            results_ptr,
            arena_len,
            ..
        } = self;
        if arena_index < *arena_len {
            // SAFETY: Caller guarantees exclusive access to `arena_index`.
            unsafe {
                *results_ptr.add(arena_index) = result;
            }
        }
    }
}

/// Disjoint outcome view is `Send` across parallel workers writing unique task indices.
#[cfg(not(target_arch = "wasm32"))]
unsafe impl Send for DisjointOutcomeView {}

/// Disjoint outcome view is `Sync` across parallel workers writing unique task indices.
#[cfg(not(target_arch = "wasm32"))]
unsafe impl Sync for DisjointOutcomeView {}

/// Unique-index task outcome store helper for `DisjointOutcomeView`.
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`DisjointOutcomeView`].
impl DisjointOutcomeView {
    /// Stores `outcome` at unique stolen slot `task_index`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Unique task index claimed via atomic work-stealing.
    /// - `ParallelChildOutcome` - Computed size, dependency mask, and invariant width.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    pub(crate) unsafe fn write_outcome(&self, task_index: usize, outcome: ParallelChildOutcome) {
        let Self {
            outcomes_ptr,
            outcomes_len,
        } = self;
        if task_index < *outcomes_len {
            // SAFETY: Every task index is claimed at most once via atomic `fetch_add(1)`.
            unsafe {
                *outcomes_ptr.add(task_index) = outcome;
            }
        }
    }
}

/// Default empty `ParallelLayoutSolver` with pre-allocated lane scratch banks.
impl Default for ParallelLayoutSolver {
    /// Creates an initialized `ParallelLayoutSolver` ready for zero-allocation parallel layout waves.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized parallel layout solver.
    fn default() -> Self {
        Self {
            scratch_bank: WorkerScratchBank::default(),
            output_arena: ParallelOutputArena::default(),
            #[cfg(not(target_arch = "wasm32"))]
            child_tasks: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            child_outcomes: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            dispatch_flow_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            dispatch_abs_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            stretched_records_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            shift_tasks_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_ordered_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_records_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_meta_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_lines_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            placement_meta_scratch: Vec::new(),
            validated_commit_sig: None,
            last_stats: ParallelLayoutStats::default(),
        }
    }
}

/// Clone implementation creating fresh independent lane scratch buffers while copying cached diagnostics.
impl Clone for ParallelLayoutSolver {
    /// Clones this parallel layout solver with fresh independent worker lanes.
    ///
    /// # Returns
    ///
    /// - `Self` - Cloned solver instance.
    fn clone(&self) -> Self {
        let Self {
            output_arena,
            last_stats,
            ..
        } = self;
        Self {
            scratch_bank: WorkerScratchBank::default(),
            output_arena: output_arena.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            child_tasks: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            child_outcomes: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            dispatch_flow_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            dispatch_abs_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            stretched_records_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            shift_tasks_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_ordered_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_records_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_meta_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_lines_scratch: Vec::new(),
            #[cfg(not(target_arch = "wasm32"))]
            placement_meta_scratch: Vec::new(),
            validated_commit_sig: None,
            last_stats: *last_stats,
        }
    }
}

/// Lock-free parallel dirty-subtree Flexbox, Grid, Block, and Positioned layout solver on `SceneLayoutSoa`.
impl ParallelLayoutSolver {
    /// Returns diagnostics recorded by the most recent parallel layout pass.
    ///
    /// # Returns
    ///
    /// - `ParallelLayoutStats` - Parallel dispatch counts, SIMD counts, and computed node totals.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    pub fn last_stats(&self) -> ParallelLayoutStats {
        let Self { last_stats, .. } = self;
        *last_stats
    }

    /// Executes full layout over `soa` within `viewport`, forking wide subtrees onto `EngineWorkerPool`, and writes back to `tree` and `split_cache`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene tree receiving computed `LayoutBox`es and cleared dirty masks.
    /// - `&mut SceneLayoutSoa` - Synced `Send + Sync` layout SoA mirror updated with outputs.
    /// - `&mut SplitLayoutCache` - Split cache kept synchronized for O(1) hit-testing and subsequent sparse passes.
    /// - `Size` - Logical root viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `LayoutStats` - Standard layout pass telemetry matching serial `LayoutEngine::compute`.
    pub(crate) fn compute_synced(
        &mut self,
        tree: &mut SceneTree,
        soa: &mut SceneLayoutSoa,
        split_cache: &mut SplitLayoutCache,
        viewport: Size,
    ) -> LayoutStats {
        let _: SoaSyncMode = soa.sync_from_tree_with_gpu(tree, false);
        if soa.get_topology().node_count() == 0 {
            return LayoutStats::default();
        }
        let Self {
            scratch_bank,
            output_arena,
            #[cfg(not(target_arch = "wasm32"))]
            child_tasks,
            #[cfg(not(target_arch = "wasm32"))]
            child_outcomes,
            #[cfg(not(target_arch = "wasm32"))]
            dispatch_flow_scratch,
            #[cfg(not(target_arch = "wasm32"))]
            dispatch_abs_scratch,
            #[cfg(not(target_arch = "wasm32"))]
            stretched_records_scratch,
            #[cfg(not(target_arch = "wasm32"))]
            shift_tasks_scratch,
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_ordered_scratch,
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_records_scratch,
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_meta_scratch,
            #[cfg(not(target_arch = "wasm32"))]
            two_pass_lines_scratch,
            #[cfg(not(target_arch = "wasm32"))]
            placement_meta_scratch,
            validated_commit_sig,
            last_stats,
        } = self;
        #[cfg(not(target_arch = "wasm32"))]
        let pool: &EngineWorkerPool = global_engine_worker_pool();
        #[cfg(not(target_arch = "wasm32"))]
        let available_threads: usize = pool.total_threads();
        #[cfg(target_arch = "wasm32")]
        let available_threads: usize = 1;
        scratch_bank.begin_pass(available_threads);
        output_arena.prepare_from_soa(soa);
        #[cfg(not(target_arch = "wasm32"))]
        {
            child_tasks.clear();
            child_outcomes.clear();
            dispatch_flow_scratch.clear();
            dispatch_abs_scratch.clear();
            stretched_records_scratch.clear();
            shift_tasks_scratch.clear();
            two_pass_ordered_scratch.clear();
            two_pass_records_scratch.clear();
            two_pass_meta_scratch.clear();
            two_pass_lines_scratch.clear();
            placement_meta_scratch.clear();
        }
        let output_view: DisjointOutputView = output_arena.as_disjoint_view();
        #[cfg(not(target_arch = "wasm32"))]
        let mut dispatched_tasks: usize = 0;
        #[cfg(target_arch = "wasm32")]
        let dispatched_tasks: usize = 0;
        let root_space: AvailableSpace = AvailableSpace::root(viewport);
        #[cfg(not(target_arch = "wasm32"))]
        let _: (Size, u8, f32) = {
            let mut fork_ctx: ParallelForkContext<'_> = ParallelForkContext {
                soa,
                output_view,
                scratch_bank,
                pool,
                child_tasks,
                child_outcomes,
                dispatch_flow_scratch,
                dispatch_abs_scratch,
                stretched_records_scratch,
                shift_tasks_scratch,
                two_pass_ordered_scratch,
                two_pass_records_scratch,
                two_pass_meta_scratch,
                two_pass_lines_scratch,
                placement_meta_scratch,
                dispatched_tasks: &mut dispatched_tasks,
            };
            Self::solve_node_dispatch(&mut fork_ctx, 0, root_space, LayoutRunMode::PerformLayout)
        };
        #[cfg(target_arch = "wasm32")]
        let _: (Size, u8, f32) = {
            // SAFETY: Single-threaded lane `0` owns scratch lane `0` exclusively.
            let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
            Self::solve_node_serial(
                soa,
                output_view,
                lane_zero,
                0,
                root_space,
                LayoutRunMode::PerformLayout,
            )
        };
        let (nodes_computed, nodes_changed, simd_translations, simd_text_measures): (
            usize,
            usize,
            usize,
            usize,
        ) = scratch_bank.aggregate_metrics();
        Self::commit_arena_to_tree_with_sig(
            tree,
            soa,
            output_arena,
            split_cache,
            validated_commit_sig,
        );
        *last_stats = ParallelLayoutStats::new(
            dispatched_tasks > 0,
            dispatched_tasks,
            available_threads,
            simd_translations,
            simd_text_measures,
            nodes_computed,
            nodes_changed,
        );
        let mut layout_stats: LayoutStats = LayoutStats::new(nodes_computed, 0);
        let _: &mut LayoutStats = layout_stats.set_nodes_changed(nodes_changed);
        layout_stats
    }

    /// Commits computed `ParallelOutputArena` geometry back into `SceneTree`, `SceneLayoutSoa`, and `SplitLayoutCache`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene tree to update.
    /// - `&mut SceneLayoutSoa` - SoA snapshot whose `layout_boxes` and `dirty_masks` are kept aligned.
    /// - `&ParallelOutputArena` - Computed layout outputs from the parallel pass.
    /// - `&mut SplitLayoutCache` - Split cache updated for subsequent sparse passes and O(1) hit-testing.
    #[cfg(test)]
    pub(crate) fn commit_arena_to_tree(
        tree: &mut SceneTree,
        soa: &mut SceneLayoutSoa,
        arena: &ParallelOutputArena,
        split_cache: &mut SplitLayoutCache,
    ) {
        let mut sig: Option<(u64, usize, usize)> = None;
        Self::commit_arena_to_tree_with_sig(tree, soa, arena, split_cache, &mut sig);
    }

    /// Commits computed `ParallelOutputArena` geometry using a cached bijection validation signature across unchanged topology revisions.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Retained scene receiving layout bounds.
    /// - `&mut SceneLayoutSoa` - Dense layout snapshot to synchronize.
    /// - `&ParallelOutputArena` - Completed layout outputs.
    /// - `&mut SplitLayoutCache` - Caches updated by this commit.
    /// - `&mut Option<(u64, usize, usize)>` - Last validated topology signature.
    fn commit_arena_to_tree_with_sig(
        tree: &mut SceneTree,
        soa: &mut SceneLayoutSoa,
        arena: &ParallelOutputArena,
        split_cache: &mut SplitLayoutCache,
        validated_commit_sig: &mut Option<(u64, usize, usize)>,
    ) {
        let SceneLayoutSoa {
            topology,
            node_ids,
            node_kinds,
            layout_styles,
            layout_boxes,
            dirty_masks,
            gpu_outputs,
            ..
        } = soa;
        let bfs_to_arena: &[u32] = topology.get_bfs_to_arena().as_slice();
        let child_counts: &[u32] = topology.get_child_count().as_slice();
        let arena_len: usize = arena.active_len;
        let pass_epoch: u32 = arena.pass_epoch;
        let valid_bfs_len: usize = bfs_to_arena.len().min(child_counts.len());
        let valid_slot_cap: usize = arena_len
            .min(layout_boxes.len())
            .min(dirty_masks.len())
            .min(tree.get_nodes().len())
            .min(tree.get_meta().len())
            .min(tree.subtree_bounds.len().max(arena_len))
            .min(tree.subtree_bounds_gen.len().max(arena_len))
            .min(node_ids.len())
            .min(arena.boxes.len())
            .min(arena.constraints.len())
            .min(arena.subtree_bounds.len())
            .min(arena.results.len());
        if valid_slot_cap == 0 || valid_bfs_len == 0 {
            return;
        }
        let commit_sig: (u64, usize, usize) = (
            topology.get_topology_revision(),
            valid_bfs_len,
            valid_slot_cap,
        );
        if *validated_commit_sig != Some(commit_sig) {
            if validate_parallel_commit_map(
                bfs_to_arena,
                topology.get_arena_to_bfs().as_slice(),
                valid_bfs_len,
                valid_slot_cap,
            )
            .is_err()
            {
                *validated_commit_sig = None;
                return;
            }
            *validated_commit_sig = Some(commit_sig);
        }
        if gpu_outputs.len() != bfs_to_arena.len() {
            gpu_outputs.resize(bfs_to_arena.len(), GpuLayoutNodeOutput::default());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let pool: &EngineWorkerPool = global_engine_worker_pool();
            if pool.worker_count() > 0 && bfs_to_arena.len() >= 1_024 {
                let cache_view: DisjointSplitCacheView =
                    split_cache.as_disjoint_commit_view(arena_len);
                let (tree_sub_bounds_ptr, tree_sub_gen_ptr, _): (*mut Rect, *mut u32, usize) =
                    tree.prepare_parallel_subtree_bounds(arena_len);
                let tree_nodes_ptr: *mut SceneNode = tree.get_mut_nodes().as_mut_ptr();
                let tree_meta_ptr: *mut NodeMeta = tree.get_mut_meta().as_mut_ptr();
                let commit_view: DisjointTreeCommitView = DisjointTreeCommitView {
                    soa_boxes_ptr: layout_boxes.as_mut_ptr(),
                    soa_dirty_ptr: dirty_masks.as_mut_ptr(),
                    gpu_out_ptr: gpu_outputs.as_mut_ptr(),
                    tree_nodes_ptr,
                    tree_meta_ptr,
                    tree_sub_bounds_ptr,
                    tree_sub_gen_ptr,
                    cache_view,
                };
                let any_hidden_sub: AtomicBool = AtomicBool::new(false);
                let node_ids_slice: &[NodeId] = node_ids.as_slice();
                let total_threads: usize = pool.total_threads().max(1);
                let grain: usize = (valid_bfs_len / (total_threads * 4)).max(128);
                pool.parallel_for_chunks(
                    valid_bfs_len,
                    grain,
                    |start: usize, end: usize, _: usize| {
                        let view: DisjointTreeCommitView = commit_view;
                        let mut local_hidden_sub: bool = false;
                        for offset in 0..(end - start) {
                            let bfs_idx: usize = start + offset;
                            let slot_idx: usize = bfs_to_arena[bfs_idx] as usize;
                            let node_res: ParallelNodeResult = arena.results[slot_idx];
                            // SAFETY: Validation above guarantees a unique `slot_idx < valid_slot_cap` for every committed BFS entry.
                            unsafe {
                                if node_res.written_epoch != pass_epoch {
                                    let prev_box: LayoutBox = *view.soa_boxes_ptr.add(slot_idx);
                                    let bounds: Rect = prev_box.get_bounds();
                                    let content_bounds: Rect = prev_box.get_content_bounds();
                                    *view.gpu_out_ptr.add(bfs_idx) = GpuLayoutNodeOutput {
                                        rect: [
                                            bounds.get_x(),
                                            bounds.get_y(),
                                            bounds.get_width(),
                                            bounds.get_height(),
                                        ],
                                        content_rect: [
                                            content_bounds.get_x(),
                                            content_bounds.get_y(),
                                            content_bounds.get_width(),
                                            content_bounds.get_height(),
                                        ],
                                    };
                                    continue;
                                }
                                let out_box: LayoutBox = arena.boxes[slot_idx];
                                let out_space_opt: Option<AvailableSpace> =
                                    arena.constraints[slot_idx];
                                let out_sub_bounds: Rect = arena.subtree_bounds[slot_idx];
                                *view.soa_boxes_ptr.add(slot_idx) = out_box;
                                *view.soa_dirty_ptr.add(slot_idx) &= !DIRTY_LAYOUT_PASS_MASK;
                                let bounds: Rect = out_box.get_bounds();
                                let content_bounds: Rect = out_box.get_content_bounds();
                                *view.gpu_out_ptr.add(bfs_idx) = GpuLayoutNodeOutput {
                                    rect: [
                                        bounds.get_x(),
                                        bounds.get_y(),
                                        bounds.get_width(),
                                        bounds.get_height(),
                                    ],
                                    content_rect: [
                                        content_bounds.get_x(),
                                        content_bounds.get_y(),
                                        content_bounds.get_width(),
                                        content_bounds.get_height(),
                                    ],
                                };
                                let node: &mut SceneNode = &mut *view.tree_nodes_ptr.add(slot_idx);
                                if node_res.hidden
                                    && node.get_dirty().intersects(DIRTY_SUBTREE_LAYOUT)
                                {
                                    local_hidden_sub = true;
                                }
                                let _: &mut LayoutBox = node
                                    .get_mut_layout_box()
                                    .set_bounds(bounds)
                                    .set_content_bounds(content_bounds)
                                    .set_content_size(out_box.get_content_size());
                                let _: &mut SceneNode = node.set_last_constraint(out_space_opt);
                                node.get_mut_dirty().remove(DIRTY_LAYOUT_PASS_MASK);
                                let meta: &mut NodeMeta = &mut *view.tree_meta_ptr.add(slot_idx);
                                let next_dirty: u16 = meta.get_dirty() & !DIRTY_LAYOUT_PASS_MASK;
                                let _: &mut NodeMeta = meta.set_dirty(next_dirty);
                                let node_id: NodeId = node_ids_slice[slot_idx];
                                let slot_opt: Option<FinalLayoutSlot> =
                                    out_space_opt.map(|space: AvailableSpace| FinalLayoutSlot {
                                        space,
                                        subtree_gen: 0,
                                        size: node_res.size,
                                        bounds: node_res.natural_bounds,
                                        content_bounds: node_res.natural_content_bounds,
                                        content_size: out_box.get_content_size(),
                                        dep_flags: node_res.dep_flags,
                                        min_avail_w: node_res.min_avail_w,
                                        post_stretched: node_res.post_stretched,
                                        hidden: node_res.hidden,
                                        parent_facing_sig: node_res.parent_facing_sig,
                                    });
                                view.cache_view.commit_slot(
                                    slot_idx,
                                    node_id.get_generation(),
                                    slot_opt,
                                    out_sub_bounds,
                                    node_res.has_nonzero_z,
                                );
                                *view.tree_sub_bounds_ptr.add(slot_idx) = out_sub_bounds;
                                *view.tree_sub_gen_ptr.add(slot_idx) = node_id.get_generation();
                            }
                        }
                        if local_hidden_sub {
                            any_hidden_sub.store(true, Ordering::Relaxed);
                        }
                    },
                );
                if any_hidden_sub.load(Ordering::Relaxed) {
                    tree.set_has_stale_hidden_dirty(true);
                }
                for (bfs_idx, (&c_count_u32, _)) in child_counts
                    .iter()
                    .zip(bfs_to_arena.iter())
                    .enumerate()
                    .take(valid_bfs_len)
                {
                    if (c_count_u32 as usize) < SPATIAL_INDEX_MIN_CHILDREN {
                        continue;
                    }
                    let slot_idx: usize = bfs_to_arena[bfs_idx] as usize;
                    let node_res: ParallelNodeResult = arena.results[slot_idx];
                    if node_res.written_epoch != pass_epoch {
                        continue;
                    }
                    let node_id: NodeId = node_ids[slot_idx];
                    if node_res.hidden {
                        tree.remove_spatial_child_index(node_id);
                    } else {
                        let (c_start, c_end): (usize, usize) = topology.children_bfs_range(bfs_idx);
                        tree.rebuild_spatial_child_index_from_bfs(
                            node_id,
                            node_res.has_nonzero_z,
                            &bfs_to_arena[c_start..c_end],
                            node_ids.as_slice(),
                            layout_styles.as_slice(),
                            node_kinds.as_slice(),
                        );
                    }
                }
                tree.clear_dirty_layout_queue();
                return;
            }
        }
        split_cache.ensure_len(arena_len);
        let soa_boxes: &mut [LayoutBox] = layout_boxes.as_mut_slice();
        let soa_dirty: &mut [u16] = dirty_masks.as_mut_slice();
        let gpu_out_slice: &mut [GpuLayoutNodeOutput] = gpu_outputs.as_mut_slice();
        let mut wide_containers: [(usize, NodeId, bool, bool); 32] =
            [(0, NodeId::default(), false, false); 32];
        let mut wide_count: usize = 0;
        let mut wide_overflow: bool = false;
        for (bfs_idx, _) in bfs_to_arena.iter().enumerate().take(valid_bfs_len) {
            let slot_idx: usize = bfs_to_arena[bfs_idx] as usize;
            let node_res: ParallelNodeResult = arena.results[slot_idx];
            if node_res.written_epoch != pass_epoch {
                let prev_box: LayoutBox = soa_boxes[slot_idx];
                let bounds: Rect = prev_box.get_bounds();
                let content_bounds: Rect = prev_box.get_content_bounds();
                gpu_out_slice[bfs_idx] = GpuLayoutNodeOutput {
                    rect: [
                        bounds.get_x(),
                        bounds.get_y(),
                        bounds.get_width(),
                        bounds.get_height(),
                    ],
                    content_rect: [
                        content_bounds.get_x(),
                        content_bounds.get_y(),
                        content_bounds.get_width(),
                        content_bounds.get_height(),
                    ],
                };
                continue;
            }
            let out_box: LayoutBox = arena.boxes[slot_idx];
            let out_space_opt: Option<AvailableSpace> = arena.constraints[slot_idx];
            let out_sub_bounds: Rect = arena.subtree_bounds[slot_idx];
            soa_boxes[slot_idx] = out_box;
            soa_dirty[slot_idx] &= !DIRTY_LAYOUT_PASS_MASK;
            let bounds: Rect = out_box.get_bounds();
            let content_bounds: Rect = out_box.get_content_bounds();
            gpu_out_slice[bfs_idx] = GpuLayoutNodeOutput {
                rect: [
                    bounds.get_x(),
                    bounds.get_y(),
                    bounds.get_width(),
                    bounds.get_height(),
                ],
                content_rect: [
                    content_bounds.get_x(),
                    content_bounds.get_y(),
                    content_bounds.get_width(),
                    content_bounds.get_height(),
                ],
            };
            let node_id: NodeId = node_ids[slot_idx];
            if let Some(node) = tree.get_mut_nodes().get_mut(slot_idx) {
                let mut had_hidden_sub: bool = false;
                if node_res.hidden {
                    had_hidden_sub = node.get_dirty().intersects(DIRTY_SUBTREE_LAYOUT);
                }
                let _: &mut LayoutBox = node
                    .get_mut_layout_box()
                    .set_bounds(bounds)
                    .set_content_bounds(content_bounds)
                    .set_content_size(out_box.get_content_size());
                let _: &mut SceneNode = node.set_last_constraint(out_space_opt);
                node.get_mut_dirty().remove(DIRTY_LAYOUT_PASS_MASK);
                if had_hidden_sub {
                    tree.set_has_stale_hidden_dirty(true);
                }
            }
            if let Some(meta) = tree.get_mut_meta().get_mut(slot_idx) {
                let next_dirty: u16 = meta.get_dirty() & !DIRTY_LAYOUT_PASS_MASK;
                let _: &mut NodeMeta = meta.set_dirty(next_dirty);
            }
            let slot_opt: Option<FinalLayoutSlot> =
                out_space_opt.map(|space: AvailableSpace| FinalLayoutSlot {
                    space,
                    subtree_gen: 0,
                    size: node_res.size,
                    bounds: node_res.natural_bounds,
                    content_bounds: node_res.natural_content_bounds,
                    content_size: out_box.get_content_size(),
                    dep_flags: node_res.dep_flags,
                    min_avail_w: node_res.min_avail_w,
                    post_stretched: node_res.post_stretched,
                    hidden: node_res.hidden,
                    parent_facing_sig: node_res.parent_facing_sig,
                });
            split_cache.commit_parallel_slot(
                slot_idx,
                node_id.get_generation(),
                slot_opt,
                out_sub_bounds,
                node_res.has_nonzero_z,
            );
            tree.store_subtree_bounds(slot_idx, node_id.get_generation(), out_sub_bounds);
            let c_count: usize = child_counts.get(bfs_idx).copied().unwrap_or(0) as usize;
            if c_count >= SPATIAL_INDEX_MIN_CHILDREN {
                if wide_count < wide_containers.len() {
                    wide_containers[wide_count] =
                        (bfs_idx, node_id, node_res.hidden, node_res.has_nonzero_z);
                    wide_count += 1;
                } else {
                    wide_overflow = true;
                }
            }
        }
        if !wide_overflow {
            for &(bfs_idx, node_id, is_hidden, has_nz) in wide_containers.iter().take(wide_count) {
                if is_hidden {
                    tree.remove_spatial_child_index(node_id);
                } else {
                    let (c_start, c_end): (usize, usize) = topology.children_bfs_range(bfs_idx);
                    tree.rebuild_spatial_child_index_from_bfs(
                        node_id,
                        has_nz,
                        &bfs_to_arena[c_start..c_end],
                        node_ids.as_slice(),
                        layout_styles.as_slice(),
                        node_kinds.as_slice(),
                    );
                }
            }
        } else {
            for (bfs_idx, &arena_u32) in bfs_to_arena.iter().enumerate().take(valid_bfs_len) {
                let c_count: usize = child_counts.get(bfs_idx).copied().unwrap_or(0) as usize;
                if c_count < SPATIAL_INDEX_MIN_CHILDREN {
                    continue;
                }
                let slot_idx: usize = arena_u32 as usize;
                let node_res: ParallelNodeResult = arena.results[slot_idx];
                if node_res.written_epoch != pass_epoch {
                    continue;
                }
                let node_id: NodeId = node_ids[slot_idx];
                if node_res.hidden {
                    tree.remove_spatial_child_index(node_id);
                } else {
                    let (c_start, c_end): (usize, usize) = topology.children_bfs_range(bfs_idx);
                    tree.rebuild_spatial_child_index_from_bfs(
                        node_id,
                        node_res.has_nonzero_z,
                        &bfs_to_arena[c_start..c_end],
                        node_ids.as_slice(),
                        layout_styles.as_slice(),
                        node_kinds.as_slice(),
                    );
                }
            }
        }
        tree.clear_dirty_layout_queue();
    }

    /// Translates a laid-out subtree rooted at `root_bfs` by `(delta_x, delta_y)` using SIMD 4-lane vector shifts.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint output view covering `root_bfs`'s subtree.
    /// - `&mut WorkerLayoutScratch` - Caller or worker scratch buffers.
    /// - `u32` - Root BFS index of the subtree to shift.
    /// - `f32` - Horizontal delta in logical pixels.
    /// - `f32` - Vertical delta in logical pixels.
    fn translate_subtree_bfs(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        root_bfs: u32,
        delta_x: f32,
        delta_y: f32,
    ) {
        if delta_x == 0.0 && delta_y == 0.0 {
            return;
        }
        let topology: &FlatBfsTopology = soa.get_topology();
        let bfs_to_arena: &[u32] = topology.get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let WorkerLayoutScratch {
            translate_arena_scratch,
            translate_bfs_scratch,
            simd_translations,
            ..
        } = scratch;
        translate_arena_scratch.clear();
        translate_bfs_scratch.clear();
        translate_bfs_scratch.push(root_bfs);
        let mut is_root: bool = true;
        while let Some(cur_bfs) = translate_bfs_scratch.pop() {
            let arena_u32: u32 = bfs_to_arena[cur_bfs as usize];
            let arena_idx: usize = arena_u32 as usize;
            let style: LayoutStyle = layout_styles[arena_idx];
            if !is_root && style.get_position() == Position::Fixed {
                continue;
            }
            is_root = false;
            // SAFETY: Caller owns `root_bfs`'s entire subtree exclusively.
            let was_written: bool = unsafe {
                let mut prev_res: ParallelNodeResult = output_view.read_result(arena_idx);
                if prev_res.written_epoch == output_view.pass_epoch {
                    if let Some(mut saved_space) = output_view.read_constraint(arena_idx) {
                        let next_ox: f32 = saved_space.get_origin_x() + delta_x;
                        let next_oy: f32 = saved_space.get_origin_y() + delta_y;
                        let _: &mut AvailableSpace =
                            saved_space.set_origin_x(next_ox).set_origin_y(next_oy);
                        output_view.write_constraint(arena_idx, saved_space);
                    }
                    if style.get_display() == Display::None {
                        false
                    } else {
                        let prev_sub: Rect = output_view.read_subtree_bounds(arena_idx);
                        if prev_sub.get_width() > 0.0 || prev_sub.get_height() > 0.0 {
                            output_view.write_subtree_bounds(
                                arena_idx,
                                simd_translate_rect(prev_sub, delta_x, delta_y),
                            );
                        }
                        if !prev_res.hidden {
                            prev_res.natural_bounds =
                                simd_translate_rect(prev_res.natural_bounds, delta_x, delta_y);
                            prev_res.natural_content_bounds = simd_translate_rect(
                                prev_res.natural_content_bounds,
                                delta_x,
                                delta_y,
                            );
                            output_view.write_result(arena_idx, prev_res);
                        }
                        true
                    }
                } else {
                    false
                }
            };
            if !was_written {
                continue;
            }
            translate_arena_scratch.push(arena_u32);
            let (child_start, child_end): (usize, usize) =
                topology.children_bfs_range(cur_bfs as usize);
            for child_bfs in child_start..child_end {
                translate_bfs_scratch.push(child_bfs as u32);
            }
        }
        // SAFETY: Every slot in `translate_arena_scratch` belongs exclusively to `root_bfs`'s disjoint subtree, so raw pointer writes never alias sibling workers.
        let shifted_count: usize = unsafe {
            simd_translate_subtree_ptr_4x(
                output_view.boxes_ptr,
                output_view.arena_len,
                translate_arena_scratch.as_slice(),
                delta_x,
                delta_y,
            )
        };
        *simd_translations = simd_translations.saturating_add(shifted_count);
    }

    /// Top-level caller traversal that descends to wide dirty frontiers and forks sibling subtrees onto `EngineWorkerPool`.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context.
    /// - `u32` - Current BFS node index.
    /// - `AvailableSpace` - Incoming layout constraints and origin.
    /// - `LayoutRunMode` - `ComputeSize` probe or `PerformLayout` commit mode.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Computed border-box size, dependency mask, and invariant `min_avail_w`.
    #[cfg(not(target_arch = "wasm32"))]
    fn solve_node_dispatch(
        fork_ctx: &mut ParallelForkContext<'_>,
        bfs_index: u32,
        space: AvailableSpace,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let scratch_bank: &WorkerScratchBank = fork_ctx.scratch_bank;
        let pool: &EngineWorkerPool = fork_ctx.pool;
        let topology: &FlatBfsTopology = soa.get_topology();
        let subtree_weight: usize = topology
            .get_subtree_sizes()
            .get(bfs_index as usize)
            .copied()
            .unwrap_or(1) as usize;
        if pool.worker_count() == 0 || subtree_weight < PARALLEL_LAYOUT_MIN_SUBTREE_NODES {
            // SAFETY: Caller thread executes serially on lane `0` when below fork threshold.
            let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
            return Self::solve_node_serial(soa, output_view, lane_zero, bfs_index, space, mode);
        }
        let arena_idx: usize = topology.get_bfs_to_arena()[bfs_index as usize] as usize;
        let layout_style: LayoutStyle = soa.get_layout_styles()[arena_idx];
        if layout_style.get_display() == Display::None {
            // SAFETY: Caller thread executes `Display::None` node serially on lane `0`.
            let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
            return Self::solve_node_serial(soa, output_view, lane_zero, bfs_index, space, mode);
        }
        let kind_tag: SoaNodeKindTag = soa.get_node_kinds()[arena_idx];
        let (child_start, child_end): (usize, usize) =
            topology.children_bfs_range(bfs_index as usize);
        let child_count: usize = child_end.saturating_sub(child_start);
        if child_count == 0
            || matches!(
                kind_tag,
                SoaNodeKindTag::Text | SoaNodeKindTag::Image | SoaNodeKindTag::Input
            )
        {
            // SAFETY: Leaf node executes directly on lane `0`.
            let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
            return Self::solve_node_serial(soa, output_view, lane_zero, bfs_index, space, mode);
        }
        let constraints: ResolvedNodeConstraints =
            Self::resolve_container_constraints(soa, arena_idx, layout_style, space);
        let node_overflow: Overflow = layout_style.get_overflow();
        let node_flex_grow: f32 = layout_style.get_flex_grow();
        let width_independent: bool = constraints.explicit_w.is_some()
            || (constraints.stretched_w
                && constraints.resolved_w.is_some()
                && (node_overflow != Overflow::Visible || node_flex_grow > 0.0));
        if mode == LayoutRunMode::ComputeSize
            && width_independent
            && constraints.resolved_h.is_some()
        {
            // SAFETY: Caller thread increments lane `0` counter before returning.
            let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
            lane_zero.nodes_computed = lane_zero.nodes_computed.saturating_add(1);
            let final_w: f32 = constraints
                .resolved_w
                .unwrap_or(0.0)
                .clamp(constraints.min_w, constraints.max_w)
                .max(0.0);
            let final_h: f32 = constraints
                .resolved_h
                .unwrap_or(0.0)
                .clamp(constraints.min_h, constraints.max_h)
                .max(0.0);
            return (Size::new(final_w, final_h), constraints.own_deps, 0.0);
        }
        let min_inner_size: Size = Size::new(
            (constraints.min_w - constraints.chrome_h).max(0.0),
            (constraints.min_h - constraints.chrome_v).max(0.0),
        );
        let frame: ContainerFrame = ContainerFrame::new(
            layout_style,
            Size::new(constraints.inner_avail_w, constraints.inner_avail_h),
            space.get_viewport(),
            Point::new(constraints.content_origin_x, constraints.content_origin_y),
            constraints.resolved_w.is_some(),
            constraints.resolved_h.is_some(),
            min_inner_size,
        );
        let (content_size, child_deps, child_min_aw): (Size, u8, f32) =
            Self::solve_children_dispatch(fork_ctx, (child_start, child_end), frame, mode);
        // SAFETY: All parallel workers joined before caller writes this container's final box.
        let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
        lane_zero.nodes_computed = lane_zero.nodes_computed.saturating_add(1);
        Self::finalize_node_box(
            soa,
            output_view,
            lane_zero,
            (layout_style, space, mode, arena_idx),
            constraints,
            (content_size, child_deps, child_min_aw),
            Some((child_start, child_end)),
        )
    }

    /// Dispatches children of a container, forking Grid or Flex waves across `EngineWorkerPool` when above thresholds.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context.
    /// - `(usize, usize)` - Contiguous direct-child BFS range `(child_start, child_end)`.
    /// - `ContainerFrame` - Parent container constraints and origin.
    /// - `LayoutRunMode` - Active run mode (`ComputeSize` vs `PerformLayout`).
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Aggregate flow content size, dependency mask, and invariant `min_avail_w`.
    #[cfg(not(target_arch = "wasm32"))]
    fn solve_children_dispatch(
        fork_ctx: &mut ParallelForkContext<'_>,
        child_range: (usize, usize),
        frame: ContainerFrame,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        let (child_start, child_end): (usize, usize) = child_range;
        let child_count: usize = child_end.saturating_sub(child_start);
        if child_count == 0 {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let scratch_bank: &WorkerScratchBank = fork_ctx.scratch_bank;
        let topology: &FlatBfsTopology = soa.get_topology();
        let bfs_to_arena: &[u32] = topology.get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let node_kinds: &[SoaNodeKindTag] = soa.get_node_kinds().as_slice();
        let text_styles: &[TextStyle] = soa.get_text_styles().as_slice();
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let flex_dir_opt: Option<FlexDirection> = match parent_layout.get_display() {
            Display::Grid => None,
            Display::Block => Some(FlexDirection::Column),
            Display::Flex | Display::None => Some(parent_layout.effective_flex_direction()),
        };
        let is_row_dir: bool = matches!(
            flex_dir_opt,
            Some(FlexDirection::Row | FlexDirection::RowReverse)
        );
        let is_reverse_dir: bool = matches!(
            flex_dir_opt,
            Some(FlexDirection::RowReverse | FlexDirection::ColumnReverse)
        );
        let parent_align: AlignItems = parent_layout.get_align_items();
        let parent_height_auto: bool = matches!(
            parent_layout.get_height(),
            Length::Auto | Length::FitContent
        );
        let parent_bounded_main: bool = if is_row_dir {
            frame.get_definite_width() || parent_layout.get_max_width() != Length::Auto
        } else {
            frame.get_definite_height() || parent_layout.get_max_height() != Length::Auto
        };
        let mut single_pass_ok: bool = flex_dir_opt.is_some()
            && parent_layout.get_flex_wrap() != FlexWrap::Wrap
            && !is_reverse_dir
            && parent_layout.get_justify_content() == JustifyContent::Start;
        let mut shrinkable_flow_children: usize = 0;
        let flow_start: usize = fork_ctx.dispatch_flow_scratch.len();
        fork_ctx.dispatch_flow_scratch.reserve(child_count);
        let abs_start: usize = fork_ctx.dispatch_abs_scratch.len();
        let mut flow_subtree_nodes: usize = 0;
        for (cur_bfs, &arena_u32) in bfs_to_arena
            .iter()
            .enumerate()
            .take(child_end)
            .skip(child_start)
        {
            let arena_idx: usize = arena_u32 as usize;
            let child_layout: LayoutStyle = layout_styles[arena_idx];
            if child_layout.get_display() == Display::None {
                if mode == LayoutRunMode::PerformLayout {
                    // SAFETY: Caller thread handles hidden child serially on lane `0`.
                    let lane_zero: &mut WorkerLayoutScratch =
                        unsafe { &mut *scratch_bank.lane_ptr(0) };
                    let _: (Size, u8, f32) = Self::solve_node_serial(
                        soa,
                        output_view,
                        lane_zero,
                        cur_bfs as u32,
                        AvailableSpace::new(0.0, 0.0, viewport, 0.0, 0.0),
                        LayoutRunMode::PerformLayout,
                    );
                }
                continue;
            }
            match child_layout.get_position() {
                Position::Relative | Position::Sticky => {
                    if single_pass_ok {
                        if parent_bounded_main && child_layout.get_flex_shrink() > 0.0 {
                            let can_shrink_child: bool = if is_row_dir {
                                child_layout.get_min_width() != Length::Auto
                                    || child_layout.get_overflow() != Overflow::Visible
                                    || node_kinds[arena_idx] != SoaNodeKindTag::Text
                                    || text_styles[arena_idx].get_overflow() != TextOverflow::Clip
                            } else {
                                child_layout.get_min_height() != Length::Auto
                                    || child_layout.get_overflow() != Overflow::Visible
                            };
                            if can_shrink_child {
                                shrinkable_flow_children =
                                    shrinkable_flow_children.saturating_add(1);
                            }
                        }
                        if child_layout.get_flex_grow() > 0.0
                            || child_layout.get_flex_basis() != Length::Auto
                        {
                            single_pass_ok = false;
                        } else {
                            let align: AlignItems =
                                resolve_align_self(child_layout.get_align_self(), parent_align);
                            let non_start_align: bool = matches!(
                                align,
                                AlignItems::Center | AlignItems::End | AlignItems::Baseline
                            );
                            let auto_row_stretch: bool = align == AlignItems::Stretch
                                && is_row_dir
                                && child_layout.get_height() == Length::Auto
                                && (parent_height_auto
                                    || frame.get_min_inner_size().get_height() > 0.0);
                            if non_start_align || auto_row_stretch {
                                single_pass_ok = false;
                            }
                        }
                    }
                    fork_ctx.dispatch_flow_scratch.push(cur_bfs as u32);
                    let child_weight: usize = topology
                        .get_subtree_sizes()
                        .get(cur_bfs)
                        .copied()
                        .unwrap_or(1) as usize;
                    flow_subtree_nodes = flow_subtree_nodes.saturating_add(child_weight);
                }
                Position::Absolute | Position::Fixed => {
                    if mode == LayoutRunMode::PerformLayout {
                        fork_ctx.dispatch_abs_scratch.push(cur_bfs as u32);
                    }
                }
            }
        }
        let flow_end: usize = fork_ctx.dispatch_flow_scratch.len();
        let abs_end: usize = fork_ctx.dispatch_abs_scratch.len();
        let flow_count: usize = flow_end.saturating_sub(flow_start);
        if single_pass_ok && shrinkable_flow_children > 0 && (!is_row_dir || flow_count >= 2) {
            single_pass_ok = false;
        }
        let can_fork_here: bool = flow_count >= PARALLEL_LAYOUT_MIN_CHILDREN
            && flow_subtree_nodes >= PARALLEL_LAYOUT_MIN_SUBTREE_NODES;
        let flow_result: (Size, u8, f32) = if let Some(flex_dir) = flex_dir_opt {
            if single_pass_ok && can_fork_here {
                Self::solve_flex_single_pass_parallel(
                    fork_ctx,
                    (flow_start, flow_end),
                    frame,
                    flex_dir,
                    mode,
                )
            } else if single_pass_ok {
                Self::solve_flex_single_pass_recurse(
                    fork_ctx,
                    (flow_start, flow_end),
                    frame,
                    flex_dir,
                    mode,
                )
            } else {
                Self::solve_flex_two_pass_dispatch(
                    fork_ctx,
                    (flow_start, flow_end),
                    frame,
                    flex_dir,
                    mode,
                    can_fork_here,
                )
            }
        } else if can_fork_here {
            Self::solve_grid_parallel(fork_ctx, (flow_start, flow_end), frame, mode)
        } else {
            Self::solve_grid_recurse(fork_ctx, (flow_start, flow_end), frame, mode)
        };
        fork_ctx.dispatch_flow_scratch.truncate(flow_start);
        if mode == LayoutRunMode::PerformLayout && abs_end > abs_start {
            // SAFETY: Caller thread finishes absolute overlays serially on lane `0` after all workers join.
            let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
            for &abs_bfs in &fork_ctx.dispatch_abs_scratch[abs_start..abs_end] {
                Self::solve_absolute_child_serial(
                    soa,
                    output_view,
                    lane_zero,
                    abs_bfs,
                    inner_avail,
                    viewport,
                    content_origin,
                );
            }
        }
        fork_ctx.dispatch_abs_scratch.truncate(abs_start);
        flow_result
    }

    /// Executes queued disjoint subtree translations in parallel across `EngineWorkerPool` (or serially when below threshold).
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context holding `shift_tasks_scratch`.
    #[cfg(not(target_arch = "wasm32"))]
    fn run_parallel_shift_wave(fork_ctx: &mut ParallelForkContext<'_>) {
        let tasks: &[ParallelShiftTask] = fork_ctx.shift_tasks_scratch.as_slice();
        if tasks.is_empty() {
            return;
        }
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let scratch_bank: &WorkerScratchBank = fork_ctx.scratch_bank;
        let pool: &EngineWorkerPool = fork_ctx.pool;
        let subtree_weights: &[u32] = soa.get_topology().get_subtree_sizes().as_slice();
        let total_shift_nodes: usize = tasks
            .iter()
            .map(|task: &ParallelShiftTask| {
                subtree_weights
                    .get(task.bfs_index as usize)
                    .copied()
                    .unwrap_or(1) as usize
            })
            .sum();
        if pool.worker_count() > 0
            && tasks.len() >= PARALLEL_LAYOUT_MIN_CHILDREN
            && total_shift_nodes >= 16_384
        {
            let total_threads: usize = pool.total_threads().max(1);
            let grain: usize = (tasks.len() / (total_threads * 4)).max(64);
            pool.parallel_for_chunks(
                tasks.len(),
                grain,
                |start: usize, end: usize, worker_lane: usize| {
                    // SAFETY: `EngineWorkerPool` guarantees unique `worker_lane` per active thread and each task owns a disjoint child subtree.
                    let scratch: &mut WorkerLayoutScratch =
                        unsafe { &mut *scratch_bank.lane_ptr(worker_lane) };
                    for &task in &tasks[start..end] {
                        Self::translate_subtree_bfs(
                            soa,
                            output_view,
                            scratch,
                            task.bfs_index,
                            task.delta_x,
                            task.delta_y,
                        );
                    }
                },
            );
        } else {
            // SAFETY: Caller thread executes small translation batch serially on lane `0`.
            let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
            for &task in tasks.iter() {
                Self::translate_subtree_bfs(
                    soa,
                    output_view,
                    lane_zero,
                    task.bfs_index,
                    task.delta_x,
                    task.delta_y,
                );
            }
        }
        fork_ctx.shift_tasks_scratch.clear();
    }

    /// Executes the active `child_tasks` batch in parallel on `EngineWorkerPool` and populates `child_outcomes`.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context holding tasks and outcome buffers.
    #[cfg(not(target_arch = "wasm32"))]
    fn run_parallel_child_wave(fork_ctx: &mut ParallelForkContext<'_>) {
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let scratch_bank: &WorkerScratchBank = fork_ctx.scratch_bank;
        let pool: &EngineWorkerPool = fork_ctx.pool;
        let tasks: &[ParallelChildTask] = fork_ctx.child_tasks.as_slice();
        fork_ctx.child_outcomes.clear();
        fork_ctx
            .child_outcomes
            .resize(tasks.len(), ParallelChildOutcome::default());
        let outcome_view: DisjointOutcomeView = DisjointOutcomeView {
            outcomes_ptr: fork_ctx.child_outcomes.as_mut_ptr(),
            outcomes_len: fork_ctx.child_outcomes.len(),
        };
        *fork_ctx.dispatched_tasks = fork_ctx.dispatched_tasks.saturating_add(tasks.len());
        let native_metrics_on: bool = native_text_metrics_enabled();
        let native_metrics_scale: f32 = native_text_metrics_scale();
        let total_threads: usize = pool.total_threads().max(1);
        let grain: usize = (tasks.len() / (total_threads * 4)).clamp(1, 64);
        pool.parallel_for_chunks(
            tasks.len(),
            grain,
            |start: usize, end: usize, worker_lane: usize| {
                // SAFETY: `EngineWorkerPool` guarantees unique `worker_lane` per active thread.
                let scratch: &mut WorkerLayoutScratch =
                    unsafe { &mut *scratch_bank.lane_ptr(worker_lane) };
                with_native_text_metrics(native_metrics_on, native_metrics_scale, || {
                    for (offset, task) in tasks[start..end].iter().enumerate() {
                        let task_idx: usize = start + offset;
                        let (size, dep_flags, min_avail_w): (Size, u8, f32) =
                            Self::solve_node_serial(
                                soa,
                                output_view,
                                scratch,
                                task.bfs_index,
                                task.space,
                                task.mode,
                            );
                        // SAFETY: `[start..end)` is disjoint across chunks.
                        unsafe {
                            outcome_view.write_outcome(
                                task_idx,
                                ParallelChildOutcome {
                                    size,
                                    dep_flags,
                                    min_avail_w,
                                },
                            );
                        }
                    }
                });
            },
        );
    }

    /// Lays out all cells of a `Display::Grid` container in one parallel work-stealing wave followed by parallel SIMD row translation.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context.
    /// - `(usize, usize)` - Contiguous normal-flow child range inside `fork_ctx.dispatch_flow_scratch`.
    /// - `ContainerFrame` - Grid container constraints and origin.
    /// - `LayoutRunMode` - `ComputeSize` or `PerformLayout`.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Aggregate grid content dimensions, dependency mask, and invariant width.
    #[cfg(not(target_arch = "wasm32"))]
    fn solve_grid_parallel(
        fork_ctx: &mut ParallelForkContext<'_>,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        let flow_len: usize = flow_end.saturating_sub(flow_start);
        if flow_len == 0 {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let metrics: GridTrackMetrics =
            GridTrackMetrics::from_layout(parent_layout, inner_avail.get_width());
        let cols: usize = metrics.col_count();
        let row_gap: f32 = parent_layout.get_row_gap();
        let origin_x: f32 = content_origin.get_x();
        let origin_y: f32 = content_origin.get_y();
        let inner_h: f32 = inner_avail.get_height();
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let mut has_custom_span: bool = false;
        for item_pos in 0..flow_len {
            let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + item_pos];
            let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
            if layout_styles[arena_idx].get_grid_col_span() > 1 {
                has_custom_span = true;
                break;
            }
        }
        if has_custom_span {
            return Self::solve_grid_recurse(fork_ctx, flow_range, frame, mode);
        }
        fork_ctx.child_tasks.clear();
        for item_pos in 0..flow_len {
            let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + item_pos];
            let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
            let auto_w: bool = layout_styles[arena_idx].get_width() == Length::Auto;
            let col_idx: usize = item_pos % cols;
            let cell_w: f32 = metrics.span_width(col_idx, 1);
            let col_off: f32 = metrics.col_offset(col_idx);
            let pos_x: f32 = if parent_layout.get_direction() == LayoutDirection::Rtl {
                origin_x + (inner_avail.get_width() - col_off - cell_w).max(0.0)
            } else {
                origin_x + col_off
            };
            let cell_space: AvailableSpace =
                AvailableSpace::new(cell_w, inner_h, viewport, pos_x, 0.0)
                    .with_stretch(auto_w, false);
            fork_ctx.child_tasks.push(ParallelChildTask {
                bfs_index: child_bfs,
                space: cell_space,
                mode,
            });
        }
        Self::run_parallel_child_wave(fork_ctx);
        fork_ctx.shift_tasks_scratch.clear();
        let mut y_cursor: f32 = 0.0;
        let mut grid_deps: u8 = LAYOUT_DEP_AVAIL_W;
        let mut idx: usize = 0;
        let mut any_post_stretch: bool = false;
        while idx < flow_len {
            let row_end: usize = (idx + cols).min(flow_len);
            let mut row_h: f32 = 0.0;
            let mut min_row_h: f32 = f32::INFINITY;
            let pos_y: f32 = origin_y + y_cursor;
            for &outcome in &fork_ctx.child_outcomes[idx..row_end] {
                grid_deps |= outcome.dep_flags;
                let child_h: f32 = outcome.size.get_height();
                row_h = row_h.max(child_h);
                min_row_h = min_row_h.min(child_h);
            }
            if mode == LayoutRunMode::PerformLayout {
                for pos in idx..row_end {
                    let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + pos];
                    let outcome: ParallelChildOutcome = fork_ctx.child_outcomes[pos];
                    let cell_w: f32 = metrics.span_width(pos - idx, 1);
                    if pos_y.abs() > 0.0001 {
                        fork_ctx.shift_tasks_scratch.push(ParallelShiftTask {
                            bfs_index: child_bfs,
                            delta_x: 0.0,
                            delta_y: pos_y,
                        });
                    }
                    let width_needs_adjust: bool =
                        (outcome.size.get_width() - cell_w).abs() > 0.001;
                    let height_needs_adjust: bool =
                        row_end - idx > 1 && min_row_h < row_h && outcome.size.get_height() < row_h;
                    if width_needs_adjust || height_needs_adjust {
                        any_post_stretch = true;
                    }
                }
            }
            y_cursor += row_h;
            if row_end < flow_len {
                y_cursor += row_gap;
            }
            idx = row_end;
        }
        if mode == LayoutRunMode::PerformLayout {
            Self::run_parallel_shift_wave(fork_ctx);
            if any_post_stretch {
                let mut stretch_idx: usize = 0;
                while stretch_idx < flow_len {
                    let row_end: usize = (stretch_idx + cols).min(flow_len);
                    let mut row_h: f32 = 0.0;
                    let mut min_row_h: f32 = f32::INFINITY;
                    for &outcome in &fork_ctx.child_outcomes[stretch_idx..row_end] {
                        let child_h: f32 = outcome.size.get_height();
                        row_h = row_h.max(child_h);
                        min_row_h = min_row_h.min(child_h);
                    }
                    for pos in stretch_idx..row_end {
                        let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + pos];
                        let outcome: ParallelChildOutcome = fork_ctx.child_outcomes[pos];
                        let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
                        let cell_w: f32 = metrics.span_width(pos - stretch_idx, 1);
                        let width_needs_adjust: bool =
                            (outcome.size.get_width() - cell_w).abs() > 0.001;
                        let height_needs_adjust: bool = row_end - stretch_idx > 1
                            && min_row_h < row_h
                            && outcome.size.get_height() < row_h;
                        if width_needs_adjust || height_needs_adjust {
                            Self::apply_post_stretch(
                                soa,
                                output_view,
                                arena_idx,
                                if width_needs_adjust {
                                    Some(cell_w)
                                } else {
                                    None
                                },
                                if height_needs_adjust {
                                    Some(row_h)
                                } else {
                                    None
                                },
                            );
                        }
                    }
                    stretch_idx = row_end;
                }
            }
        }
        (Size::new(inner_avail.get_width(), y_cursor), grid_deps, 0.0)
    }

    /// Recursively lays out a small `Display::Grid` while keeping fork capability alive for wide nested descendants.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context.
    /// - `(usize, usize)` - Contiguous normal-flow child range inside `fork_ctx.dispatch_flow_scratch`.
    /// - `ContainerFrame` - Grid container constraints and origin.
    /// - `LayoutRunMode` - `ComputeSize` or `PerformLayout`.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Aggregate grid content dimensions, dependency mask, and invariant width.
    #[cfg(not(target_arch = "wasm32"))]
    fn solve_grid_recurse(
        fork_ctx: &mut ParallelForkContext<'_>,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        let flow_len: usize = flow_end.saturating_sub(flow_start);
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let metrics: GridTrackMetrics =
            GridTrackMetrics::from_layout(parent_layout, inner_avail.get_width());
        let cols: usize = metrics.col_count();
        let row_gap: f32 = parent_layout.get_row_gap();
        let origin_x: f32 = content_origin.get_x();
        let origin_y: f32 = content_origin.get_y();
        let inner_h: f32 = inner_avail.get_height();
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let mut y_cursor: f32 = 0.0;
        let mut grid_deps: u8 = LAYOUT_DEP_AVAIL_W;
        let mut idx: usize = 0;
        while idx < flow_len {
            let mut row_end: usize = idx;
            let mut col_cursor: usize = 0;
            let mut row_h: f32 = 0.0;
            let mut min_row_h: f32 = f32::INFINITY;
            let pos_y: f32 = origin_y + y_cursor;
            while row_end < flow_len {
                let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + row_end];
                let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
                let c_layout: LayoutStyle = layout_styles[arena_idx];
                let span: usize = (c_layout.get_grid_col_span() as usize).clamp(1, cols);
                if col_cursor > 0 && col_cursor + span > cols {
                    break;
                }
                let auto_w: bool = c_layout.get_width() == Length::Auto;
                let cell_w: f32 = metrics.span_width(col_cursor, span);
                let col_off: f32 = metrics.col_offset(col_cursor);
                let pos_x: f32 = if parent_layout.get_direction() == LayoutDirection::Rtl {
                    origin_x + (inner_avail.get_width() - col_off - cell_w).max(0.0)
                } else {
                    origin_x + col_off
                };
                let cell_space: AvailableSpace =
                    AvailableSpace::new(cell_w, inner_h, viewport, pos_x, pos_y)
                        .with_stretch(auto_w, false);
                let (child_size, c_deps, _): (Size, u8, f32) =
                    Self::solve_node_dispatch(fork_ctx, child_bfs, cell_space, mode);
                grid_deps |= c_deps;
                if mode == LayoutRunMode::PerformLayout
                    && (child_size.get_width() - cell_w).abs() > 0.001
                {
                    Self::apply_post_stretch(soa, output_view, arena_idx, Some(cell_w), None);
                }
                let child_h: f32 = child_size.get_height();
                row_h = row_h.max(child_h);
                min_row_h = min_row_h.min(child_h);
                col_cursor += span;
                row_end += 1;
                if col_cursor >= cols {
                    break;
                }
            }
            if mode == LayoutRunMode::PerformLayout && row_end - idx > 1 && min_row_h < row_h {
                for pos in idx..row_end {
                    let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + pos];
                    let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
                    // SAFETY: Caller thread owns grid row exclusively.
                    let cur_h: f32 = unsafe { output_view.read_box(arena_idx) }
                        .get_bounds()
                        .get_height();
                    if cur_h < row_h {
                        Self::apply_post_stretch(soa, output_view, arena_idx, None, Some(row_h));
                    }
                }
            }
            y_cursor += row_h;
            if row_end < flow_len {
                y_cursor += row_gap;
            }
            idx = row_end;
        }
        (Size::new(inner_avail.get_width(), y_cursor), grid_deps, 0.0)
    }

    /// Lays out all children of a single-pass Flex or Block container in one parallel wave followed by parallel SIMD prefix-sum translation.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context.
    /// - `(usize, usize)` - Contiguous normal-flow child range inside `fork_ctx.dispatch_flow_scratch`.
    /// - `ContainerFrame` - Flex container constraints and origin.
    /// - `FlexDirection` - Effective main-axis direction.
    /// - `LayoutRunMode` - `ComputeSize` or `PerformLayout`.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Aggregate flex content dimensions, dependency mask, and invariant width.
    #[cfg(not(target_arch = "wasm32"))]
    fn solve_flex_single_pass_parallel(
        fork_ctx: &mut ParallelForkContext<'_>,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        direction: FlexDirection,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        let count_all: usize = flow_end.saturating_sub(flow_start);
        if count_all == 0 {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let is_row: bool = matches!(direction, FlexDirection::Row | FlexDirection::RowReverse);
        let main_gap: f32 = if is_row {
            parent_layout.get_column_gap()
        } else {
            parent_layout.get_row_gap()
        };
        let cross_avail: f32 = if is_row {
            inner_avail.get_height()
        } else {
            inner_avail.get_width()
        };
        let parent_align: AlignItems = parent_layout.get_align_items();
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        fork_ctx.child_tasks.clear();
        fork_ctx.child_tasks.reserve(count_all);
        let mut agg_deps: u8 = LAYOUT_DEP_NONE;
        for offset in 0..count_all {
            let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + offset];
            let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
            let child_layout: LayoutStyle = layout_styles[arena_idx];
            let margin: Edges = child_layout.get_margin();
            let align: AlignItems = resolve_align_self(child_layout.get_align_self(), parent_align);
            let stretch_w: bool =
                !is_row && align == AlignItems::Stretch && child_layout.get_width() == Length::Auto;
            let stretch_h: bool =
                is_row && align == AlignItems::Stretch && child_layout.get_height() == Length::Auto;
            if stretch_w {
                agg_deps |= LAYOUT_DEP_AVAIL_W;
            }
            if stretch_h {
                agg_deps |= LAYOUT_DEP_AVAIL_H;
            }
            let space_w: f32 = if stretch_w {
                (inner_avail.get_width() - margin.horizontal()).max(0.0)
            } else {
                inner_avail.get_width()
            };
            let space_h: f32 = if stretch_h {
                (inner_avail.get_height() - margin.vertical()).max(0.0)
            } else {
                inner_avail.get_height()
            };
            let local_origin_x: f32 = if is_row {
                0.0
            } else {
                content_origin.get_x() + margin.get_left()
            };
            let local_origin_y: f32 = if is_row {
                content_origin.get_y() + margin.get_top()
            } else {
                0.0
            };
            let child_space: AvailableSpace =
                AvailableSpace::new(space_w, space_h, viewport, local_origin_x, local_origin_y)
                    .with_stretch(stretch_w, stretch_h);
            fork_ctx.child_tasks.push(ParallelChildTask {
                bfs_index: child_bfs,
                space: child_space,
                mode,
            });
        }
        Self::run_parallel_child_wave(fork_ctx);
        fork_ctx.shift_tasks_scratch.clear();
        fork_ctx.shift_tasks_scratch.reserve(count_all);
        let rec_start: usize = fork_ctx.stretched_records_scratch.len();
        if mode == LayoutRunMode::PerformLayout {
            fork_ctx.stretched_records_scratch.reserve(count_all);
        }
        let mut main_cursor: f32 = 0.0;
        let mut max_cross: f32 = 0.0;
        let mut agg_min_aw: f32 = 0.0;
        let mut any_post_stretch: bool = false;
        for offset in 0..count_all {
            let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + offset];
            let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
            let child_layout: LayoutStyle = layout_styles[arena_idx];
            let margin: Edges = child_layout.get_margin();
            let task: ParallelChildTask = fork_ctx.child_tasks[offset];
            let outcome: ParallelChildOutcome = fork_ctx.child_outcomes[offset];
            agg_deps |= outcome.dep_flags;
            if outcome.min_avail_w > 0.0 {
                agg_min_aw = agg_min_aw.max(outcome.min_avail_w + margin.horizontal());
            }
            let stretch_w: bool = task.space.get_stretch_width();
            let stretch_h: bool = task.space.get_stretch_height();
            let target_w: f32 = if stretch_w {
                task.space.get_width().max(outcome.size.get_width())
            } else {
                outcome.size.get_width()
            };
            let target_h: f32 = if stretch_h {
                task.space.get_height().max(outcome.size.get_height())
            } else {
                outcome.size.get_height()
            };
            if mode == LayoutRunMode::PerformLayout {
                let (shift_x, shift_y): (f32, f32) = if is_row {
                    (
                        content_origin.get_x() + main_cursor + margin.get_left(),
                        0.0,
                    )
                } else {
                    (0.0, content_origin.get_y() + main_cursor + margin.get_top())
                };
                if shift_x.abs() > 0.0001 || shift_y.abs() > 0.0001 {
                    fork_ctx.shift_tasks_scratch.push(ParallelShiftTask {
                        bfs_index: child_bfs,
                        delta_x: shift_x,
                        delta_y: shift_y,
                    });
                }
                if (stretch_w && target_w > outcome.size.get_width() + 0.01)
                    || (stretch_h && target_h > outcome.size.get_height() + 0.01)
                {
                    any_post_stretch = true;
                }
                if stretch_w {
                    fork_ctx.stretched_records_scratch.push((
                        arena_idx,
                        Size::new(target_w, target_h),
                        margin,
                    ));
                }
            }
            if is_row {
                main_cursor += target_w + margin.horizontal();
                max_cross = max_cross.max(target_h + margin.vertical());
            } else {
                main_cursor += target_h + margin.vertical();
                max_cross = max_cross.max(target_w + margin.horizontal());
            }
            if offset + 1 < count_all {
                main_cursor += main_gap;
            }
        }
        if mode == LayoutRunMode::PerformLayout {
            Self::run_parallel_shift_wave(fork_ctx);
            if any_post_stretch {
                for offset in 0..count_all {
                    let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + offset];
                    let task: ParallelChildTask = fork_ctx.child_tasks[offset];
                    let outcome: ParallelChildOutcome = fork_ctx.child_outcomes[offset];
                    let stretch_w: bool = task.space.get_stretch_width();
                    let stretch_h: bool = task.space.get_stretch_height();
                    let target_w: f32 = if stretch_w {
                        task.space.get_width().max(outcome.size.get_width())
                    } else {
                        outcome.size.get_width()
                    };
                    let target_h: f32 = if stretch_h {
                        task.space.get_height().max(outcome.size.get_height())
                    } else {
                        outcome.size.get_height()
                    };
                    if (stretch_w && target_w > outcome.size.get_width() + 0.01)
                        || (stretch_h && target_h > outcome.size.get_height() + 0.01)
                    {
                        let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
                        Self::apply_post_stretch(
                            soa,
                            output_view,
                            arena_idx,
                            Some(target_w),
                            Some(target_h),
                        );
                    }
                }
            }
            if fork_ctx.stretched_records_scratch.len() > rec_start && max_cross > cross_avail + 0.5
            {
                for &(arena_idx, rec_size, rec_margin) in
                    &fork_ctx.stretched_records_scratch[rec_start..]
                {
                    let widened: f32 =
                        (max_cross - rec_margin.horizontal()).max(rec_size.get_width());
                    Self::apply_post_stretch(soa, output_view, arena_idx, Some(widened), None);
                }
            }
        }
        fork_ctx.stretched_records_scratch.truncate(rec_start);
        let out_size: Size = if is_row {
            Size::new(main_cursor, max_cross)
        } else {
            Size::new(max_cross, main_cursor)
        };
        (out_size, agg_deps, agg_min_aw)
    }

    /// Recursively lays out a small single-pass Flex or Block container while preserving fork capability for wide descendants.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context.
    /// - `(usize, usize)` - Contiguous normal-flow child range inside `fork_ctx.dispatch_flow_scratch`.
    /// - `ContainerFrame` - Container constraints and origin.
    /// - `FlexDirection` - Effective main-axis direction.
    /// - `LayoutRunMode` - `ComputeSize` or `PerformLayout`.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Aggregate flex content dimensions, dependency mask, and invariant width.
    #[cfg(not(target_arch = "wasm32"))]
    fn solve_flex_single_pass_recurse(
        fork_ctx: &mut ParallelForkContext<'_>,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        direction: FlexDirection,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        let count_all: usize = flow_end.saturating_sub(flow_start);
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let is_row: bool = matches!(direction, FlexDirection::Row | FlexDirection::RowReverse);
        let main_gap: f32 = if is_row {
            parent_layout.get_column_gap()
        } else {
            parent_layout.get_row_gap()
        };
        let cross_avail: f32 = if is_row {
            inner_avail.get_height()
        } else {
            inner_avail.get_width()
        };
        let parent_align: AlignItems = parent_layout.get_align_items();
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let mut main_cursor: f32 = 0.0;
        let mut max_cross: f32 = 0.0;
        let mut agg_deps: u8 = LAYOUT_DEP_NONE;
        let mut agg_min_aw: f32 = 0.0;
        let rec_start: usize = fork_ctx.stretched_records_scratch.len();
        for offset in 0..count_all {
            let child_bfs: u32 = fork_ctx.dispatch_flow_scratch[flow_start + offset];
            let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
            let child_layout: LayoutStyle = layout_styles[arena_idx];
            let margin: Edges = child_layout.get_margin();
            let align: AlignItems = resolve_align_self(child_layout.get_align_self(), parent_align);
            let (pos_x, pos_y): (f32, f32) = if is_row {
                (
                    content_origin.get_x() + main_cursor + margin.get_left(),
                    content_origin.get_y() + margin.get_top(),
                )
            } else {
                (
                    content_origin.get_x() + margin.get_left(),
                    content_origin.get_y() + main_cursor + margin.get_top(),
                )
            };
            let stretch_w: bool =
                !is_row && align == AlignItems::Stretch && child_layout.get_width() == Length::Auto;
            let stretch_h: bool =
                is_row && align == AlignItems::Stretch && child_layout.get_height() == Length::Auto;
            if stretch_w {
                agg_deps |= LAYOUT_DEP_AVAIL_W;
            }
            if stretch_h {
                agg_deps |= LAYOUT_DEP_AVAIL_H;
            }
            let space_w: f32 = if stretch_w {
                (inner_avail.get_width() - margin.horizontal()).max(0.0)
            } else {
                inner_avail.get_width()
            };
            let space_h: f32 = if stretch_h {
                (inner_avail.get_height() - margin.vertical()).max(0.0)
            } else {
                inner_avail.get_height()
            };
            let final_space: AvailableSpace =
                AvailableSpace::new(space_w, space_h, viewport, pos_x, pos_y)
                    .with_stretch(stretch_w, stretch_h);
            let (placed, c_deps, c_min_aw): (Size, u8, f32) =
                Self::solve_node_dispatch(fork_ctx, child_bfs, final_space, mode);
            agg_deps |= c_deps;
            if c_min_aw > 0.0 {
                agg_min_aw = agg_min_aw.max(c_min_aw + margin.horizontal());
            }
            let target_w: f32 = if stretch_w {
                space_w.max(placed.get_width())
            } else {
                placed.get_width()
            };
            let target_h: f32 = if stretch_h {
                space_h.max(placed.get_height())
            } else {
                placed.get_height()
            };
            if mode == LayoutRunMode::PerformLayout {
                if (stretch_w && target_w > placed.get_width() + 0.01)
                    || (stretch_h && target_h > placed.get_height() + 0.01)
                {
                    Self::apply_post_stretch(
                        soa,
                        output_view,
                        arena_idx,
                        Some(target_w),
                        Some(target_h),
                    );
                }
                if stretch_w {
                    fork_ctx.stretched_records_scratch.push((
                        arena_idx,
                        Size::new(target_w, target_h),
                        margin,
                    ));
                }
            }
            if is_row {
                main_cursor += target_w + margin.horizontal();
                max_cross = max_cross.max(target_h + margin.vertical());
            } else {
                main_cursor += target_h + margin.vertical();
                max_cross = max_cross.max(target_w + margin.horizontal());
            }
            if offset + 1 < count_all {
                main_cursor += main_gap;
            }
        }
        if mode == LayoutRunMode::PerformLayout
            && fork_ctx.stretched_records_scratch.len() > rec_start
            && max_cross > cross_avail + 0.5
        {
            for &(arena_idx, rec_size, rec_margin) in
                &fork_ctx.stretched_records_scratch[rec_start..]
            {
                let widened: f32 = (max_cross - rec_margin.horizontal()).max(rec_size.get_width());
                Self::apply_post_stretch(soa, output_view, arena_idx, Some(widened), None);
            }
        }
        fork_ctx.stretched_records_scratch.truncate(rec_start);
        let out_size: Size = if is_row {
            Size::new(main_cursor, max_cross)
        } else {
            Size::new(max_cross, main_cursor)
        };
        (out_size, agg_deps, agg_min_aw)
    }

    /// Executes two-pass Flexbox layout with parallel Pass 1 probes and parallel Pass 3 final placements when above threshold.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context.
    /// - `(usize, usize)` - Contiguous normal-flow child range inside `fork_ctx.dispatch_flow_scratch`.
    /// - `ContainerFrame` - Flex container constraints and origin.
    /// - `FlexDirection` - Effective main-axis direction.
    /// - `LayoutRunMode` - `ComputeSize` or `PerformLayout`.
    /// - `bool` - Whether container meets the parallel fork threshold.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Aggregate flex content dimensions, dependency mask, and invariant width.
    #[cfg(not(target_arch = "wasm32"))]
    fn solve_flex_two_pass_dispatch(
        fork_ctx: &mut ParallelForkContext<'_>,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        direction: FlexDirection,
        mode: LayoutRunMode,
        can_fork_here: bool,
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        let flow_len: usize = flow_end.saturating_sub(flow_start);
        if flow_len == 0 {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let scratch_bank: &WorkerScratchBank = fork_ctx.scratch_bank;
        let is_reverse: bool = matches!(
            direction,
            FlexDirection::RowReverse | FlexDirection::ColumnReverse
        );
        if !can_fork_here {
            // SAFETY: Small two-pass flex runs serially on lane `0`.
            let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
            let serial_start: usize = lane_zero.flow_scratch.len();
            if is_reverse {
                lane_zero.flow_scratch.extend(
                    fork_ctx.dispatch_flow_scratch[flow_start..flow_end]
                        .iter()
                        .copied()
                        .rev(),
                );
            } else {
                lane_zero
                    .flow_scratch
                    .extend_from_slice(&fork_ctx.dispatch_flow_scratch[flow_start..flow_end]);
            }
            let serial_end: usize = lane_zero.flow_scratch.len();
            let result: (Size, u8, f32) = Self::solve_flex_serial(
                soa,
                output_view,
                lane_zero,
                (serial_start, serial_end),
                frame,
                direction,
                (false, false, mode),
            );
            lane_zero.flow_scratch.truncate(serial_start);
            return result;
        }
        fork_ctx.two_pass_ordered_scratch.clear();
        if is_reverse {
            fork_ctx.two_pass_ordered_scratch.extend(
                fork_ctx.dispatch_flow_scratch[flow_start..flow_end]
                    .iter()
                    .copied()
                    .rev(),
            );
        } else {
            fork_ctx
                .two_pass_ordered_scratch
                .extend_from_slice(&fork_ctx.dispatch_flow_scratch[flow_start..flow_end]);
        }
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let is_row: bool = matches!(direction, FlexDirection::Row | FlexDirection::RowReverse);
        let main_gap: f32 = if is_row {
            parent_layout.get_column_gap()
        } else {
            parent_layout.get_row_gap()
        };
        let cross_gap: f32 = if is_row {
            parent_layout.get_row_gap()
        } else {
            parent_layout.get_column_gap()
        };
        let main_avail: f32 = if is_row {
            inner_avail.get_width()
        } else {
            inner_avail.get_height()
        };
        let cross_avail: f32 = if is_row {
            inner_avail.get_height()
        } else {
            inner_avail.get_width()
        };
        let wrap_enabled: bool = parent_layout.get_flex_wrap() == FlexWrap::Wrap;
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let node_kinds: &[SoaNodeKindTag] = soa.get_node_kinds().as_slice();
        let text_styles: &[TextStyle] = soa.get_text_styles().as_slice();
        fork_ctx.two_pass_records_scratch.clear();
        fork_ctx.two_pass_meta_scratch.clear();
        let mut pass1_deps: u8 = LAYOUT_DEP_NONE;
        fork_ctx.child_tasks.clear();
        let has_definite_main: bool = flex_container_has_definite_main(frame, is_row);
        for &child_bfs in fork_ctx.two_pass_ordered_scratch.iter() {
            let (rec, meta, dep_bits): (ParallelFlexItem, PreparedFlexItemMeta, u8) =
                Self::prepare_flex_item(
                    child_bfs,
                    layout_styles[bfs_to_arena[child_bfs as usize] as usize],
                    node_kinds[bfs_to_arena[child_bfs as usize] as usize],
                    text_styles[bfs_to_arena[child_bfs as usize] as usize],
                    (
                        is_row,
                        wrap_enabled,
                        has_definite_main,
                        main_avail,
                        cross_avail,
                        viewport,
                    ),
                );
            pass1_deps |= dep_bits;
            if meta.zero_basis_size.is_none() {
                let (probe_space, stretch_deps): (AvailableSpace, u8) =
                    build_flex_pass1_probe_space(
                        frame,
                        is_row,
                        wrap_enabled,
                        rec.get_align_self(),
                        rec.get_flags(),
                        rec.get_margin(),
                    );
                pass1_deps |= stretch_deps;
                fork_ctx.child_tasks.push(ParallelChildTask {
                    bfs_index: child_bfs,
                    space: probe_space,
                    mode: LayoutRunMode::ComputeSize,
                });
            }
            fork_ctx.two_pass_records_scratch.push(rec);
            fork_ctx.two_pass_meta_scratch.push(meta);
        }
        if !fork_ctx.child_tasks.is_empty() {
            Self::run_parallel_child_wave(fork_ctx);
        }
        let mut probe_cursor: usize = 0;
        let mut total_grow: f32 = 0.0;
        let mut single_line_main: f32 = 0.0;
        let mut single_line_cross: f32 = 0.0;
        let mut pass1_min_aw: f32 = 0.0;
        for (item_idx, rec) in fork_ctx.two_pass_records_scratch.iter_mut().enumerate() {
            let meta: PreparedFlexItemMeta = fork_ctx.two_pass_meta_scratch[item_idx];
            total_grow += rec.get_flex_grow();
            let mut child_size: Size = if let Some(zero_size) = meta.zero_basis_size {
                zero_size
            } else {
                let outcome: ParallelChildOutcome = fork_ctx.child_outcomes[probe_cursor];
                probe_cursor = probe_cursor.saturating_add(1);
                pass1_deps |= outcome.dep_flags;
                if outcome.min_avail_w > 0.0 {
                    pass1_min_aw =
                        pass1_min_aw.max(outcome.min_avail_w + rec.get_margin().horizontal());
                }
                outcome.size
            };
            if let Some(basis_raw) = meta.explicit_basis_main
                && meta.zero_basis_size.is_none()
            {
                let mut clamped_basis: f32 = basis_raw.max(meta.explicit_min_main.unwrap_or(0.0));
                if let Some(max_bound) = meta.explicit_max_main {
                    clamped_basis = clamped_basis.min(max_bound);
                }
                if is_row {
                    child_size.set_width(clamped_basis);
                } else {
                    child_size.set_height(clamped_basis);
                }
            }
            let resolved_min_main: f32 =
                resolve_flex_item_min_main(meta, rec.get_overflow(), is_row, child_size);
            let _: &mut ParallelFlexItem = rec.set_min_main(resolved_min_main).set_size(child_size);
            if !wrap_enabled {
                if is_row {
                    single_line_main += child_size.get_width() + rec.get_margin().horizontal();
                    single_line_cross = single_line_cross
                        .max(child_size.get_height() + rec.get_margin().vertical());
                } else {
                    single_line_main += child_size.get_height() + rec.get_margin().vertical();
                    single_line_cross = single_line_cross
                        .max(child_size.get_width() + rec.get_margin().horizontal());
                }
            }
        }
        fork_ctx.two_pass_lines_scratch.clear();
        let mut wrap_deps: u8 = pass1_deps;
        let mut wrap_min_aw: f32 = pass1_min_aw;
        let records_len: usize = fork_ctx.two_pass_records_scratch.len();
        if !wrap_enabled {
            fork_ctx.two_pass_lines_scratch.push((0, records_len));
        } else {
            let mut cur_line_start: usize = 0;
            let mut line_main: f32 = 0.0;
            for (item_idx, item) in fork_ctx.two_pass_records_scratch.iter().enumerate() {
                let item_main: f32 = if is_row {
                    item.get_size().get_width() + item.get_margin().horizontal()
                } else {
                    item.get_size().get_height() + item.get_margin().vertical()
                };
                let line_empty: bool = item_idx == cur_line_start;
                let needed: f32 = if line_empty {
                    item_main
                } else {
                    line_main + main_gap + item_main
                };
                if !line_empty && needed > main_avail && main_avail > 0.0 {
                    fork_ctx
                        .two_pass_lines_scratch
                        .push((cur_line_start, item_idx));
                    cur_line_start = item_idx;
                    line_main = item_main;
                } else {
                    line_main = needed;
                }
            }
            if cur_line_start < records_len {
                fork_ctx
                    .two_pass_lines_scratch
                    .push((cur_line_start, records_len));
            }
            if is_row {
                if fork_ctx.two_pass_lines_scratch.len() > 1 {
                    wrap_deps |= LAYOUT_DEP_AVAIL_W;
                } else {
                    wrap_min_aw = wrap_min_aw.max(line_main + 0.5);
                }
            } else {
                wrap_deps |= LAYOUT_DEP_AVAIL_H;
            }
        }
        let line_count: usize = fork_ctx.two_pass_lines_scratch.len();
        let mut cross_cursor: f32 = 0.0;
        let mut max_main_extent: f32 = 0.0;
        for line_offset in 0..line_count {
            let (line_start, line_end): (usize, usize) =
                fork_ctx.two_pass_lines_scratch[line_offset];
            let line_grow: f32 = if !wrap_enabled {
                total_grow
            } else {
                fork_ctx.two_pass_records_scratch[line_start..line_end]
                    .iter()
                    .map(ParallelFlexItem::get_flex_grow)
                    .sum()
            };
            let mut line_ctx: FlexLineContext = FlexLineContext::new(
                frame,
                is_row,
                main_gap,
                main_avail,
                cross_avail,
                line_grow,
                mode,
            );
            let _: &mut FlexLineContext = line_ctx
                .set_wrap_enabled(wrap_enabled)
                .set_line_count(line_count);
            let precomputed: Option<(f32, f32)> = if !wrap_enabled {
                Some((single_line_main, single_line_cross))
            } else {
                None
            };
            let (line_size, l_deps, l_min_aw): (Size, u8, f32) = Self::solve_flex_line_parallel(
                fork_ctx,
                (line_start, line_end),
                cross_cursor,
                precomputed,
                line_ctx,
            );
            wrap_deps |= l_deps;
            wrap_min_aw = wrap_min_aw.max(l_min_aw);
            if !wrap_enabled {
                return (line_size, wrap_deps, wrap_min_aw);
            }
            if is_row {
                max_main_extent = max_main_extent.max(line_size.get_width());
                cross_cursor += line_size.get_height();
            } else {
                max_main_extent = max_main_extent.max(line_size.get_height());
                cross_cursor += line_size.get_width();
            }
            if line_offset + 1 < line_count {
                cross_cursor += cross_gap;
            }
        }
        let wrapped_main: f32 = if is_row && line_count > 1 {
            max_main_extent.max(main_avail)
        } else {
            max_main_extent
        };
        let out_size: Size = if is_row {
            Size::new(wrapped_main, cross_cursor)
        } else {
            Size::new(cross_cursor, max_main_extent)
        };
        (out_size, wrap_deps, wrap_min_aw)
    }

    /// Resolves grow/shrink and places one flex line, executing Pass 3 final child placements in parallel across `EngineWorkerPool`.
    ///
    /// # Arguments
    ///
    /// - `&mut ParallelForkContext<'_>` - Shared parallel fork-join context.
    /// - `(usize, usize)` - Contiguous line item range inside `fork_ctx.two_pass_records_scratch`.
    /// - `f32` - Cross-axis starting offset.
    /// - `Option<(f32, f32)>` - Optional pre-accumulated `(items_main, line_cross)`.
    /// - `FlexLineContext` - Shared flex line layout parameters.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Line dimensions, dependency mask, and invariant width.
    #[cfg(not(target_arch = "wasm32"))]
    fn solve_flex_line_parallel(
        fork_ctx: &mut ParallelForkContext<'_>,
        line_range: (usize, usize),
        cross_cursor: f32,
        precomputed: Option<(f32, f32)>,
        ctx: FlexLineContext,
    ) -> (Size, u8, f32) {
        let (line_start, line_end): (usize, usize) = line_range;
        let count: usize = line_end.saturating_sub(line_start);
        let soa: &SceneLayoutSoa = fork_ctx.soa;
        let output_view: DisjointOutputView = fork_ctx.output_view;
        let scratch_bank: &WorkerScratchBank = fork_ctx.scratch_bank;
        // SAFETY: Caller thread runs line sizing serially on lane `0` before Pass 3 parallel fork.
        let lane_zero: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
        let (
            final_used_main,
            line_cross,
            line_deps,
            line_min_aw,
            line_shrunk,
            effective_main_avail,
        ): (f32, f32, u8, f32, bool, f32) = Self::resolve_flex_line_sizes(
            soa,
            output_view,
            lane_zero,
            &mut fork_ctx.two_pass_records_scratch[line_start..line_end],
            precomputed,
            ctx,
        );
        let is_row: bool = ctx.get_is_row();
        let mode: LayoutRunMode = ctx.get_mode();
        if mode == LayoutRunMode::ComputeSize {
            let sz: Size = if is_row {
                Size::new(final_used_main, line_cross)
            } else {
                Size::new(line_cross, final_used_main)
            };
            return (sz, line_deps, line_min_aw);
        }
        let frame: ContainerFrame = ctx.get_frame();
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let main_gap: f32 = ctx.get_main_gap();
        let cross_avail: f32 = ctx.get_cross_avail();
        let wrap_enabled: bool = ctx.get_wrap_enabled();
        let line_count: usize = ctx.get_line_count();
        let rem: f32 = (effective_main_avail - final_used_main).max(0.0);
        let (mut main_cursor, extra_step): (f32, f32) = match parent_layout.get_justify_content() {
            JustifyContent::Start => (0.0, 0.0),
            JustifyContent::Center => (rem * 0.5, 0.0),
            JustifyContent::End => (rem, 0.0),
            JustifyContent::SpaceBetween => {
                if count > 1 {
                    (0.0, rem / ((count - 1) as f32))
                } else {
                    (0.0, 0.0)
                }
            }
            JustifyContent::SpaceAround => {
                let slot: f32 = rem / (count.max(1) as f32);
                (slot * 0.5, slot)
            }
            JustifyContent::SpaceEvenly => {
                let slot: f32 = rem / ((count + 1) as f32);
                (slot, slot)
            }
        };
        let min_cross: f32 = if is_row {
            frame.get_min_inner_size().get_height()
        } else {
            frame.get_min_inner_size().get_width()
        };
        let definite_cross: bool = !is_row || frame.get_definite_height();
        let effective_line_cross: f32 = if line_count == 1 {
            let floor_cross: f32 = if definite_cross && (!wrap_enabled || is_row) {
                cross_avail.max(min_cross)
            } else {
                min_cross
            };
            line_cross.max(floor_cross)
        } else {
            line_cross
        };
        let parent_align: AlignItems = parent_layout.get_align_items();
        fork_ctx.child_tasks.clear();
        fork_ctx.placement_meta_scratch.clear();
        for idx in 0..count {
            let rec: ParallelFlexItem = fork_ctx.two_pass_records_scratch[line_start + idx];
            let child_size: Size = rec.get_size();
            let margin: Edges = rec.get_margin();
            let width_auto: bool = (rec.get_flags() & FLEX_ITEM_WIDTH_AUTO) != 0;
            let height_auto: bool = (rec.get_flags() & FLEX_ITEM_HEIGHT_AUTO) != 0;
            let width_fit_content: bool = (rec.get_flags() & FLEX_ITEM_WIDTH_FIT_CONTENT) != 0;
            let height_fit_content: bool = (rec.get_flags() & FLEX_ITEM_HEIGHT_FIT_CONTENT) != 0;
            let item_cross: f32 = if is_row {
                child_size.get_height()
            } else {
                child_size.get_width()
            };
            let align: AlignItems = resolve_align_self(rec.get_align_self(), parent_align);
            let avail_item_cross: f32 = (effective_line_cross
                - if is_row {
                    margin.vertical()
                } else {
                    margin.horizontal()
                })
            .max(0.0);
            let cross_offset: f32 = match align {
                AlignItems::Start | AlignItems::Stretch => 0.0,
                AlignItems::Center => ((avail_item_cross - item_cross) * 0.5).max(0.0),
                AlignItems::End => (avail_item_cross - item_cross).max(0.0),
                AlignItems::Baseline => {
                    if is_row {
                        let bfs_to_arena_b: &[u32] =
                            soa.get_topology().get_bfs_to_arena().as_slice();
                        let text_styles_b: &[TextStyle] = soa.get_text_styles().as_slice();
                        let layout_styles_b: &[LayoutStyle] = soa.get_layout_styles().as_slice();
                        let node_kinds_b: &[SoaNodeKindTag] = soa.get_node_kinds().as_slice();
                        let mut max_bl: f32 = 0.0;
                        for b_idx in 0..count {
                            let b_rec: ParallelFlexItem =
                                fork_ctx.two_pass_records_scratch[line_start + b_idx];
                            if resolve_align_self(b_rec.get_align_self(), parent_align)
                                == AlignItems::Baseline
                            {
                                let b_arena: usize =
                                    bfs_to_arena_b[b_rec.get_bfs_index() as usize] as usize;
                                let b_is_text: bool = matches!(
                                    node_kinds_b[b_arena],
                                    SoaNodeKindTag::Text | SoaNodeKindTag::Input
                                );
                                let bl: f32 = estimate_baseline_from_text_style(
                                    &text_styles_b[b_arena],
                                    layout_styles_b[b_arena].get_padding().get_top(),
                                    b_rec.get_size().get_height(),
                                    b_is_text,
                                );
                                max_bl = max_bl.max(bl + b_rec.get_margin().get_top());
                            }
                        }
                        let cur_arena: usize =
                            bfs_to_arena_b[rec.get_bfs_index() as usize] as usize;
                        let cur_is_text: bool = matches!(
                            node_kinds_b[cur_arena],
                            SoaNodeKindTag::Text | SoaNodeKindTag::Input
                        );
                        let cur_bl: f32 = estimate_baseline_from_text_style(
                            &text_styles_b[cur_arena],
                            layout_styles_b[cur_arena].get_padding().get_top(),
                            item_cross,
                            cur_is_text,
                        );
                        (max_bl - (cur_bl + margin.get_top())).max(0.0)
                    } else {
                        0.0
                    }
                }
            };
            let main_resized_item: bool = rec.get_flex_grow() > 0.0 || line_shrunk;
            let auto_cross_grow: bool = main_resized_item
                && align != AlignItems::Stretch
                && if is_row { height_auto } else { width_auto };
            let target_w: f32 = if !is_row && align == AlignItems::Stretch && width_auto {
                avail_item_cross.max(child_size.get_width())
            } else {
                child_size.get_width()
            };
            let target_h: f32 = if is_row && align == AlignItems::Stretch && height_auto {
                avail_item_cross.max(child_size.get_height())
            } else {
                child_size.get_height()
            };
            let (pos_x, pos_y): (f32, f32) = if is_row {
                (
                    content_origin.get_x() + main_cursor + margin.get_left(),
                    content_origin.get_y() + cross_cursor + cross_offset + margin.get_top(),
                )
            } else {
                (
                    content_origin.get_x() + cross_cursor + cross_offset + margin.get_left(),
                    content_origin.get_y() + main_cursor + margin.get_top(),
                )
            };
            let item_resized_main: bool =
                rec.get_flex_grow() > 0.0 || (rec.get_flags() & FLEX_ITEM_MAIN_SHRUNK) != 0;
            let stretch_child_w: bool = !(auto_cross_grow && !is_row)
                && ((!is_row && align == AlignItems::Stretch && width_auto)
                    || (is_row && main_resized_item && width_auto)
                    || (is_row && item_resized_main && width_fit_content));
            let stretch_child_h: bool = !(auto_cross_grow && is_row)
                && ((is_row && align == AlignItems::Stretch && height_auto)
                    || (!is_row && main_resized_item && height_auto)
                    || (!is_row && item_resized_main && height_fit_content));
            let space_w: f32 =
                if !stretch_child_w && (rec.get_flags() & FLEX_ITEM_WIDTH_PERCENT) != 0 {
                    inner_avail.get_width()
                } else if auto_cross_grow && !is_row {
                    (cross_avail - margin.horizontal()).max(0.0)
                } else {
                    target_w
                };
            let space_h: f32 =
                if !stretch_child_h && (rec.get_flags() & FLEX_ITEM_HEIGHT_PERCENT) != 0 {
                    inner_avail.get_height()
                } else if auto_cross_grow && is_row {
                    cross_avail
                } else {
                    target_h
                };
            let final_space: AvailableSpace =
                AvailableSpace::new(space_w, space_h, viewport, pos_x, pos_y)
                    .with_stretch(stretch_child_w, stretch_child_h);
            fork_ctx.child_tasks.push(ParallelChildTask {
                bfs_index: rec.get_bfs_index(),
                space: final_space,
                mode: LayoutRunMode::PerformLayout,
            });
            fork_ctx.placement_meta_scratch.push(FlexPlacementMeta {
                target_w,
                target_h,
                avail_item_cross,
                cross_offset,
                align,
                auto_cross_grow,
                main_resized_item,
            });
            let advance: f32 = if is_row {
                target_w + margin.horizontal()
            } else {
                target_h + margin.vertical()
            };
            main_cursor += advance;
            if idx + 1 < count {
                main_cursor += main_gap + extra_step;
            }
        }
        Self::run_parallel_child_wave(fork_ctx);
        // SAFETY: All workers joined; lane `0` finishes cross refinement and post-stretch.
        let lane_zero_after: &mut WorkerLayoutScratch = unsafe { &mut *scratch_bank.lane_ptr(0) };
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let mut actual_line_cross: f32 = line_cross;
        for idx in 0..count {
            let rec: ParallelFlexItem = fork_ctx.two_pass_records_scratch[line_start + idx];
            let FlexPlacementMeta {
                target_w,
                target_h,
                avail_item_cross,
                cross_offset,
                align,
                auto_cross_grow,
                main_resized_item,
            } = fork_ctx.placement_meta_scratch[idx];
            let placed_final: Size = fork_ctx.child_outcomes[idx].size;
            if auto_cross_grow && matches!(align, AlignItems::Center | AlignItems::End) {
                let actual_item_cross: f32 = if is_row {
                    placed_final.get_height()
                } else {
                    placed_final.get_width()
                };
                let refined_offset: f32 = match align {
                    AlignItems::Center => ((avail_item_cross - actual_item_cross) * 0.5).max(0.0),
                    AlignItems::End => (avail_item_cross - actual_item_cross).max(0.0),
                    AlignItems::Start | AlignItems::Stretch | AlignItems::Baseline => cross_offset,
                };
                let delta_cross: f32 = refined_offset - cross_offset;
                if delta_cross.abs() > 0.001 {
                    let (dx, dy): (f32, f32) = if is_row {
                        (0.0, delta_cross)
                    } else {
                        (delta_cross, 0.0)
                    };
                    Self::translate_subtree_bfs(
                        soa,
                        output_view,
                        lane_zero_after,
                        rec.get_bfs_index(),
                        dx,
                        dy,
                    );
                }
            }
            let margin: Edges = rec.get_margin();
            let is_clipped: bool =
                matches!(rec.get_overflow(), Overflow::Hidden | Overflow::Scroll);
            let (desired_w, desired_h): (f32, f32) = if auto_cross_grow {
                if is_row {
                    actual_line_cross =
                        actual_line_cross.max(placed_final.get_height() + margin.vertical());
                    (target_w, placed_final.get_height())
                } else {
                    actual_line_cross =
                        actual_line_cross.max(placed_final.get_width() + margin.horizontal());
                    (placed_final.get_width(), target_h)
                }
            } else if is_clipped || main_resized_item {
                (target_w, target_h)
            } else {
                (
                    target_w.max(placed_final.get_width()),
                    target_h.max(placed_final.get_height()),
                )
            };
            let arena_idx: usize = bfs_to_arena[rec.get_bfs_index() as usize] as usize;
            // SAFETY: Caller owns arena slot after worker join.
            let cur_bounds: Rect = unsafe { output_view.read_box(arena_idx) }.get_bounds();
            if (cur_bounds.get_width() - desired_w).abs() > 0.001
                || (cur_bounds.get_height() - desired_h).abs() > 0.001
            {
                Self::apply_post_stretch(
                    soa,
                    output_view,
                    arena_idx,
                    Some(desired_w),
                    Some(desired_h),
                );
            }
        }
        let sz: Size = if is_row {
            Size::new(final_used_main, actual_line_cross)
        } else {
            Size::new(actual_line_cross, final_used_main)
        };
        (sz, line_deps, line_min_aw)
    }

    /// Resolves outer container sizing, padding chrome, min/max clamping, and aspect-ratio bounds for one node.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `usize` - Target arena slot index.
    /// - `LayoutStyle` - Node layout style.
    /// - `AvailableSpace` - Incoming constraints and origin.
    ///
    /// # Returns
    ///
    /// - `ResolvedNodeConstraints`: Resolved container sizing bundle.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    fn resolve_container_constraints(
        soa: &SceneLayoutSoa,
        arena_idx: usize,
        layout_style: LayoutStyle,
        space: AvailableSpace,
    ) -> ResolvedNodeConstraints {
        resolve_node_constraints(layout_style, soa.get_border_widths()[arena_idx], space)
    }

    /// Commits a solved node's border-box, content-box, subtree bounds, and metadata into `DisjointOutputView`.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `&mut WorkerLayoutScratch` - Active worker scratch counters.
    /// - `(LayoutStyle, AvailableSpace, LayoutRunMode, usize)` - Node target tuple `(layout_style, space, mode, arena_idx)`.
    /// - `ResolvedNodeConstraints` - Resolved container sizing bundle.
    /// - `(Size, u8, f32)` - Solved child/leaf content tuple `(content_size, child_deps, child_min_aw)`.
    /// - `Option<(usize, usize)>` - Direct child BFS range when node is a container.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Final outer size, dependency mask, and invariant `min_avail_w`.
    fn finalize_node_box(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        node_ctx: (LayoutStyle, AvailableSpace, LayoutRunMode, usize),
        constraints: ResolvedNodeConstraints,
        content_tuple: (Size, u8, f32),
        child_range: Option<(usize, usize)>,
    ) -> (Size, u8, f32) {
        let (layout_style, space, mode, arena_idx): (
            LayoutStyle,
            AvailableSpace,
            LayoutRunMode,
            usize,
        ) = node_ctx;
        let ResolvedNodeConstraints {
            own_deps,
            resolved_w,
            resolved_h,
            explicit_w,
            stretched_w,
            min_w,
            max_w,
            min_h,
            max_h,
            chrome_h,
            chrome_v,
            content_origin_x,
            content_origin_y,
            ..
        } = constraints;
        let (content_size, child_deps, child_min_aw): (Size, u8, f32) = content_tuple;
        let node_overflow: Overflow = layout_style.get_overflow();
        let node_flex_grow: f32 = layout_style.get_flex_grow();
        let content_outer_w: f32 = content_size.get_width() + chrome_h;
        let content_outer_h: f32 = content_size.get_height() + chrome_v;
        let mut final_w: f32 = match (explicit_w, stretched_w) {
            (Some(span_width), _) => span_width,
            (None, true) => {
                let base_w: f32 = resolved_w.unwrap_or(content_outer_w);
                if node_overflow == Overflow::Visible
                    && node_flex_grow <= 0.0
                    && content_outer_w > base_w + 0.5
                {
                    content_outer_w
                } else {
                    base_w
                }
            }
            (None, false) => resolved_w.unwrap_or(content_outer_w),
        };
        let mut final_h: f32 = resolved_h.unwrap_or(content_outer_h);
        if let Some(ratio) = layout_style.aspect_ratio_value()
            && ratio.is_finite()
            && ratio > 0.0
        {
            if resolved_w.is_some() && resolved_h.is_none() {
                final_h = final_w / ratio;
            } else if resolved_h.is_some() && resolved_w.is_none() {
                final_w = final_h * ratio;
            }
        }
        final_w = final_w.clamp(min_w, max_w).max(0.0);
        final_h = final_h.clamp(min_h, max_h).max(0.0);
        let final_size: Size = Size::new(final_w, final_h);
        let shields_avail_w: bool = resolved_w.is_some() && (own_deps & LAYOUT_DEP_AVAIL_W) == 0;
        let shields_avail_h: bool = resolved_h.is_some() && (own_deps & LAYOUT_DEP_AVAIL_H) == 0;
        let mut final_deps: u8 = own_deps | (child_deps & LAYOUT_DEP_VIEWPORT);
        let mut final_min_aw: f32 = 0.0;
        if !shields_avail_w {
            if (child_deps & LAYOUT_DEP_AVAIL_W) != 0 {
                final_deps |= LAYOUT_DEP_AVAIL_W;
            } else if child_min_aw > 0.0 {
                final_min_aw = child_min_aw + chrome_h;
            }
        }
        if !shields_avail_h {
            final_deps |= child_deps & LAYOUT_DEP_AVAIL_H;
        }
        if mode == LayoutRunMode::ComputeSize {
            return (final_size, final_deps, final_min_aw);
        }
        let bounds: Rect = Rect::new(space.get_origin_x(), space.get_origin_y(), final_w, final_h);
        let content_bounds: Rect = Rect::new(
            content_origin_x,
            content_origin_y,
            (final_w - chrome_h).max(0.0),
            (final_h - chrome_v).max(0.0),
        );
        let prev_box: LayoutBox = soa.get_layout_boxes()[arena_idx];
        let changed: bool = !layout_rect_approx_eq(prev_box.get_bounds(), bounds)
            || !layout_rect_approx_eq(prev_box.get_content_bounds(), content_bounds)
            || !layout_size_approx_eq(prev_box.get_content_size(), content_size);
        if changed {
            scratch.nodes_changed = scratch.nodes_changed.saturating_add(1);
        }
        let mut next_box: LayoutBox = prev_box;
        let _: &mut LayoutBox = next_box
            .set_bounds(bounds)
            .set_content_bounds(content_bounds)
            .set_content_size(content_size);
        // SAFETY: Caller owns `arena_idx` exclusively inside this worker's subtree.
        unsafe {
            output_view.write_box(arena_idx, next_box);
            output_view.write_constraint(arena_idx, space);
        }
        let node_transform: Transform2D = soa.get_transforms()[arena_idx];
        let node_scroll: Point = prev_box.get_scroll_offset();
        let self_is_portal: bool = soa.get_node_kinds()[arena_idx] == SoaNodeKindTag::Portal
            || layout_style.get_position() == Position::Fixed;
        let own_vis: Rect = shifted_node_bounds(bounds, Point::default(), node_transform);
        let is_clipped: bool = matches!(node_overflow, Overflow::Hidden | Overflow::Scroll);
        let mut sub_bounds: Rect = own_vis;
        let mut has_nonzero_z: bool = false;
        if let Some((c_start, c_end)) = child_range {
            let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
            let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
            let node_kinds: &[SoaNodeKindTag] = soa.get_node_kinds().as_slice();
            let transforms: &[Transform2D] = soa.get_transforms().as_slice();
            let tx: f32 = node_transform.get_translate_x() - node_scroll.get_x();
            let ty: f32 = node_transform.get_translate_y() - node_scroll.get_y();
            for &c_arena_u32 in &bfs_to_arena[c_start..c_end] {
                let c_arena: usize = c_arena_u32 as usize;
                let c_layout: LayoutStyle = layout_styles[c_arena];
                if c_layout.get_z_index() != 0 {
                    has_nonzero_z = true;
                }
                let c_is_portal: bool = node_kinds[c_arena] == SoaNodeKindTag::Portal
                    || c_layout.get_position() == Position::Fixed;
                if !is_clipped
                    && c_layout.get_display() != Display::None
                    && (self_is_portal || !c_is_portal)
                {
                    // SAFETY: Child `c_arena` finished executing prior to parent finalization.
                    let child_sb: Rect = unsafe {
                        let c_written: bool = output_view.read_result(c_arena).written_epoch
                            == output_view.pass_epoch;
                        let stored: Rect = if c_written {
                            output_view.read_subtree_bounds(c_arena)
                        } else {
                            Rect::default()
                        };
                        if stored.get_width() > 0.0 || stored.get_height() > 0.0 {
                            stored
                        } else {
                            let c_bounds: Rect = if c_written {
                                output_view.read_box(c_arena).get_bounds()
                            } else {
                                soa.get_layout_boxes()[c_arena].get_bounds()
                            };
                            shifted_node_bounds(c_bounds, Point::default(), transforms[c_arena])
                        }
                    };
                    if child_sb.get_width() > 0.0 && child_sb.get_height() > 0.0 {
                        let shifted_child: Rect = simd_translate_rect(child_sb, tx, ty);
                        sub_bounds = sub_bounds.union(shifted_child);
                    }
                }
            }
        }
        // SAFETY: Caller owns `arena_idx` exclusively inside this worker's subtree.
        unsafe {
            output_view.write_subtree_bounds(arena_idx, sub_bounds);
            output_view.write_result(
                arena_idx,
                ParallelNodeResult {
                    size: final_size,
                    natural_bounds: bounds,
                    natural_content_bounds: content_bounds,
                    dep_flags: final_deps,
                    min_avail_w: final_min_aw,
                    post_stretched: false,
                    hidden: false,
                    written_epoch: output_view.pass_epoch,
                    parent_facing_sig: parent_facing_layout_sig(&layout_style),
                    has_nonzero_z,
                },
            );
        }
        (final_size, final_deps, final_min_aw)
    }

    /// Applies parent post-stretch width/height overrides to a laid-out child box and updates its subtree bounds.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `usize` - Target child arena slot index.
    /// - `Option<f32>` - Optional stretched outer width.
    /// - `Option<f32>` - Optional stretched outer height.
    fn apply_post_stretch(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        arena_idx: usize,
        new_width: Option<f32>,
        new_height: Option<f32>,
    ) {
        let layout_style: LayoutStyle = soa.get_layout_styles()[arena_idx];
        let padding: Edges = layout_style.get_padding();
        let border_w: f32 = soa.get_border_widths()[arena_idx];
        let transform_val: Transform2D = soa.get_transforms()[arena_idx];
        let is_clipped: bool = matches!(
            layout_style.get_overflow(),
            Overflow::Hidden | Overflow::Scroll
        );
        // SAFETY: Caller owns `arena_idx` exclusively after child completion.
        unsafe {
            let mut cur_box: LayoutBox = output_view.read_box(arena_idx);
            let mut bounds: Rect = cur_box.get_bounds();
            let mut content_bounds: Rect = cur_box.get_content_bounds();
            if let Some(target_w) = new_width {
                let _: &mut Rect = bounds.set_width(target_w);
                let _: &mut Rect = content_bounds
                    .set_width((target_w - padding.horizontal() - border_w * 2.0).max(0.0));
            }
            if let Some(target_h) = new_height {
                let _: &mut Rect = bounds.set_height(target_h);
                let _: &mut Rect = content_bounds
                    .set_height((target_h - padding.vertical() - border_w * 2.0).max(0.0));
            }
            let _: &mut LayoutBox = cur_box
                .set_bounds(bounds)
                .set_content_bounds(content_bounds);
            output_view.write_box(arena_idx, cur_box);
            let own_vis: Rect = shifted_node_bounds(bounds, Point::default(), transform_val);
            let next_sub: Rect = if is_clipped {
                own_vis
            } else {
                output_view.read_subtree_bounds(arena_idx).union(own_vis)
            };
            output_view.write_subtree_bounds(arena_idx, next_sub);
            let mut res: ParallelNodeResult = output_view.read_result(arena_idx);
            res.post_stretched = true;
            output_view.write_result(arena_idx, res);
        }
    }

    /// Serial worker execution solving one subtree cleanly inside a single lane's `WorkerLayoutScratch`.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `&mut WorkerLayoutScratch` - Exclusive lane scratch buffers and L1 text cache.
    /// - `u32` - Current BFS node index.
    /// - `AvailableSpace` - Incoming constraints and origin.
    /// - `LayoutRunMode` - `ComputeSize` or `PerformLayout`.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Computed border-box size, dependency mask, and invariant `min_avail_w`.
    fn solve_node_serial(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        bfs_index: u32,
        space: AvailableSpace,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        scratch.nodes_computed = scratch.nodes_computed.saturating_add(1);
        let topology: &FlatBfsTopology = soa.get_topology();
        let arena_idx: usize = topology.get_bfs_to_arena()[bfs_index as usize] as usize;
        let layout_style: LayoutStyle = soa.get_layout_styles()[arena_idx];
        if layout_style.get_display() == Display::None {
            if mode == LayoutRunMode::PerformLayout {
                let prev_box: LayoutBox = soa.get_layout_boxes()[arena_idx];
                if !layout_rect_approx_eq(prev_box.get_bounds(), Rect::default()) {
                    scratch.nodes_changed = scratch.nodes_changed.saturating_add(1);
                }
                let mut hidden_box: LayoutBox = prev_box;
                let _: &mut LayoutBox = hidden_box
                    .set_bounds(Rect::default())
                    .set_content_bounds(Rect::default());
                // SAFETY: Worker owns `arena_idx` exclusively.
                unsafe {
                    output_view.write_box(arena_idx, hidden_box);
                    output_view.write_constraint(arena_idx, space);
                    output_view.write_subtree_bounds(arena_idx, Rect::default());
                    output_view.write_result(
                        arena_idx,
                        ParallelNodeResult {
                            size: Size::default(),
                            natural_bounds: Rect::default(),
                            natural_content_bounds: Rect::default(),
                            dep_flags: LAYOUT_DEP_NONE,
                            min_avail_w: 0.0,
                            post_stretched: false,
                            hidden: true,
                            written_epoch: output_view.pass_epoch,
                            parent_facing_sig: parent_facing_layout_sig(&layout_style),
                            has_nonzero_z: false,
                        },
                    );
                }
            }
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let constraints: ResolvedNodeConstraints =
            Self::resolve_container_constraints(soa, arena_idx, layout_style, space);
        let node_overflow: Overflow = layout_style.get_overflow();
        let node_flex_grow: f32 = layout_style.get_flex_grow();
        let width_independent: bool = constraints.explicit_w.is_some()
            || (constraints.stretched_w
                && constraints.resolved_w.is_some()
                && (node_overflow != Overflow::Visible || node_flex_grow > 0.0));
        let height_independent: bool =
            constraints.resolved_h.is_some() && layout_style.get_height() != Length::Auto;
        if mode == LayoutRunMode::ComputeSize
            && width_independent
            && constraints.resolved_h.is_some()
        {
            let final_w: f32 = constraints
                .resolved_w
                .unwrap_or(0.0)
                .clamp(constraints.min_w, constraints.max_w)
                .max(0.0);
            let final_h: f32 = constraints
                .resolved_h
                .unwrap_or(0.0)
                .clamp(constraints.min_h, constraints.max_h)
                .max(0.0);
            return (Size::new(final_w, final_h), constraints.own_deps, 0.0);
        }
        let skip_leaf_measure: bool =
            node_overflow != Overflow::Scroll && width_independent && height_independent;
        let kind_tag: SoaNodeKindTag = soa.get_node_kinds()[arena_idx];
        let text_style: TextStyle = soa.get_text_styles()[arena_idx];
        let text_slice: SoaTextSlice = soa.get_text_slices()[arena_idx];
        let mut child_deps: u8 = LAYOUT_DEP_NONE;
        let mut child_min_aw: f32 = 0.0;
        let mut child_range: Option<(usize, usize)> = None;
        let content_size: Size = match kind_tag {
            SoaNodeKindTag::Text => {
                if skip_leaf_measure {
                    let single_line_h: f32 =
                        (text_style.get_font_size() * text_style.get_line_height()).max(1.0);
                    let sample_str: &str = soa.text_for_arena(arena_idx);
                    let single_line_fast: bool = text_style.get_overflow() != TextOverflow::Wrap
                        && !sample_str.as_bytes().contains(&b'\n');
                    let needs_wrap_h: bool = mode == LayoutRunMode::PerformLayout
                        && !single_line_fast
                        && constraints.inner_avail_h > single_line_h + 0.5;
                    if single_line_fast {
                        Size::new(
                            constraints.inner_avail_w,
                            single_line_h.min(constraints.inner_avail_h),
                        )
                    } else if !needs_wrap_h {
                        Size::new(constraints.inner_avail_w, constraints.inner_avail_h)
                    } else {
                        let text_hash: (u64, u64) = soa.get_text_hashes()[arena_idx];
                        let measured: TextSizeMeasurement = scratch.measure_text_cached(
                            sample_str,
                            text_hash,
                            text_slice.get_is_ascii(),
                            text_style,
                            Some(constraints.inner_avail_w.max(1.0)),
                        );
                        Size::new(
                            measured.size.get_width().min(constraints.inner_avail_w),
                            measured.size.get_height().min(constraints.inner_avail_h),
                        )
                    }
                } else {
                    let sample_str: &str = soa.text_for_arena(arena_idx);
                    let text_hash: (u64, u64) = soa.get_text_hashes()[arena_idx];
                    let measured: TextSizeMeasurement = scratch.measure_text_cached(
                        sample_str,
                        text_hash,
                        text_slice.get_is_ascii(),
                        text_style,
                        Some(constraints.inner_avail_w.max(1.0)),
                    );
                    if text_style.get_overflow() != TextOverflow::Clip {
                        if measured.unwrapped && measured.max_content_w.is_finite() {
                            child_min_aw = measured.max_content_w + 0.5;
                        } else {
                            child_deps |= LAYOUT_DEP_AVAIL_W;
                        }
                    }
                    if text_style.get_overflow() == TextOverflow::Wrap
                        && !measured.unwrapped
                        && constraints.inner_avail_w > 0.0
                    {
                        Size::new(
                            measured.size.get_width().max(constraints.inner_avail_w),
                            measured.size.get_height(),
                        )
                    } else {
                        measured.size
                    }
                }
            }
            SoaNodeKindTag::Image => soa.get_image_sizes()[arena_idx],
            SoaNodeKindTag::Input => {
                if skip_leaf_measure {
                    Size::new(constraints.inner_avail_w, constraints.inner_avail_h)
                } else {
                    let sample_str: &str = soa.text_for_arena(arena_idx);
                    let text_hash: (u64, u64) = soa.get_text_hashes()[arena_idx];
                    let measured: TextSizeMeasurement = scratch.measure_text_cached(
                        sample_str,
                        text_hash,
                        text_slice.get_is_ascii(),
                        text_style,
                        Some(constraints.inner_avail_w.max(1.0)),
                    );
                    if text_style.get_overflow() != TextOverflow::Clip {
                        if measured.unwrapped && measured.max_content_w.is_finite() {
                            child_min_aw = measured.max_content_w + 0.5;
                        } else {
                            child_deps |= LAYOUT_DEP_AVAIL_W;
                        }
                    }
                    Size::new(
                        measured.size.get_width().max(120.0),
                        measured.size.get_height().max(20.0),
                    )
                }
            }
            SoaNodeKindTag::Container
            | SoaNodeKindTag::ScrollView
            | SoaNodeKindTag::Portal
            | SoaNodeKindTag::Fragment
            | SoaNodeKindTag::Canvas => {
                let (c_start, c_end): (usize, usize) =
                    topology.children_bfs_range(bfs_index as usize);
                if c_start >= c_end {
                    Size::default()
                } else {
                    child_range = Some((c_start, c_end));
                    let min_inner_size: Size = Size::new(
                        (constraints.min_w - constraints.chrome_h).max(0.0),
                        (constraints.min_h - constraints.chrome_v).max(0.0),
                    );
                    let frame: ContainerFrame = ContainerFrame::new(
                        layout_style,
                        Size::new(constraints.inner_avail_w, constraints.inner_avail_h),
                        space.get_viewport(),
                        Point::new(constraints.content_origin_x, constraints.content_origin_y),
                        constraints.resolved_w.is_some(),
                        constraints.resolved_h.is_some(),
                        min_inner_size,
                    );
                    let (size, c_deps, c_min_aw): (Size, u8, f32) = Self::solve_children_serial(
                        soa,
                        output_view,
                        scratch,
                        (c_start, c_end),
                        frame,
                        mode,
                    );
                    child_deps = c_deps;
                    child_min_aw = c_min_aw;
                    size
                }
            }
        };
        Self::finalize_node_box(
            soa,
            output_view,
            scratch,
            (layout_style, space, mode, arena_idx),
            constraints,
            (content_size, child_deps, child_min_aw),
            child_range,
        )
    }

    /// Serial worker child dispatcher handling Flex, Grid, Block, and Absolute/Fixed overlays inside `scratch`.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `&mut WorkerLayoutScratch` - Exclusive lane scratch buffers.
    /// - `(usize, usize)` - Contiguous direct-child BFS range `(child_start, child_end)`.
    /// - `ContainerFrame` - Enclosing container constraints.
    /// - `LayoutRunMode` - `ComputeSize` or `PerformLayout`.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Aggregate flow content size, dependency mask, and invariant width.
    fn solve_children_serial(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        child_range: (usize, usize),
        frame: ContainerFrame,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        let (child_start, child_end): (usize, usize) = child_range;
        if child_start >= child_end {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let node_kinds: &[SoaNodeKindTag] = soa.get_node_kinds().as_slice();
        let text_styles: &[TextStyle] = soa.get_text_styles().as_slice();
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let flex_dir_opt: Option<FlexDirection> = match parent_layout.get_display() {
            Display::Grid => None,
            Display::Block => Some(FlexDirection::Column),
            Display::Flex | Display::None => Some(parent_layout.effective_flex_direction()),
        };
        let is_row_dir: bool = matches!(
            flex_dir_opt,
            Some(FlexDirection::Row | FlexDirection::RowReverse)
        );
        let is_reverse_dir: bool = matches!(
            flex_dir_opt,
            Some(FlexDirection::RowReverse | FlexDirection::ColumnReverse)
        );
        let parent_align: AlignItems = parent_layout.get_align_items();
        let parent_height_auto: bool = matches!(
            parent_layout.get_height(),
            Length::Auto | Length::FitContent
        );
        let parent_bounded_main: bool = if is_row_dir {
            frame.get_definite_width() || parent_layout.get_max_width() != Length::Auto
        } else {
            frame.get_definite_height() || parent_layout.get_max_height() != Length::Auto
        };
        let mut single_pass_ok: bool = flex_dir_opt.is_some()
            && parent_layout.get_flex_wrap() != FlexWrap::Wrap
            && !is_reverse_dir
            && parent_layout.get_justify_content() == JustifyContent::Start;
        let mut shrinkable_flow_children: usize = 0;
        let flow_start: usize = scratch.flow_scratch.len();
        let abs_start: usize = scratch.abs_scratch.len();
        for (cur_bfs, &arena_u32) in bfs_to_arena
            .iter()
            .enumerate()
            .take(child_end)
            .skip(child_start)
        {
            let arena_idx: usize = arena_u32 as usize;
            let child_layout: LayoutStyle = layout_styles[arena_idx];
            if child_layout.get_display() == Display::None {
                if mode == LayoutRunMode::PerformLayout {
                    let _: (Size, u8, f32) = Self::solve_node_serial(
                        soa,
                        output_view,
                        scratch,
                        cur_bfs as u32,
                        AvailableSpace::new(0.0, 0.0, viewport, 0.0, 0.0),
                        LayoutRunMode::PerformLayout,
                    );
                }
                continue;
            }
            match child_layout.get_position() {
                Position::Relative | Position::Sticky => {
                    if single_pass_ok {
                        if parent_bounded_main && child_layout.get_flex_shrink() > 0.0 {
                            let can_shrink_child: bool = if is_row_dir {
                                child_layout.get_min_width() != Length::Auto
                                    || child_layout.get_overflow() != Overflow::Visible
                                    || node_kinds[arena_idx] != SoaNodeKindTag::Text
                                    || text_styles[arena_idx].get_overflow() != TextOverflow::Clip
                            } else {
                                child_layout.get_min_height() != Length::Auto
                                    || child_layout.get_overflow() != Overflow::Visible
                            };
                            if can_shrink_child {
                                shrinkable_flow_children =
                                    shrinkable_flow_children.saturating_add(1);
                            }
                        }
                        if child_layout.get_flex_grow() > 0.0
                            || child_layout.get_flex_basis() != Length::Auto
                        {
                            single_pass_ok = false;
                        } else {
                            let align: AlignItems =
                                resolve_align_self(child_layout.get_align_self(), parent_align);
                            let non_start_align: bool = matches!(
                                align,
                                AlignItems::Center | AlignItems::End | AlignItems::Baseline
                            );
                            let auto_row_stretch: bool = align == AlignItems::Stretch
                                && is_row_dir
                                && child_layout.get_height() == Length::Auto
                                && (parent_height_auto
                                    || frame.get_min_inner_size().get_height() > 0.0);
                            if non_start_align || auto_row_stretch {
                                single_pass_ok = false;
                            }
                        }
                    }
                    scratch.flow_scratch.push(cur_bfs as u32);
                }
                Position::Absolute | Position::Fixed => {
                    if mode == LayoutRunMode::PerformLayout {
                        scratch.abs_scratch.push(cur_bfs as u32);
                    }
                }
            }
        }
        let flow_end: usize = scratch.flow_scratch.len();
        let flow_count: usize = flow_end.saturating_sub(flow_start);
        if single_pass_ok && shrinkable_flow_children > 0 && (!is_row_dir || flow_count >= 2) {
            single_pass_ok = false;
        }
        let abs_end: usize = scratch.abs_scratch.len();
        let flow_result: (Size, u8, f32) = if let Some(flex_dir) = flex_dir_opt {
            Self::solve_flex_serial(
                soa,
                output_view,
                scratch,
                (flow_start, flow_end),
                frame,
                flex_dir,
                (single_pass_ok, true, mode),
            )
        } else {
            Self::solve_grid_serial(
                soa,
                output_view,
                scratch,
                (flow_start, flow_end),
                frame,
                mode,
            )
        };
        scratch.flow_scratch.truncate(flow_start);
        if mode == LayoutRunMode::PerformLayout && abs_end > abs_start {
            for abs_idx in abs_start..abs_end {
                let abs_bfs: u32 = scratch.abs_scratch[abs_idx];
                Self::solve_absolute_child_serial(
                    soa,
                    output_view,
                    scratch,
                    abs_bfs,
                    inner_avail,
                    viewport,
                    content_origin,
                );
            }
        }
        scratch.abs_scratch.truncate(abs_start);
        flow_result
    }

    /// Places one `Position::Absolute` or `Position::Fixed` overlay child serially on `scratch`.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `&mut WorkerLayoutScratch` - Exclusive lane scratch buffers.
    /// - `u32` - BFS index of the absolute/fixed child.
    /// - `Size` - Parent inner available size.
    /// - `Size` - Root viewport dimensions.
    /// - `Point` - Parent content origin in root coordinates.
    fn solve_absolute_child_serial(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        abs_bfs: u32,
        inner_avail: Size,
        viewport: Size,
        content_origin: Point,
    ) {
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        {
            let arena_idx: usize = bfs_to_arena[abs_bfs as usize] as usize;
            let child_layout: LayoutStyle = layout_styles[arena_idx];
            let is_fixed: bool = child_layout.get_position() == Position::Fixed;
            let ref_origin: Point = if is_fixed {
                Point::new(0.0, 0.0)
            } else {
                content_origin
            };
            let ref_size: Size = if is_fixed { viewport } else { inner_avail };
            let resolved_w: Option<f32> = child_layout
                .get_width()
                .resolve(ref_size.get_width(), viewport);
            let resolved_h: Option<f32> = child_layout
                .get_height()
                .resolve(ref_size.get_height(), viewport);
            let needs_intrinsic: bool = (resolved_w.is_none()
                && child_layout.left_offset().is_none()
                && child_layout.right_offset().is_some())
                || (resolved_h.is_none()
                    && child_layout.top_offset().is_none()
                    && child_layout.bottom_offset().is_some());
            let probed: Size = if needs_intrinsic {
                let probe_space: AvailableSpace = AvailableSpace::new(
                    ref_size.get_width(),
                    ref_size.get_height(),
                    viewport,
                    ref_origin.get_x(),
                    ref_origin.get_y(),
                );
                Self::solve_node_serial(
                    soa,
                    output_view,
                    scratch,
                    abs_bfs,
                    probe_space,
                    LayoutRunMode::ComputeSize,
                )
                .0
            } else {
                Size::new(ref_size.get_width(), ref_size.get_height())
            };
            let child_w: f32 = resolved_w.unwrap_or(probed.get_width());
            let child_h: f32 = resolved_h.unwrap_or(probed.get_height());
            let pos_x: f32 = if let Some(left) = child_layout.left_offset() {
                ref_origin.get_x() + left
            } else if let Some(right) = child_layout.right_offset() {
                ref_origin.get_x() + (ref_size.get_width() - child_w - right)
            } else {
                ref_origin.get_x()
            };
            let pos_y: f32 = if let Some(top) = child_layout.top_offset() {
                ref_origin.get_y() + top
            } else if let Some(bottom) = child_layout.bottom_offset() {
                ref_origin.get_y() + (ref_size.get_height() - child_h - bottom)
            } else {
                ref_origin.get_y()
            };
            let abs_space: AvailableSpace = AvailableSpace::new(
                ref_size.get_width(),
                ref_size.get_height(),
                viewport,
                pos_x,
                pos_y,
            );
            let _: (Size, u8, f32) = Self::solve_node_serial(
                soa,
                output_view,
                scratch,
                abs_bfs,
                abs_space,
                LayoutRunMode::PerformLayout,
            );
        }
    }

    /// Extracts flex-item constraint flags, explicit basis/min/max bounds, and zero-basis fast-path info for one child.
    ///
    /// # Arguments
    ///
    /// - `u32` - Child BFS index.
    /// - `LayoutStyle` - Child layout style.
    /// - `SoaNodeKindTag` - Child semantic kind tag.
    /// - `TextStyle` - Child text style.
    /// - `(bool, bool, bool, f32, f32, Size)` - Context tuple `(is_row, wrap_enabled, has_definite_main, main_avail, cross_avail, viewport)`.
    ///
    /// # Returns
    ///
    /// - `(ParallelFlexItem, PreparedFlexItemMeta, u8)`: Item record, sizing metadata, and pass-1 dep bits.
    fn prepare_flex_item(
        child_bfs: u32,
        child_layout: LayoutStyle,
        kind_tag: SoaNodeKindTag,
        child_text: TextStyle,
        axis_ctx: (bool, bool, bool, f32, f32, Size),
    ) -> (ParallelFlexItem, PreparedFlexItemMeta, u8) {
        let (flags, grow, shrink, meta, deps): (u16, f32, f32, PreparedFlexItemMeta, u8) =
            prepare_flex_item_meta(
                child_layout,
                kind_tag == SoaNodeKindTag::Text,
                child_text,
                axis_ctx,
            );
        let mut rec: ParallelFlexItem = ParallelFlexItem::new(
            child_bfs,
            Size::default(),
            child_layout.get_margin(),
            child_layout.get_align_self(),
            child_layout.get_overflow(),
            flags,
        );
        let _: &mut ParallelFlexItem = rec.set_flex_grow(grow).set_flex_shrink(shrink);
        (rec, meta, deps)
    }

    /// Resolves flex-grow, 4-pass CSS flex-shrink, and auto-cross re-probing for one flex line slice.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `&mut WorkerLayoutScratch` - Exclusive lane scratch buffers.
    /// - `&mut [ParallelFlexItem]` - Flex items belonging to this line.
    /// - `Option<(f32, f32)>` - Optional pre-accumulated `(items_main, line_cross)`.
    /// - `FlexLineContext` - Shared flex line context.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, u8, f32, bool, f32)` - Tuple `(final_used_main, line_cross, line_deps, line_min_aw, line_shrunk, effective_main_avail)`.
    fn resolve_flex_line_sizes(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        line_items: &mut [ParallelFlexItem],
        precomputed: Option<(f32, f32)>,
        ctx: FlexLineContext,
    ) -> (f32, f32, u8, f32, bool, f32) {
        let frame: ContainerFrame = ctx.get_frame();
        let is_row: bool = ctx.get_is_row();
        let wrap_enabled: bool = ctx.get_wrap_enabled();
        let main_gap: f32 = ctx.get_main_gap();
        let main_avail: f32 = ctx.get_main_avail();
        let total_grow: f32 = ctx.get_total_grow();
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let count: usize = line_items.len();
        let gaps_total: f32 = if count > 1 {
            main_gap * ((count - 1) as f32)
        } else {
            0.0
        };
        let mut line_min_aw: f32 = 0.0;
        let (effective_main_avail, mut line_deps): (f32, u8) =
            resolve_flex_effective_main_avail(frame, is_row, wrap_enabled, total_grow, main_avail);
        let has_main_cap: bool = parent_layout.get_overflow() != Overflow::Scroll
            && if is_row {
                frame.get_definite_width() || parent_layout.get_max_width() != Length::Auto
            } else {
                frame.get_definite_height() || parent_layout.get_max_height() != Length::Auto
            };
        let pre_overflows: bool = !wrap_enabled
            && has_main_cap
            && precomputed
                .map(|(items_main, _): (f32, f32)| items_main + gaps_total > main_avail + 0.5)
                .unwrap_or(false);
        let mut line_shrunk: bool = false;
        let (final_used_main, line_cross): (f32, f32) = if let Some((items_main, pre_cross)) =
            precomputed
            && total_grow == 0.0
            && !pre_overflows
        {
            (items_main + gaps_total, pre_cross)
        } else {
            let used_main: f32 = if let Some((items_main, _)) = precomputed {
                items_main + gaps_total
            } else {
                let mut acc: f32 = gaps_total;
                for item in line_items.iter() {
                    let sz: f32 = if is_row {
                        item.get_size().get_width() + item.get_margin().horizontal()
                    } else {
                        item.get_size().get_height() + item.get_margin().vertical()
                    };
                    acc += sz;
                }
                acc
            };
            let free_main: f32 = (effective_main_avail - used_main).max(0.0);
            let mut any_main_resized: bool = false;
            if total_grow > 0.0 && free_main > 0.0 {
                for item in line_items.iter_mut() {
                    let grow: f32 = item.get_flex_grow();
                    if grow > 0.0 {
                        let extra: f32 = free_main * (grow / total_grow);
                        if is_row {
                            let next_w: f32 = item.get_size().get_width() + extra;
                            item.get_mut_size().set_width(next_w);
                        } else {
                            let next_h: f32 = item.get_size().get_height() + extra;
                            item.get_mut_size().set_height(next_h);
                        }
                        any_main_resized = true;
                    }
                }
            } else if !wrap_enabled && has_main_cap && used_main > main_avail + 0.5 {
                line_deps |= if is_row {
                    LAYOUT_DEP_AVAIL_W
                } else {
                    LAYOUT_DEP_AVAIL_H
                };
                let mut rem_overflow: f32 = used_main - main_avail;
                for _ in 0..4usize {
                    if rem_overflow <= 0.05 {
                        break;
                    }
                    let mut weighted_sum: f32 = 0.0;
                    for item in line_items.iter() {
                        let cur_main: f32 = if is_row {
                            item.get_size().get_width()
                        } else {
                            item.get_size().get_height()
                        };
                        if item.get_flex_shrink() > 0.0 && cur_main > item.get_min_main() + 0.05 {
                            weighted_sum += item.get_flex_shrink() * cur_main.max(1.0);
                        }
                    }
                    if weighted_sum <= 0.0 {
                        break;
                    }
                    let pass_overflow: f32 = rem_overflow;
                    let mut absorbed: f32 = 0.0;
                    for item in line_items.iter_mut() {
                        let cur_main: f32 = if is_row {
                            item.get_size().get_width()
                        } else {
                            item.get_size().get_height()
                        };
                        let min_m: f32 = item.get_min_main();
                        let shrink_f: f32 = item.get_flex_shrink();
                        if shrink_f > 0.0 && cur_main > min_m + 0.05 {
                            let weight_val: f32 = shrink_f * cur_main.max(1.0);
                            let raw_cut: f32 = pass_overflow * (weight_val / weighted_sum);
                            let next_main: f32 = (cur_main - raw_cut).max(min_m);
                            let cut: f32 = cur_main - next_main;
                            if cut > 0.01 {
                                if is_row {
                                    item.get_mut_size().set_width(next_main);
                                } else {
                                    item.get_mut_size().set_height(next_main);
                                }
                                let next_flags: u16 = item.get_flags() | FLEX_ITEM_MAIN_SHRUNK;
                                let _: &mut ParallelFlexItem = item.set_flags(next_flags);
                                absorbed += cut;
                                any_main_resized = true;
                                line_shrunk = true;
                            }
                        }
                    }
                    if absorbed <= 0.01 {
                        break;
                    }
                    rem_overflow = (rem_overflow - absorbed).max(0.0);
                }
            }
            if total_grow > 0.0 || any_main_resized {
                for item in line_items.iter_mut() {
                    let resized_item: bool = item.get_flex_grow() > 0.0
                        || (item.get_flags() & FLEX_ITEM_MAIN_SHRUNK) != 0;
                    let auto_cross: bool = resized_item
                        && if is_row {
                            (item.get_flags() & FLEX_ITEM_HEIGHT_AUTO) != 0
                        } else {
                            (item.get_flags() & FLEX_ITEM_WIDTH_AUTO) != 0
                        };
                    if auto_cross {
                        let (probe_sp, stretch_deps): (AvailableSpace, u8) =
                            build_flex_pass2_reprobe_space(
                                ctx,
                                item.get_size(),
                                item.get_align_self(),
                                item.get_flags(),
                                item.get_margin(),
                            );
                        line_deps |= stretch_deps;
                        let (measured, c_deps, c_min_aw): (Size, u8, f32) = Self::solve_node_serial(
                            soa,
                            output_view,
                            scratch,
                            item.get_bfs_index(),
                            probe_sp,
                            LayoutRunMode::ComputeSize,
                        );
                        line_deps |= c_deps;
                        if c_min_aw > 0.0 {
                            line_min_aw =
                                line_min_aw.max(c_min_aw + item.get_margin().horizontal());
                        }
                        if is_row {
                            item.get_mut_size().set_height(measured.get_height());
                        } else {
                            item.get_mut_size().set_width(measured.get_width());
                        }
                    }
                }
            }
            let mut sum_main: f32 = gaps_total;
            let mut max_cross: f32 = 0.0;
            for item in line_items.iter() {
                if is_row {
                    sum_main += item.get_size().get_width() + item.get_margin().horizontal();
                    max_cross =
                        max_cross.max(item.get_size().get_height() + item.get_margin().vertical());
                } else {
                    sum_main += item.get_size().get_height() + item.get_margin().vertical();
                    max_cross =
                        max_cross.max(item.get_size().get_width() + item.get_margin().horizontal());
                }
            }
            (sum_main, max_cross)
        };
        (
            final_used_main,
            line_cross,
            line_deps,
            line_min_aw,
            line_shrunk,
            effective_main_avail,
        )
    }

    /// Serial worker Flexbox solver operating on `scratch.flow_scratch[flow_start..flow_end]`.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `&mut WorkerLayoutScratch` - Exclusive lane scratch buffers.
    /// - `(usize, usize)` - Slice bounds into `scratch.flow_scratch`.
    /// - `ContainerFrame` - Container constraints and origin.
    /// - `FlexDirection` - Main-axis direction.
    /// - `(bool, bool, LayoutRunMode)` - Tuple `(single_pass_ok, apply_reverse, mode)`.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)`: Aggregate flex content dimensions, dependency mask, and invariant width.
    fn solve_flex_serial(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        direction: FlexDirection,
        mode_flags: (bool, bool, LayoutRunMode),
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        let (single_pass_ok, apply_reverse, mode): (bool, bool, LayoutRunMode) = mode_flags;
        let count_all: usize = flow_end.saturating_sub(flow_start);
        if count_all == 0 {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let is_row: bool = matches!(direction, FlexDirection::Row | FlexDirection::RowReverse);
        let is_reverse: bool = matches!(
            direction,
            FlexDirection::RowReverse | FlexDirection::ColumnReverse
        );
        let main_gap: f32 = if is_row {
            parent_layout.get_column_gap()
        } else {
            parent_layout.get_row_gap()
        };
        let cross_gap: f32 = if is_row {
            parent_layout.get_row_gap()
        } else {
            parent_layout.get_column_gap()
        };
        let main_avail: f32 = if is_row {
            inner_avail.get_width()
        } else {
            inner_avail.get_height()
        };
        let cross_avail: f32 = if is_row {
            inner_avail.get_height()
        } else {
            inner_avail.get_width()
        };
        if apply_reverse && is_reverse {
            scratch.flow_scratch[flow_start..flow_end].reverse();
        }
        let wrap_enabled: bool = parent_layout.get_flex_wrap() == FlexWrap::Wrap;
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let node_kinds: &[SoaNodeKindTag] = soa.get_node_kinds().as_slice();
        let text_styles: &[TextStyle] = soa.get_text_styles().as_slice();
        if single_pass_ok {
            let parent_align: AlignItems = parent_layout.get_align_items();
            let mut main_cursor: f32 = 0.0;
            let mut max_cross: f32 = 0.0;
            let mut agg_deps: u8 = LAYOUT_DEP_NONE;
            let mut agg_min_aw: f32 = 0.0;
            let records_start: usize = scratch.flex_items_scratch.len();
            for offset in 0..count_all {
                let child_bfs: u32 = scratch.flow_scratch[flow_start + offset];
                let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
                let child_layout: LayoutStyle = layout_styles[arena_idx];
                let margin: Edges = child_layout.get_margin();
                let align: AlignItems =
                    resolve_align_self(child_layout.get_align_self(), parent_align);
                let (pos_x, pos_y): (f32, f32) = if is_row {
                    (
                        content_origin.get_x() + main_cursor + margin.get_left(),
                        content_origin.get_y() + margin.get_top(),
                    )
                } else {
                    (
                        content_origin.get_x() + margin.get_left(),
                        content_origin.get_y() + main_cursor + margin.get_top(),
                    )
                };
                let stretch_w: bool = !is_row
                    && align == AlignItems::Stretch
                    && child_layout.get_width() == Length::Auto;
                let stretch_h: bool = is_row
                    && align == AlignItems::Stretch
                    && child_layout.get_height() == Length::Auto;
                if stretch_w {
                    agg_deps |= LAYOUT_DEP_AVAIL_W;
                }
                if stretch_h {
                    agg_deps |= LAYOUT_DEP_AVAIL_H;
                }
                let space_w: f32 = if stretch_w {
                    (inner_avail.get_width() - margin.horizontal()).max(0.0)
                } else {
                    inner_avail.get_width()
                };
                let space_h: f32 = if stretch_h {
                    (inner_avail.get_height() - margin.vertical()).max(0.0)
                } else {
                    inner_avail.get_height()
                };
                let final_space: AvailableSpace =
                    AvailableSpace::new(space_w, space_h, viewport, pos_x, pos_y)
                        .with_stretch(stretch_w, stretch_h);
                let (placed, c_deps, c_min_aw): (Size, u8, f32) = Self::solve_node_serial(
                    soa,
                    output_view,
                    scratch,
                    child_bfs,
                    final_space,
                    mode,
                );
                agg_deps |= c_deps;
                if c_min_aw > 0.0 {
                    agg_min_aw = agg_min_aw.max(c_min_aw + margin.horizontal());
                }
                let target_w: f32 = if stretch_w {
                    space_w.max(placed.get_width())
                } else {
                    placed.get_width()
                };
                let target_h: f32 = if stretch_h {
                    space_h.max(placed.get_height())
                } else {
                    placed.get_height()
                };
                if mode == LayoutRunMode::PerformLayout {
                    if (stretch_w && target_w > placed.get_width() + 0.01)
                        || (stretch_h && target_h > placed.get_height() + 0.01)
                    {
                        Self::apply_post_stretch(
                            soa,
                            output_view,
                            arena_idx,
                            Some(target_w),
                            Some(target_h),
                        );
                    }
                    if stretch_w {
                        scratch.flex_items_scratch.push(ParallelFlexItem::new(
                            child_bfs,
                            Size::new(target_w, target_h),
                            margin,
                            AlignSelf::Stretch,
                            child_layout.get_overflow(),
                            0,
                        ));
                    }
                }
                if is_row {
                    main_cursor += target_w + margin.horizontal();
                    max_cross = max_cross.max(target_h + margin.vertical());
                } else {
                    main_cursor += target_h + margin.vertical();
                    max_cross = max_cross.max(target_w + margin.horizontal());
                }
                if offset + 1 < count_all {
                    main_cursor += main_gap;
                }
            }
            let records_end: usize = scratch.flex_items_scratch.len();
            if mode == LayoutRunMode::PerformLayout
                && records_end > records_start
                && max_cross > cross_avail + 0.5
            {
                for &rec in &scratch.flex_items_scratch[records_start..records_end] {
                    let arena_idx: usize = bfs_to_arena[rec.get_bfs_index() as usize] as usize;
                    let widened: f32 =
                        (max_cross - rec.get_margin().horizontal()).max(rec.get_size().get_width());
                    Self::apply_post_stretch(soa, output_view, arena_idx, Some(widened), None);
                }
            }
            scratch.flex_items_scratch.truncate(records_start);
            let out_size: Size = if is_row {
                Size::new(main_cursor, max_cross)
            } else {
                Size::new(max_cross, main_cursor)
            };
            return (out_size, agg_deps, agg_min_aw);
        }
        let items_start: usize = scratch.flex_items_scratch.len();
        let mut total_grow: f32 = 0.0;
        let mut single_line_main: f32 = 0.0;
        let mut single_line_cross: f32 = 0.0;
        let mut pass1_deps: u8 = LAYOUT_DEP_NONE;
        let mut pass1_min_aw: f32 = 0.0;
        let has_definite_main: bool = flex_container_has_definite_main(frame, is_row);
        for flow_idx in flow_start..flow_end {
            let child_bfs: u32 = scratch.flow_scratch[flow_idx];
            let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
            let (mut rec, meta, dep_bits): (ParallelFlexItem, PreparedFlexItemMeta, u8) =
                Self::prepare_flex_item(
                    child_bfs,
                    layout_styles[arena_idx],
                    node_kinds[arena_idx],
                    text_styles[arena_idx],
                    (
                        is_row,
                        wrap_enabled,
                        has_definite_main,
                        main_avail,
                        cross_avail,
                        viewport,
                    ),
                );
            pass1_deps |= dep_bits;
            total_grow += rec.get_flex_grow();
            let mut child_size: Size = if let Some(zb) = meta.zero_basis_size {
                zb
            } else {
                let (probe_space, stretch_deps): (AvailableSpace, u8) =
                    build_flex_pass1_probe_space(
                        frame,
                        is_row,
                        wrap_enabled,
                        rec.get_align_self(),
                        rec.get_flags(),
                        rec.get_margin(),
                    );
                pass1_deps |= stretch_deps;
                let (measured, c_deps, c_min_aw): (Size, u8, f32) = Self::solve_node_serial(
                    soa,
                    output_view,
                    scratch,
                    child_bfs,
                    probe_space,
                    LayoutRunMode::ComputeSize,
                );
                pass1_deps |= c_deps;
                if c_min_aw > 0.0 {
                    pass1_min_aw = pass1_min_aw.max(c_min_aw + rec.get_margin().horizontal());
                }
                measured
            };
            if let Some(basis_raw) = meta.explicit_basis_main
                && meta.zero_basis_size.is_none()
            {
                let mut clamped_basis: f32 = basis_raw.max(meta.explicit_min_main.unwrap_or(0.0));
                if let Some(max_bound) = meta.explicit_max_main {
                    clamped_basis = clamped_basis.min(max_bound);
                }
                if is_row {
                    child_size.set_width(clamped_basis);
                } else {
                    child_size.set_height(clamped_basis);
                }
            }
            let resolved_min_main: f32 =
                resolve_flex_item_min_main(meta, rec.get_overflow(), is_row, child_size);
            let _: &mut ParallelFlexItem = rec.set_min_main(resolved_min_main).set_size(child_size);
            if !wrap_enabled {
                if is_row {
                    single_line_main += child_size.get_width() + rec.get_margin().horizontal();
                    single_line_cross = single_line_cross
                        .max(child_size.get_height() + rec.get_margin().vertical());
                } else {
                    single_line_main += child_size.get_height() + rec.get_margin().vertical();
                    single_line_cross = single_line_cross
                        .max(child_size.get_width() + rec.get_margin().horizontal());
                }
            }
            scratch.flex_items_scratch.push(rec);
        }
        let items_end: usize = scratch.flex_items_scratch.len();
        if !wrap_enabled {
            let mut line_ctx: FlexLineContext = FlexLineContext::new(
                frame,
                is_row,
                main_gap,
                main_avail,
                cross_avail,
                total_grow,
                mode,
            );
            let _: &mut FlexLineContext = line_ctx.set_line_count(1);
            let (line_size, line_deps, line_min_aw): (Size, u8, f32) = Self::solve_flex_line_serial(
                soa,
                output_view,
                scratch,
                (items_start, items_end),
                0.0,
                Some((single_line_main, single_line_cross)),
                line_ctx,
            );
            scratch.flex_items_scratch.truncate(items_start);
            return (
                line_size,
                pass1_deps | line_deps,
                pass1_min_aw.max(line_min_aw),
            );
        }
        let lines_start: usize = scratch.flex_lines_scratch.len();
        let mut cur_line_start: usize = items_start;
        let mut line_main: f32 = 0.0;
        for item_idx in items_start..items_end {
            let item: ParallelFlexItem = scratch.flex_items_scratch[item_idx];
            let item_main: f32 = if is_row {
                item.get_size().get_width() + item.get_margin().horizontal()
            } else {
                item.get_size().get_height() + item.get_margin().vertical()
            };
            let line_empty: bool = item_idx == cur_line_start;
            let needed: f32 = if line_empty {
                item_main
            } else {
                line_main + main_gap + item_main
            };
            if !line_empty && needed > main_avail && main_avail > 0.0 {
                scratch.flex_lines_scratch.push((cur_line_start, item_idx));
                cur_line_start = item_idx;
                line_main = item_main;
            } else {
                line_main = needed;
            }
        }
        if cur_line_start < items_end {
            scratch.flex_lines_scratch.push((cur_line_start, items_end));
        }
        let lines_end: usize = scratch.flex_lines_scratch.len();
        let line_count: usize = lines_end.saturating_sub(lines_start);
        let mut cross_cursor: f32 = 0.0;
        let mut max_main_extent: f32 = 0.0;
        let mut wrap_deps: u8 = pass1_deps;
        let mut wrap_min_aw: f32 = pass1_min_aw;
        if is_row {
            if line_count > 1 {
                wrap_deps |= LAYOUT_DEP_AVAIL_W;
            } else {
                wrap_min_aw = wrap_min_aw.max(line_main + 0.5);
            }
        } else {
            wrap_deps |= LAYOUT_DEP_AVAIL_H;
        }
        for line_offset in 0..line_count {
            let line_range: (usize, usize) = scratch.flex_lines_scratch[lines_start + line_offset];
            let mut line_grow: f32 = 0.0;
            for item in &scratch.flex_items_scratch[line_range.0..line_range.1] {
                line_grow += item.get_flex_grow();
            }
            let mut line_ctx: FlexLineContext = FlexLineContext::new(
                frame,
                is_row,
                main_gap,
                main_avail,
                cross_avail,
                line_grow,
                mode,
            );
            let _: &mut FlexLineContext =
                line_ctx.set_wrap_enabled(true).set_line_count(line_count);
            let (line_size, l_deps, l_min_aw): (Size, u8, f32) = Self::solve_flex_line_serial(
                soa,
                output_view,
                scratch,
                line_range,
                cross_cursor,
                None,
                line_ctx,
            );
            wrap_deps |= l_deps;
            wrap_min_aw = wrap_min_aw.max(l_min_aw);
            if is_row {
                max_main_extent = max_main_extent.max(line_size.get_width());
                cross_cursor += line_size.get_height();
            } else {
                max_main_extent = max_main_extent.max(line_size.get_height());
                cross_cursor += line_size.get_width();
            }
            if line_offset + 1 < line_count {
                cross_cursor += cross_gap;
            }
        }
        scratch.flex_lines_scratch.truncate(lines_start);
        scratch.flex_items_scratch.truncate(items_start);
        let wrapped_main: f32 = if is_row && line_count > 1 {
            max_main_extent.max(main_avail)
        } else {
            max_main_extent
        };
        let out_size: Size = if is_row {
            Size::new(wrapped_main, cross_cursor)
        } else {
            Size::new(cross_cursor, max_main_extent)
        };
        (out_size, wrap_deps, wrap_min_aw)
    }

    /// Serial worker flex line placement matching `LayoutEngine::layout_flex_line` bit-for-bit.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `&mut WorkerLayoutScratch` - Exclusive lane scratch buffers.
    /// - `(usize, usize)` - Slice bounds into `scratch.flex_items_scratch`.
    /// - `f32` - Cross-axis cursor offset.
    /// - `Option<(f32, f32)>` - Optional pre-accumulated `(items_main, line_cross)`.
    /// - `FlexLineContext` - Shared flex line context.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Line dimensions, dependency mask, and invariant width.
    fn solve_flex_line_serial(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        line_range: (usize, usize),
        cross_cursor: f32,
        precomputed: Option<(f32, f32)>,
        ctx: FlexLineContext,
    ) -> (Size, u8, f32) {
        let (line_start, line_end): (usize, usize) = line_range;
        let mut local_items: Vec<ParallelFlexItem> =
            scratch.line_items_pool.pop().unwrap_or_default();
        local_items.clear();
        local_items.extend_from_slice(&scratch.flex_items_scratch[line_start..line_end]);
        let (
            final_used_main,
            line_cross,
            line_deps,
            line_min_aw,
            line_shrunk,
            effective_main_avail,
        ): (f32, f32, u8, f32, bool, f32) = Self::resolve_flex_line_sizes(
            soa,
            output_view,
            scratch,
            local_items.as_mut_slice(),
            precomputed,
            ctx,
        );
        let is_row: bool = ctx.get_is_row();
        let mode: LayoutRunMode = ctx.get_mode();
        if mode == LayoutRunMode::ComputeSize {
            local_items.clear();
            scratch.line_items_pool.push(local_items);
            let sz: Size = if is_row {
                Size::new(final_used_main, line_cross)
            } else {
                Size::new(line_cross, final_used_main)
            };
            return (sz, line_deps, line_min_aw);
        }
        let frame: ContainerFrame = ctx.get_frame();
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let main_gap: f32 = ctx.get_main_gap();
        let cross_avail: f32 = ctx.get_cross_avail();
        let wrap_enabled: bool = ctx.get_wrap_enabled();
        let line_count: usize = ctx.get_line_count();
        let count: usize = local_items.len();
        let rem: f32 = (effective_main_avail - final_used_main).max(0.0);
        let (mut main_cursor, extra_step): (f32, f32) = match parent_layout.get_justify_content() {
            JustifyContent::Start => (0.0, 0.0),
            JustifyContent::Center => (rem * 0.5, 0.0),
            JustifyContent::End => (rem, 0.0),
            JustifyContent::SpaceBetween => {
                if count > 1 {
                    (0.0, rem / ((count - 1) as f32))
                } else {
                    (0.0, 0.0)
                }
            }
            JustifyContent::SpaceAround => {
                let slot: f32 = rem / (count.max(1) as f32);
                (slot * 0.5, slot)
            }
            JustifyContent::SpaceEvenly => {
                let slot: f32 = rem / ((count + 1) as f32);
                (slot, slot)
            }
        };
        let min_cross: f32 = if is_row {
            frame.get_min_inner_size().get_height()
        } else {
            frame.get_min_inner_size().get_width()
        };
        let definite_cross: bool = !is_row || frame.get_definite_height();
        let effective_line_cross: f32 = if line_count == 1 {
            let floor_cross: f32 = if definite_cross && (!wrap_enabled || is_row) {
                cross_avail.max(min_cross)
            } else {
                min_cross
            };
            line_cross.max(floor_cross)
        } else {
            line_cross
        };
        let mut actual_line_cross: f32 = line_cross;
        let parent_align: AlignItems = parent_layout.get_align_items();
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        for (idx, rec) in local_items.iter().copied().enumerate() {
            let child_bfs: u32 = rec.get_bfs_index();
            let child_size: Size = rec.get_size();
            let margin: Edges = rec.get_margin();
            let width_auto: bool = (rec.get_flags() & FLEX_ITEM_WIDTH_AUTO) != 0;
            let height_auto: bool = (rec.get_flags() & FLEX_ITEM_HEIGHT_AUTO) != 0;
            let width_fit_content: bool = (rec.get_flags() & FLEX_ITEM_WIDTH_FIT_CONTENT) != 0;
            let height_fit_content: bool = (rec.get_flags() & FLEX_ITEM_HEIGHT_FIT_CONTENT) != 0;
            let item_cross: f32 = if is_row {
                child_size.get_height()
            } else {
                child_size.get_width()
            };
            let align: AlignItems = resolve_align_self(rec.get_align_self(), parent_align);
            let avail_item_cross: f32 = (effective_line_cross
                - if is_row {
                    margin.vertical()
                } else {
                    margin.horizontal()
                })
            .max(0.0);
            let cross_offset: f32 = match align {
                AlignItems::Start | AlignItems::Stretch => 0.0,
                AlignItems::Center => ((avail_item_cross - item_cross) * 0.5).max(0.0),
                AlignItems::End => (avail_item_cross - item_cross).max(0.0),
                AlignItems::Baseline => {
                    if is_row {
                        let bfs_to_arena_b: &[u32] =
                            soa.get_topology().get_bfs_to_arena().as_slice();
                        let text_styles_b: &[TextStyle] = soa.get_text_styles().as_slice();
                        let layout_styles_b: &[LayoutStyle] = soa.get_layout_styles().as_slice();
                        let node_kinds_b: &[SoaNodeKindTag] = soa.get_node_kinds().as_slice();
                        let mut max_bl: f32 = 0.0;
                        for &b_rec in local_items.iter().take(count) {
                            if resolve_align_self(b_rec.get_align_self(), parent_align)
                                == AlignItems::Baseline
                            {
                                let b_arena: usize =
                                    bfs_to_arena_b[b_rec.get_bfs_index() as usize] as usize;
                                let b_is_text: bool = matches!(
                                    node_kinds_b[b_arena],
                                    SoaNodeKindTag::Text | SoaNodeKindTag::Input
                                );
                                let bl: f32 = estimate_baseline_from_text_style(
                                    &text_styles_b[b_arena],
                                    layout_styles_b[b_arena].get_padding().get_top(),
                                    b_rec.get_size().get_height(),
                                    b_is_text,
                                );
                                max_bl = max_bl.max(bl + b_rec.get_margin().get_top());
                            }
                        }
                        let cur_arena: usize = bfs_to_arena_b[child_bfs as usize] as usize;
                        let cur_is_text: bool = matches!(
                            node_kinds_b[cur_arena],
                            SoaNodeKindTag::Text | SoaNodeKindTag::Input
                        );
                        let cur_bl: f32 = estimate_baseline_from_text_style(
                            &text_styles_b[cur_arena],
                            layout_styles_b[cur_arena].get_padding().get_top(),
                            item_cross,
                            cur_is_text,
                        );
                        (max_bl - (cur_bl + margin.get_top())).max(0.0)
                    } else {
                        0.0
                    }
                }
            };
            let main_resized_item: bool = rec.get_flex_grow() > 0.0 || line_shrunk;
            let auto_cross_grow: bool = main_resized_item
                && align != AlignItems::Stretch
                && if is_row { height_auto } else { width_auto };
            let target_w: f32 = if !is_row && align == AlignItems::Stretch && width_auto {
                avail_item_cross.max(child_size.get_width())
            } else {
                child_size.get_width()
            };
            let target_h: f32 = if is_row && align == AlignItems::Stretch && height_auto {
                avail_item_cross.max(child_size.get_height())
            } else {
                child_size.get_height()
            };
            let (pos_x, pos_y): (f32, f32) = if is_row {
                (
                    content_origin.get_x() + main_cursor + margin.get_left(),
                    content_origin.get_y() + cross_cursor + cross_offset + margin.get_top(),
                )
            } else {
                (
                    content_origin.get_x() + cross_cursor + cross_offset + margin.get_left(),
                    content_origin.get_y() + main_cursor + margin.get_top(),
                )
            };
            let item_resized_main: bool =
                rec.get_flex_grow() > 0.0 || (rec.get_flags() & FLEX_ITEM_MAIN_SHRUNK) != 0;
            let stretch_child_w: bool = !(auto_cross_grow && !is_row)
                && ((!is_row && align == AlignItems::Stretch && width_auto)
                    || (is_row && main_resized_item && width_auto)
                    || (is_row && item_resized_main && width_fit_content));
            let stretch_child_h: bool = !(auto_cross_grow && is_row)
                && ((is_row && align == AlignItems::Stretch && height_auto)
                    || (!is_row && main_resized_item && height_auto)
                    || (!is_row && item_resized_main && height_fit_content));
            let space_w: f32 =
                if !stretch_child_w && (rec.get_flags() & FLEX_ITEM_WIDTH_PERCENT) != 0 {
                    inner_avail.get_width()
                } else if auto_cross_grow && !is_row {
                    (cross_avail - margin.horizontal()).max(0.0)
                } else {
                    target_w
                };
            let space_h: f32 =
                if !stretch_child_h && (rec.get_flags() & FLEX_ITEM_HEIGHT_PERCENT) != 0 {
                    inner_avail.get_height()
                } else if auto_cross_grow && is_row {
                    cross_avail
                } else {
                    target_h
                };
            let final_space: AvailableSpace =
                AvailableSpace::new(space_w, space_h, viewport, pos_x, pos_y)
                    .with_stretch(stretch_child_w, stretch_child_h);
            let (placed_final, _, _): (Size, u8, f32) = Self::solve_node_serial(
                soa,
                output_view,
                scratch,
                child_bfs,
                final_space,
                LayoutRunMode::PerformLayout,
            );
            if auto_cross_grow && matches!(align, AlignItems::Center | AlignItems::End) {
                let actual_item_cross: f32 = if is_row {
                    placed_final.get_height()
                } else {
                    placed_final.get_width()
                };
                let refined_offset: f32 = match align {
                    AlignItems::Center => ((avail_item_cross - actual_item_cross) * 0.5).max(0.0),
                    AlignItems::End => (avail_item_cross - actual_item_cross).max(0.0),
                    AlignItems::Start | AlignItems::Stretch | AlignItems::Baseline => cross_offset,
                };
                let delta_cross: f32 = refined_offset - cross_offset;
                if delta_cross.abs() > 0.001 {
                    let (dx, dy): (f32, f32) = if is_row {
                        (0.0, delta_cross)
                    } else {
                        (delta_cross, 0.0)
                    };
                    Self::translate_subtree_bfs(soa, output_view, scratch, child_bfs, dx, dy);
                }
            }
            let is_clipped: bool =
                matches!(rec.get_overflow(), Overflow::Hidden | Overflow::Scroll);
            let (desired_w, desired_h): (f32, f32) = if auto_cross_grow {
                if is_row {
                    actual_line_cross =
                        actual_line_cross.max(placed_final.get_height() + margin.vertical());
                    (target_w, placed_final.get_height())
                } else {
                    actual_line_cross =
                        actual_line_cross.max(placed_final.get_width() + margin.horizontal());
                    (placed_final.get_width(), target_h)
                }
            } else if is_clipped || main_resized_item {
                (target_w, target_h)
            } else {
                (
                    target_w.max(placed_final.get_width()),
                    target_h.max(placed_final.get_height()),
                )
            };
            let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
            // SAFETY: Worker owns `arena_idx` exclusively.
            let cur_bounds: Rect = unsafe { output_view.read_box(arena_idx) }.get_bounds();
            if (cur_bounds.get_width() - desired_w).abs() > 0.001
                || (cur_bounds.get_height() - desired_h).abs() > 0.001
            {
                Self::apply_post_stretch(
                    soa,
                    output_view,
                    arena_idx,
                    Some(desired_w),
                    Some(desired_h),
                );
            }
            let advance: f32 = if is_row {
                target_w + margin.horizontal()
            } else {
                target_h + margin.vertical()
            };
            main_cursor += advance;
            if idx + 1 < count {
                main_cursor += main_gap + extra_step;
            }
        }
        local_items.clear();
        scratch.line_items_pool.push(local_items);
        let sz: Size = if is_row {
            Size::new(final_used_main, actual_line_cross)
        } else {
            Size::new(actual_line_cross, final_used_main)
        };
        (sz, line_deps, line_min_aw)
    }

    /// Serial worker CSS Grid solver matching `LayoutEngine::layout_grid` bit-for-bit.
    ///
    /// # Arguments
    ///
    /// - `&SceneLayoutSoa` - Read-only layout SoA.
    /// - `DisjointOutputView` - Disjoint arena output writer.
    /// - `&mut WorkerLayoutScratch` - Exclusive lane scratch buffers.
    /// - `(usize, usize)` - Slice bounds into `scratch.flow_scratch`.
    /// - `ContainerFrame` - Grid container constraints and origin.
    /// - `LayoutRunMode` - `ComputeSize` or `PerformLayout`.
    ///
    /// # Returns
    ///
    /// - `(Size, u8, f32)` - Aggregate grid dimensions, dependency mask, and invariant width.
    fn solve_grid_serial(
        soa: &SceneLayoutSoa,
        output_view: DisjointOutputView,
        scratch: &mut WorkerLayoutScratch,
        flow_range: (usize, usize),
        frame: ContainerFrame,
        mode: LayoutRunMode,
    ) -> (Size, u8, f32) {
        let (flow_start, flow_end): (usize, usize) = flow_range;
        if flow_start >= flow_end {
            return (Size::default(), LAYOUT_DEP_NONE, 0.0);
        }
        let parent_layout: LayoutStyle = frame.get_parent_layout();
        let inner_avail: Size = frame.get_inner_avail();
        let viewport: Size = frame.get_viewport();
        let content_origin: Point = frame.get_content_origin();
        let metrics: GridTrackMetrics =
            GridTrackMetrics::from_layout(parent_layout, inner_avail.get_width());
        let cols: usize = metrics.col_count();
        let row_gap: f32 = parent_layout.get_row_gap();
        let origin_x: f32 = content_origin.get_x();
        let origin_y: f32 = content_origin.get_y();
        let inner_h: f32 = inner_avail.get_height();
        let bfs_to_arena: &[u32] = soa.get_topology().get_bfs_to_arena().as_slice();
        let layout_styles: &[LayoutStyle] = soa.get_layout_styles().as_slice();
        let mut y_cursor: f32 = 0.0;
        let mut idx: usize = flow_start;
        let mut grid_deps: u8 = LAYOUT_DEP_AVAIL_W;
        while idx < flow_end {
            let mut row_end: usize = idx;
            let mut col_cursor: usize = 0;
            let mut row_h: f32 = 0.0;
            let mut min_row_h: f32 = f32::INFINITY;
            let pos_y: f32 = origin_y + y_cursor;
            while row_end < flow_end {
                let child_bfs: u32 = scratch.flow_scratch[row_end];
                let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
                let c_layout: LayoutStyle = layout_styles[arena_idx];
                let span: usize = (c_layout.get_grid_col_span() as usize).clamp(1, cols);
                if col_cursor > 0 && col_cursor + span > cols {
                    break;
                }
                let auto_w: bool = c_layout.get_width() == Length::Auto;
                let cell_w: f32 = metrics.span_width(col_cursor, span);
                let col_off: f32 = metrics.col_offset(col_cursor);
                let pos_x: f32 = if parent_layout.get_direction() == LayoutDirection::Rtl {
                    origin_x + (inner_avail.get_width() - col_off - cell_w).max(0.0)
                } else {
                    origin_x + col_off
                };
                let cell_space: AvailableSpace =
                    AvailableSpace::new(cell_w, inner_h, viewport, pos_x, pos_y)
                        .with_stretch(auto_w, false);
                let (child_size, c_deps, _): (Size, u8, f32) =
                    Self::solve_node_serial(soa, output_view, scratch, child_bfs, cell_space, mode);
                grid_deps |= c_deps;
                if mode == LayoutRunMode::PerformLayout
                    && (child_size.get_width() - cell_w).abs() > 0.001
                {
                    Self::apply_post_stretch(soa, output_view, arena_idx, Some(cell_w), None);
                }
                let child_h: f32 = child_size.get_height();
                row_h = row_h.max(child_h);
                min_row_h = min_row_h.min(child_h);
                col_cursor += span;
                row_end += 1;
                if col_cursor >= cols {
                    break;
                }
            }
            if mode == LayoutRunMode::PerformLayout && row_end - idx > 1 && min_row_h < row_h {
                for &child_bfs in &scratch.flow_scratch[idx..row_end] {
                    let arena_idx: usize = bfs_to_arena[child_bfs as usize] as usize;
                    // SAFETY: Worker owns `arena_idx` exclusively.
                    let cur_h: f32 = unsafe { output_view.read_box(arena_idx) }
                        .get_bounds()
                        .get_height();
                    if cur_h < row_h {
                        Self::apply_post_stretch(soa, output_view, arena_idx, None, Some(row_h));
                    }
                }
            }
            y_cursor += row_h;
            if row_end < flow_end {
                y_cursor += row_gap;
            }
            idx = row_end;
        }
        (Size::new(inner_avail.get_width(), y_cursor), grid_deps, 0.0)
    }
}

/// Extended static associated API wrappers on `ParallelLayoutSolver`.
impl ParallelLayoutSolver {
    /// Translates `LayoutBox` bounds and content bounds for all arena slots listed in `arena_indices` using SIMD 4-lane vector ops.
    ///
    /// # Arguments
    ///
    /// - `&mut [LayoutBox]` - Arena-indexed layout box slice.
    /// - `&[u32]` - Arena indices belonging to the shifted subtree.
    /// - `f32` - Horizontal translation delta in logical pixels.
    /// - `f32` - Vertical translation delta in logical pixels.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of layout boxes translated.
    pub fn simd_translate_subtree_4x(
        boxes: &mut [LayoutBox],
        arena_indices: &[u32],
        delta_x: f32,
        delta_y: f32,
    ) -> usize {
        simd_translate_subtree_4x(boxes, arena_indices, delta_x, delta_y)
    }

    /// Translates a contiguous slice of `[x, y, width, height]` rectangles by `(delta_x, delta_y)` in SIMD 4-rect unrolled batches.
    ///
    /// # Arguments
    ///
    /// - `&mut [[f32; 4]]` - Contiguous rectangle array (`[x, y, width, height]`).
    /// - `f32` - Horizontal translation delta.
    /// - `f32` - Vertical translation delta.
    pub fn simd_translate_rects_contiguous_4x(rects: &mut [[f32; 4]], delta_x: f32, delta_y: f32) {
        simd_translate_rects_contiguous_4x(rects, delta_x, delta_y)
    }

    /// Evaluates 4 candidate `[x, y, width, height]` rectangles against `clip_rect` (`[x0, y0, x1, y1]`) and returns a 4-bit culled mask.
    ///
    /// # Arguments
    ///
    /// - `&[[f32; 4]; 4]` - Four physical bounding rectangles `[x, y, width, height]`.
    /// - `[f32; 4]` - Active scissor bounds `[clip_x0, clip_y0, clip_x1, clip_y1]`.
    ///
    /// # Returns
    ///
    /// - `u8` - Bitmask where bit `lane` (`0..4`) is `1` when rectangle `lane` is completely culled.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    pub fn simd_cull_mask_4x(rects: &[[f32; 4]; 4], clip_rect: [f32; 4]) -> u8 {
        simd_cull_mask_4x(rects, clip_rect)
    }

    /// Performs 4-wide SIMD frustum culling against `clip_rect` and packs surviving entries directly into 64-byte `GpuPrimitiveInstance`s.
    ///
    /// # Arguments
    ///
    /// - `&[[f32; 4]]` - Physical bounding rectangles `[x, y, width, height]`.
    /// - `&[GpuVisualStyleInput]` - Matching visual descriptors parallel to `rects`.
    /// - `[f32; 4]` - Active scissor bounds `[clip_x0, clip_y0, clip_x1, clip_y1]`.
    /// - `&mut Vec<GpuPrimitiveInstance>` - Destination packed 64-byte GPU primitive buffer.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of visible primitives emitted into `out_instances`.
    pub fn simd_cull_pack_primitives_4x(
        rects: &[[f32; 4]],
        visuals: &[GpuVisualStyleInput],
        clip_rect: [f32; 4],
        out_instances: &mut Vec<GpuPrimitiveInstance>,
    ) -> usize {
        simd_cull_pack_primitives_4x(rects, visuals, clip_rect, out_instances)
    }
}
