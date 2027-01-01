use super::*;

/// Persistent work-stealing multi-core band dispatcher delegating to `EngineWorkerPool`.
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`BandWorkerPool`].
impl BandWorkerPool {
    /// Creates a band dispatcher owning only reusable horizontal task scratch buffers on top of `EngineWorkerPool`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized band dispatcher.
    #[must_use]
    pub(crate) fn new() -> Self {
        let initial_cap: usize = ENGINE_WORKER_MAX_THREADS.saturating_mul(2);
        Self {
            dispatch_tasks: RwLock::new(BandDispatchScratch {
                tasks: Vec::with_capacity(initial_cap),
                diff_counts: Vec::with_capacity(initial_cap + 1),
                bin_cursors: Vec::with_capacity(initial_cap),
                bin_cmds: Vec::new(),
            }),
        }
    }

    /// Executes a contiguous horizontal framebuffer slice serially on the calling thread with optional cached backdrop restore.
    ///
    /// # Arguments
    ///
    /// - `(&mut [u8], u32, u32, u32, usize)` - Tuple `(pixels, width, y_offset, height, start_byte_offset)`.
    /// - `&[DrawCommand]` - Display list commands.
    /// - `&[PreppedCommand]` - Pre-clipped command table.
    /// - `BandAuxSlices<'_>` - Pre-positioned glyphs, caret rects, rounded clips, and cached quadrant masks.
    /// - `&GlyphAtlas` - Shared read-only glyph atlas.
    /// - `(f32, AntialiasingMode, BandRestoreSpec<'_>)` - Tuple of `(scale, antialiasing, restore_spec)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixel count across the slice.
    fn execute_serial(
        slice_spec: (&mut [u8], u32, u32, u32, usize),
        commands: &[DrawCommand],
        prepped: &[PreppedCommand],
        aux: BandAuxSlices<'_>,
        atlas: &GlyphAtlas,
        render_opts: (f32, AntialiasingMode, BandRestoreSpec<'_>),
    ) -> usize {
        let (pixels, width, y_offset, height, start_byte): (&mut [u8], u32, u32, u32, usize) =
            slice_spec;
        let (scale, aa, restore): (f32, AntialiasingMode, BandRestoreSpec<'_>) = render_opts;
        let x0_clamped: u32 = restore.x0.min(width);
        let x1_clamped: u32 = restore.x1.clamp(x0_clamped, width);
        if let Some(src_buf) = restore.base_pixels {
            let end_byte: usize = start_byte + pixels.len();
            if let Some(src_slice) = src_buf.get(start_byte..end_byte) {
                restore_band_strip(
                    pixels,
                    src_slice,
                    (
                        (width as usize) * 4,
                        height as usize,
                        (x0_clamped as usize) * 4,
                        ((x1_clamped - x0_clamped) as usize) * 4,
                    ),
                    restore.scrim_luts,
                );
            }
        }
        let mut band: PixelBand<'_> = PixelBand {
            width,
            y_offset,
            height,
            pixels,
        };
        SoftwareRenderer::render_band(
            &mut band,
            commands,
            prepped,
            aux,
            atlas,
            (scale, aa, x0_clamped, x1_clamped),
        )
    }

    /// Returns total participating rasterizer threads (background workers plus the calling main thread).
    ///
    /// # Returns
    ///
    /// - `usize` - Total active thread count in `1..=16`.
    #[must_use]
    pub(crate) fn total_threads(&self) -> usize {
        try_get_ready_engine_worker_pool().map_or(1, EngineWorkerPool::total_threads)
    }

    /// Dispatches horizontal pixel strips across the persistent worker pool using caller-owned scratch with zero `RwLock` contention.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Worker pool reference.
    /// - `&mut Framebuffer` - Target mutable framebuffer.
    /// - `(u32, u32, usize, usize)` - Tuple `(clip_y0, clip_y1, strip_count, max_workers)`.
    /// - `(&[DrawCommand], &[PreppedCommand])` - Display list commands and pre-clipped command table.
    /// - `(BandAuxSlices<'_>, &GlyphAtlas)` - Pre-positioned glyphs/masks auxiliary slices paired with shared read-only glyph atlas.
    /// - `(f32, AntialiasingMode, BandRestoreSpec<'_>)` - Tuple of `(scale, antialiasing, restore_spec)`.
    /// - `&mut BandDispatchScratch` - Renderer-owned reusable CSR binning and strip task scratch buffers.
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixel count across all strips.
    pub(crate) fn execute(
        &self,
        framebuffer: &mut Framebuffer,
        band_range: (u32, u32, usize, usize),
        cmd_slices: (&[DrawCommand], &[PreppedCommand]),
        aux_atlas: (BandAuxSlices<'_>, &GlyphAtlas),
        render_opts: (f32, AntialiasingMode, BandRestoreSpec<'_>),
        scratch: &mut BandDispatchScratch,
    ) -> usize {
        let (aux, atlas): (BandAuxSlices<'_>, &GlyphAtlas) = aux_atlas;
        let worker_count: usize =
            try_get_ready_engine_worker_pool().map_or(0, EngineWorkerPool::worker_count);
        let (y0, y1, band_count, max_workers): (u32, u32, usize, usize) = band_range;
        let (commands, prepped): (&[DrawCommand], &[PreppedCommand]) = cmd_slices;
        let BandAuxSlices {
            positioned_glyphs,
            caret_rects,
            rounded_clips,
            corner_masks,
            ..
        } = aux;
        let (scale, aa, restore): (f32, AntialiasingMode, BandRestoreSpec<'_>) = render_opts;
        let fb_w: u32 = framebuffer.get_width();
        let fb_h: u32 = framebuffer.get_height();
        let start_y: u32 = y0.min(fb_h);
        let end_y: u32 = y1.clamp(start_y, fb_h);
        let total_rows: u32 = end_y - start_y;
        if total_rows == 0 || fb_w == 0 {
            return 0;
        }
        let row_stride: usize = (fb_w as usize) * 4;
        let start_byte: usize = (start_y as usize) * row_stride;
        let end_byte: usize = (end_y as usize) * row_stride;
        let Some(slice) = framebuffer.get_mut_pixels().get_mut(start_byte..end_byte) else {
            return 0;
        };
        let strip_count: usize = band_count.max(1).min(total_rows as usize);
        let worker_budget: usize = worker_count.min(max_workers);
        if worker_budget == 0 || strip_count <= 1 {
            return Self::execute_serial(
                (slice, fb_w, start_y, total_rows, start_byte),
                commands,
                prepped,
                aux,
                atlas,
                (scale, aa, restore),
            );
        }
        let BandDispatchScratch {
            tasks,
            diff_counts,
            bin_cursors,
            bin_cmds,
        } = scratch;
        tasks.clear();
        let rx0_clamped: u32 = restore.x0.min(fb_w);
        let rx1_clamped: u32 = restore.x1.clamp(rx0_clamped, fb_w);
        let restore_x0_bytes: usize = (rx0_clamped as usize) * 4;
        let restore_row_bytes: usize = ((rx1_clamped - rx0_clamped) as usize) * 4;
        let rows_per: usize = (total_rows as usize).div_ceil(strip_count);
        let chunk_bytes: usize = rows_per * row_stride;
        let mut cur_y: u32 = start_y;
        let mut cur_byte_off: usize = start_byte;
        for chunk in slice.chunks_mut(chunk_bytes) {
            let chunk_len: usize = chunk.len();
            let chunk_rows: u32 = (chunk_len / row_stride) as u32;
            let base_ptr: usize = if let Some(src_buf) = restore.base_pixels {
                let byte_end: usize = cur_byte_off + chunk_len;
                if byte_end <= src_buf.len() {
                    // SAFETY: `cur_byte_off <= byte_end <= src_buf.len()` stays within `src_buf`.
                    unsafe { RawAddr::from_ptr(src_buf.as_ptr().add(cur_byte_off)).as_usize() }
                } else {
                    0
                }
            } else {
                0
            };
            tasks.push(BandTaskSlice {
                pixels_ptr: RawAddr::from_mut_ptr(chunk.as_mut_ptr()).as_usize(),
                pixels_len: chunk_len,
                width: fb_w,
                y_start: cur_y,
                height: chunk_rows,
                base_src_ptr: base_ptr,
                restore_x0_bytes,
                restore_row_bytes,
                bin_start: usize::MAX,
                bin_len: 0,
            });
            cur_y += chunk_rows;
            cur_byte_off += chunk_len;
        }
        let num_bands: usize = tasks.len();
        let mut use_csr_bins: bool = false;
        if prepped.len() >= 24 && num_bands >= 2 {
            diff_counts.clear();
            diff_counts.resize(num_bands + 1, 0);
            let mut p_idx: usize = 0;
            let p_len: usize = prepped.len();
            while p_idx < p_len {
                let item: &PreppedCommand = &prepped[p_idx];
                if item.get_cmd_index() == usize::MAX {
                    if item.get_y1() <= start_y || item.get_y0() >= end_y {
                        p_idx += (item.get_skip_delta() as usize).max(1);
                    } else {
                        p_idx += 1;
                    }
                    continue;
                }
                p_idx += 1;
                let iy0: u32 = item.get_y0();
                let iy1: u32 = item.get_y1();
                if iy1 <= start_y || iy0 >= end_y {
                    continue;
                }
                let cy0: u32 = iy0.max(start_y) - start_y;
                let cy1: u32 = iy1.min(end_y).saturating_sub(start_y).saturating_sub(1);
                let b0: usize = ((cy0 as usize) / rows_per).min(num_bands - 1);
                let b1: usize = ((cy1 as usize) / rows_per).min(num_bands - 1);
                diff_counts[b0] += 1;
                diff_counts[b1 + 1] -= 1;
            }
            bin_cursors.clear();
            bin_cursors.resize(num_bands, 0);
            let mut active_count: isize = 0;
            let mut total_binned: usize = 0;
            for b_idx in 0..num_bands {
                active_count += diff_counts[b_idx];
                let c_band: usize = active_count.max(0) as usize;
                bin_cursors[b_idx] = total_binned;
                tasks[b_idx].bin_start = total_binned;
                tasks[b_idx].bin_len = c_band;
                total_binned += c_band;
            }
            bin_cmds.clear();
            bin_cmds.resize(total_binned, 0);
            let mut p_fill: usize = 0;
            while p_fill < p_len {
                let item: &PreppedCommand = &prepped[p_fill];
                if item.get_cmd_index() == usize::MAX {
                    if item.get_y1() <= start_y || item.get_y0() >= end_y {
                        p_fill += (item.get_skip_delta() as usize).max(1);
                    } else {
                        p_fill += 1;
                    }
                    continue;
                }
                let cur_p: u32 = p_fill as u32;
                p_fill += 1;
                let iy0: u32 = item.get_y0();
                let iy1: u32 = item.get_y1();
                if iy1 <= start_y || iy0 >= end_y {
                    continue;
                }
                let cy0: u32 = iy0.max(start_y) - start_y;
                let cy1: u32 = iy1.min(end_y).saturating_sub(start_y).saturating_sub(1);
                let b0: usize = ((cy0 as usize) / rows_per).min(num_bands - 1);
                let b1: usize = ((cy1 as usize) / rows_per).min(num_bands - 1);
                for cursor_slot in bin_cursors.iter_mut().take(b1 + 1).skip(b0) {
                    let dst: usize = *cursor_slot;
                    *cursor_slot = dst + 1;
                    bin_cmds[dst] = cur_p;
                }
            }
            use_csr_bins = true;
        }
        let scrim_luts_ptr: usize = restore.scrim_luts.map_or(0, RawAddr::addr_from_ref);
        let job: BandJob = BandJob {
            kind: BandJobKind::RasterBands,
            tasks_ptr: RawAddr::from_ptr(tasks.as_ptr()).as_usize(),
            tasks_len: tasks.len(),
            commands_ptr: RawAddr::from_ptr(commands.as_ptr()).as_usize(),
            commands_len: commands.len(),
            prepped_ptr: RawAddr::from_ptr(prepped.as_ptr()).as_usize(),
            prepped_len: prepped.len(),
            bin_cmds_ptr: if use_csr_bins {
                RawAddr::from_ptr(bin_cmds.as_ptr()).as_usize()
            } else {
                0
            },
            bin_cmds_len: if use_csr_bins { bin_cmds.len() } else { 0 },
            glyphs_ptr: RawAddr::from_ptr(positioned_glyphs.as_ptr()).as_usize(),
            glyphs_len: positioned_glyphs.len(),
            caret_rects_ptr: RawAddr::from_ptr(caret_rects.as_ptr()).as_usize(),
            caret_rects_len: caret_rects.len(),
            rounded_clips_ptr: RawAddr::from_ptr(rounded_clips.as_ptr()).as_usize(),
            rounded_clips_len: rounded_clips.len(),
            corner_masks_ptr: RawAddr::from_ptr(corner_masks.as_ptr()).as_usize(),
            corner_masks_len: corner_masks.len(),
            atlas_ptr: RawAddr::addr_from_ref(atlas),
            scrim_luts_ptr,
            scale,
            aa,
            blur_desc: BlurPassDesc::default(),
            next_idx: AlignedAtomicUsize::default(),
            total_shaded: AlignedAtomicUsize::default(),
        };
        let dispatch_workers: usize = worker_budget.min(tasks.len().saturating_sub(1));
        self.dispatch_job(&job, dispatch_workers)
    }

    /// Executes one separable sliding-window `BackdropBlur` pass (`BlurHoriz` or `BlurVert`) across `BandWorkerPool`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Worker pool reference.
    /// - `BandJobKind` - Blur pass variant (`BlurHoriz` or `BlurVert`).
    /// - `BlurPassDesc` - Shared blur pass strip descriptor.
    /// - `usize` - Maximum background worker threads to wake for this pass.
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixels reported by the pass (`0` for `BlurHoriz`).
    pub(crate) fn execute_blur_pass(
        &self,
        kind: BandJobKind,
        blur_desc: BlurPassDesc,
        max_workers: usize,
    ) -> usize {
        let Self { dispatch_tasks } = self;
        let worker_count: usize =
            try_get_ready_engine_worker_pool().map_or(0, EngineWorkerPool::worker_count);
        let worker_budget: usize = worker_count
            .min(max_workers)
            .min(blur_desc.strip_count.saturating_sub(1));
        let job: BandJob = BandJob {
            kind,
            tasks_ptr: 0,
            tasks_len: 0,
            commands_ptr: 0,
            commands_len: 0,
            prepped_ptr: 0,
            prepped_len: 0,
            bin_cmds_ptr: 0,
            bin_cmds_len: 0,
            glyphs_ptr: 0,
            glyphs_len: 0,
            caret_rects_ptr: 0,
            caret_rects_len: 0,
            rounded_clips_ptr: 0,
            rounded_clips_len: 0,
            corner_masks_ptr: 0,
            corner_masks_len: 0,
            atlas_ptr: 0,
            scrim_luts_ptr: 0,
            scale: 1.0,
            aa: AntialiasingMode::None,
            blur_desc,
            next_idx: AlignedAtomicUsize::default(),
            total_shaded: AlignedAtomicUsize::default(),
        };
        if worker_budget == 0 {
            run_band_job_loop(&job);
            return job.total_shaded.load(Ordering::Acquire);
        }
        let Ok(_guard) = dispatch_tasks.try_write() else {
            run_band_job_loop(&job);
            return job.total_shaded.load(Ordering::Acquire);
        };
        self.dispatch_job(&job, worker_budget)
    }

    /// Rehashes all dirty `128x16` framebuffer hash tiles in parallel across `BandWorkerPool` in 16-tile (128-byte aligned) chunks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Worker pool reference.
    /// - `&Framebuffer` - Source RGBA8 framebuffer.
    /// - `&mut [u64]` - Destination tile hash array.
    /// - `Option<&[u64]>` - Optional dirty-tile bitset (`None` rehashes all tiles).
    /// - `u32` - Tile grid width (`w.div_ceil(FB_HASH_TILE_W)`).
    pub(crate) fn execute_hash_tiles(
        &self,
        target_framebuffer: &Framebuffer,
        hash_tiles: &mut [u64],
        dirty_bits: Option<&[u64]>,
        tiles_x: u32,
    ) {
        let total_tiles: usize = hash_tiles.len();
        let total_chunks: usize = total_tiles.div_ceil(16);
        let Self { dispatch_tasks } = self;
        let worker_count: usize =
            try_get_ready_engine_worker_pool().map_or(0, EngineWorkerPool::worker_count);
        let worker_budget: usize = worker_count.min(5).min(total_chunks.saturating_sub(1));
        let job: BandJob = BandJob {
            kind: BandJobKind::HashTiles,
            tasks_ptr: RawAddr::addr_from_ref(target_framebuffer),
            tasks_len: total_chunks,
            commands_ptr: RawAddr::from_mut_ptr(hash_tiles.as_mut_ptr()).as_usize(),
            commands_len: total_tiles,
            prepped_ptr: dirty_bits.map_or(0, |blue_val: &[u64]| {
                RawAddr::from_ptr(blue_val.as_ptr()).as_usize()
            }),
            prepped_len: tiles_x as usize,
            bin_cmds_ptr: 0,
            bin_cmds_len: 0,
            glyphs_ptr: 0,
            glyphs_len: 0,
            caret_rects_ptr: 0,
            caret_rects_len: 0,
            rounded_clips_ptr: 0,
            rounded_clips_len: 0,
            corner_masks_ptr: 0,
            corner_masks_len: 0,
            atlas_ptr: 0,
            scrim_luts_ptr: 0,
            scale: 1.0,
            aa: AntialiasingMode::None,
            blur_desc: BlurPassDesc::default(),
            next_idx: AlignedAtomicUsize::default(),
            total_shaded: AlignedAtomicUsize::default(),
        };
        if worker_budget == 0 {
            run_band_job_loop(&job);
            return;
        }
        let Ok(_guard) = dispatch_tasks.try_write() else {
            run_band_job_loop(&job);
            return;
        };
        let _: usize = self.dispatch_job(&job, worker_budget);
    }

    /// Publishes `job` to `dispatch_workers` background workers on the unified `EngineWorkerPool` and returns shaded pixels.
    ///
    /// # Arguments
    ///
    /// - `&BandJob` - Stack-pinned job descriptor valid until all workers complete.
    /// - `usize` - Number of background worker threads to wake.
    ///
    /// # Returns
    ///
    /// - `usize` - Accumulated `job.total_shaded` count.
    fn dispatch_job(&self, job: &BandJob, dispatch_workers: usize) -> usize {
        if dispatch_workers == 0 {
            run_band_job_loop(job);
            return job.total_shaded.load(Ordering::Acquire);
        }
        if let Some(pool) = try_get_ready_engine_worker_pool() {
            pool.dispatch_raw(
                RawAddr::addr_from_ref(job),
                band_job_trampoline,
                dispatch_workers,
            );
        } else {
            run_band_job_loop(job);
        }
        job.total_shaded.load(Ordering::Acquire)
    }
}

/// Zero-clone SipHash-free open-addressed lookup, bounded LRU eviction, and telemetry operations for `TextLayoutCache`.
impl TextLayoutCache {
    /// Estimates the resident heap footprint in bytes of one cached `TextLayoutResult`.
    ///
    /// # Arguments
    ///
    /// - `&TextLayoutResult` - Cached text layout entry.
    ///
    /// # Returns
    ///
    /// - `usize` - Approximate resident memory footprint in bytes.
    #[inline]
    #[must_use]
    fn estimate_entry_bytes(layout: &TextLayoutResult) -> usize {
        let mut bytes: usize = TEXT_LAYOUT_ENTRY_OVERHEAD_BYTES;
        for line in layout.get_lines().iter() {
            bytes = bytes
                .saturating_add(TEXT_LINE_OVERHEAD_BYTES)
                .saturating_add(line.get_text().len());
        }
        bytes
    }

    /// Returns cumulative telemetry `(hits, misses, evictions, resident_bytes)` for this text layout cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64, u64, usize)` - Tuple `(cache_hits, cache_misses, evictions, resident_bytes)`.
    #[must_use]
    pub(crate) fn stats(&self) -> (u64, u64, u64, usize) {
        let Self {
            cache_hits,
            cache_misses,
            evictions,
            resident_bytes,
            ..
        } = self;
        (*cache_hits, *cache_misses, *evictions, *resident_bytes)
    }

    /// Returns the cached `TextLayoutResult` stored at arena index `idx`, if valid.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    /// - `u32` - Arena index returned by `get_or_insert_with`.
    ///
    /// # Returns
    ///
    /// - `Option<&TextLayoutResult>` - Borrowed cached layout entry.
    #[must_use]
    pub(crate) fn get(&self, idx: u32) -> Option<&TextLayoutResult> {
        let Self { entries, .. } = self;
        entries.get(idx as usize)
    }

    /// Evicts cold least-recently-used entries at frame boundaries when count or resident memory exceeds budget.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    pub(crate) fn evict_lru_if_needed(&mut self) {
        let Self {
            slots,
            entries,
            entry_keys,
            entry_last_used,
            entry_bytes,
            resident_bytes,
            budget_bytes,
            evictions,
            ..
        } = self;
        let effective_budget: usize = if *budget_bytes == 0 {
            TEXT_LAYOUT_CACHE_BUDGET_BYTES
        } else {
            *budget_bytes
        };
        let count: usize = entries.len();
        if count <= TEXT_LAYOUT_CACHE_LIMIT && *resident_bytes <= effective_budget {
            return;
        }
        let target_count: usize = (TEXT_LAYOUT_CACHE_LIMIT * 3) / 4;
        let target_bytes: usize = (effective_budget * 3) / 4;
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_unstable_by_key(|idx: &usize| entry_last_used.get(*idx).copied().unwrap_or(0));
        let mut keep: Vec<bool> = vec![true; count];
        let mut remaining_count: usize = count;
        let mut remaining_bytes: usize = *resident_bytes;
        let mut evicted_count: usize = 0;
        for idx in order.into_iter() {
            if remaining_count <= target_count && remaining_bytes <= target_bytes {
                break;
            }
            keep[idx] = false;
            remaining_count = remaining_count.saturating_sub(1);
            remaining_bytes = remaining_bytes.saturating_sub(entry_bytes[idx]);
            evicted_count += 1;
        }
        if evicted_count == 0 {
            return;
        }
        let mut write_idx: usize = 0;
        let mut next_resident: usize = 0;
        for (read_idx, &kept) in keep.iter().enumerate() {
            if kept {
                if write_idx != read_idx {
                    entries.swap(write_idx, read_idx);
                    entry_keys.swap(write_idx, read_idx);
                    entry_last_used.swap(write_idx, read_idx);
                    entry_bytes.swap(write_idx, read_idx);
                }
                next_resident = next_resident.saturating_add(entry_bytes[write_idx]);
                write_idx += 1;
            }
        }
        entries.truncate(write_idx);
        entry_keys.truncate(write_idx);
        entry_last_used.truncate(write_idx);
        entry_bytes.truncate(write_idx);
        *resident_bytes = next_resident;
        *evictions = evictions.saturating_add(evicted_count as u64);
        if slots.len() > TEXT_LAYOUT_CACHE_SLOTS {
            slots.resize(TEXT_LAYOUT_CACHE_SLOTS, EMPTY_TEXT_LAYOUT_SLOT);
        }
        slots.fill(EMPTY_TEXT_LAYOUT_SLOT);
        if !slots.is_empty() {
            let mask: usize = slots.len() - 1;
            for (slot_entry_idx, &(key_hash, width_key)) in entry_keys.iter().enumerate() {
                let mut idx: usize = Self::slot_start(key_hash, width_key, mask);
                while slots[idx].entry_idx != u32::MAX {
                    idx = (idx + 1) & mask;
                }
                slots[idx] = TextLayoutSlot {
                    key_hash,
                    width_key,
                    entry_idx: slot_entry_idx as u32,
                };
            }
        }
    }

    /// Computes the initial power-of-two probe index for `(key_hash, width_key)`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Deterministic text+style hash.
    /// - `u32` - Quantized wrap width key.
    /// - `usize` - Power-of-two bitmask (`slots.len() - 1`).
    ///
    /// # Returns
    ///
    /// - `usize` - Starting probe index in `0..=mask`.
    #[inline(always)]
    #[must_use]
    fn slot_start(key_hash: u64, width_key: u32, mask: usize) -> usize {
        let mixed: u64 = (key_hash ^ (width_key as u64)).wrapping_mul(FX_HASH_K64);
        ((mixed ^ (mixed >> 32)) as usize) & mask
    }

    /// Rehashes all live slots into a new power-of-two table of size `new_cap`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    /// - `usize` - Target power-of-two slot capacity.
    fn rehash(&mut self, new_cap: usize) {
        let cap: usize = new_cap.max(TEXT_LAYOUT_CACHE_SLOTS).next_power_of_two();
        let mask: usize = cap - 1;
        let mut next_slots: Vec<TextLayoutSlot> = vec![EMPTY_TEXT_LAYOUT_SLOT; cap];
        let Self { slots, .. } = self;
        for old in slots.iter().copied() {
            if old.entry_idx == u32::MAX {
                continue;
            }
            let mut idx: usize = Self::slot_start(old.key_hash, old.width_key, mask);
            while next_slots[idx].entry_idx != u32::MAX {
                idx = (idx + 1) & mask;
            }
            next_slots[idx] = old;
        }
        *slots = next_slots;
    }

    /// Looks up `(key_hash, width_key)` without cloning, inserting the result of `compute` on a miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    /// - `u64` - Deterministic text+style hash.
    /// - `u32` - Quantized wrap width key (`u32::MAX` for unbounded lines).
    /// - `CallbackFn` - Lazy layout computation invoked only on a cache miss.
    ///
    /// # Returns
    ///
    /// - `u32` - Stable arena index into `entries()` for the remainder of the current frame.
    pub(crate) fn get_or_insert_with<CallbackFn>(
        &mut self,
        key_hash: u64,
        width_key: u32,
        compute: CallbackFn,
    ) -> u32
    where
        CallbackFn: FnOnce() -> TextLayoutResult,
    {
        let mut empty_slot: Option<usize> = None;
        {
            let Self {
                slots,
                entry_last_used,
                lru_clock,
                cache_hits,
                ..
            } = self;
            if !slots.is_empty() {
                let mask: usize = slots.len() - 1;
                let mut idx: usize = Self::slot_start(key_hash, width_key, mask);
                loop {
                    let slot: TextLayoutSlot = slots[idx];
                    if slot.entry_idx == u32::MAX {
                        empty_slot = Some(idx);
                        break;
                    }
                    if slot.key_hash == key_hash && slot.width_key == width_key {
                        *cache_hits = cache_hits.wrapping_add(1);
                        *lru_clock = lru_clock.wrapping_add(1);
                        if let Some(tick) = entry_last_used.get_mut(slot.entry_idx as usize) {
                            *tick = *lru_clock;
                        }
                        return slot.entry_idx;
                    }
                    idx = (idx + 1) & mask;
                }
            }
        }
        let measured: TextLayoutResult = compute();
        let entry_sz: usize = Self::estimate_entry_bytes(&measured);
        let needs_rehash: bool = {
            let Self { slots, entries, .. } = self;
            slots.is_empty() || (entries.len() + 1).saturating_mul(2) > slots.len()
        };
        if needs_rehash {
            let next_cap: usize = {
                let Self { slots, .. } = self;
                if slots.is_empty() {
                    TEXT_LAYOUT_CACHE_SLOTS
                } else {
                    slots.len().saturating_mul(2)
                }
            };
            self.rehash(next_cap);
            empty_slot = None;
        }
        let Self {
            slots,
            entries,
            entry_keys,
            entry_last_used,
            entry_bytes,
            resident_bytes,
            lru_clock,
            cache_misses,
            ..
        } = self;
        *cache_misses = cache_misses.wrapping_add(1);
        *lru_clock = lru_clock.wrapping_add(1);
        let entry_idx: u32 = entries.len() as u32;
        entries.push(measured);
        entry_keys.push((key_hash, width_key));
        entry_last_used.push(*lru_clock);
        entry_bytes.push(entry_sz);
        *resident_bytes = resident_bytes.saturating_add(entry_sz);
        let target_idx: usize = match empty_slot {
            Some(idx) => idx,
            None => {
                let mask: usize = slots.len() - 1;
                let mut idx: usize = Self::slot_start(key_hash, width_key, mask);
                while slots[idx].entry_idx != u32::MAX {
                    idx = (idx + 1) & mask;
                }
                idx
            }
        };
        slots[target_idx] = TextLayoutSlot {
            key_hash,
            width_key,
            entry_idx,
        };
        entry_idx
    }
}

/// Open-addressed relative-offset glyph run cache avoiding per-char `GlyphAtlas` LRU mutation during scrolling.
impl PositionedGlyphRunCache {
    /// Clears all cached runs while preserving allocated table and flat-slab capacities.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    pub(crate) fn clear(&mut self) {
        let Self {
            slots,
            glyph_slab,
            entries,
            entry_keys,
            entry_last_used,
            max_cached_slot,
            miss_streak,
            frame_misses,
            ..
        } = self;
        slots.fill(EMPTY_POSITIONED_RUN_SLOT);
        glyph_slab.clear();
        entries.clear();
        entry_keys.clear();
        entry_last_used.clear();
        *max_cached_slot = 0;
        *miss_streak = 0;
        *frame_misses = 0;
    }

    /// Updates frame-level miss-streak tracking so streaming virtual-list churn bypasses cache slab writes while static UI stays cached.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    pub(crate) fn begin_frame(&mut self) {
        let Self {
            miss_streak,
            frame_misses,
            ..
        } = self;
        if *frame_misses < 8 {
            *miss_streak = 0;
        }
        *frame_misses = 0;
    }

    /// Returns `true` when sustained unique-string churn (`>= 64` consecutive misses without a hit) makes direct positioning faster than slab insertion.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Positioned glyph run cache reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when direct streaming bypass is active.
    #[inline(always)]
    #[must_use]
    pub(crate) fn is_streaming(&self) -> bool {
        let Self { miss_streak, .. } = self;
        *miss_streak >= 64
    }

    /// Records a bypassed streaming cache miss so telemetry and frame-level decay remain exact.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    #[inline(always)]
    pub(crate) fn record_streaming_miss(&mut self) {
        let Self {
            cache_misses,
            miss_streak,
            frame_misses,
            ..
        } = self;
        *cache_misses = cache_misses.wrapping_add(1);
        *miss_streak = miss_streak.saturating_add(1);
        *frame_misses = frame_misses.saturating_add(1);
    }

    /// Lazily pre-allocates the fixed flat-slab storage and LRU scratch buffers once so steady-state inserts and evictions allocate zero bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    fn ensure_initialized(&mut self) {
        let Self {
            slots,
            glyph_slab,
            entries,
            entry_keys,
            entry_last_used,
            ..
        } = self;
        if slots.is_empty() {
            slots.resize(POSITIONED_RUN_CACHE_SLOTS, EMPTY_POSITIONED_RUN_SLOT);
            entries.reserve(64);
            entry_keys.reserve(64);
            entry_last_used.reserve(64);
            glyph_slab.reserve(1_024);
        }
    }

    /// Invalidates cached runs if `GlyphAtlas` evicted slots, changed font chains, or shrank below cached slot indices.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    /// - `&GlyphAtlas` - Active glyph atlas reference.
    pub(crate) fn sync_atlas_epoch(&mut self, atlas: &GlyphAtlas) {
        let evictions: u64 = atlas.get_evictions();
        let slot_epoch: u64 = atlas.get_slot_epoch();
        let font_rev: u64 = atlas.get_font_chain_revision();
        let atlas_len: usize = atlas.len();
        let needs_clear: bool = {
            let Self {
                entries,
                atlas_evictions,
                atlas_slot_epoch,
                font_chain_revision,
                max_cached_slot,
                ..
            } = self;
            !entries.is_empty()
                && (*atlas_evictions != evictions
                    || *atlas_slot_epoch != slot_epoch
                    || *font_chain_revision != font_rev
                    || (*max_cached_slot as usize) >= atlas_len)
        };
        if needs_clear {
            self.clear();
        }
        let Self {
            atlas_evictions,
            atlas_slot_epoch,
            font_chain_revision,
            ..
        } = self;
        *atlas_evictions = evictions;
        *atlas_slot_epoch = slot_epoch;
        *font_chain_revision = font_rev;
    }

    /// Returns cumulative telemetry `(hits, misses, cached_entries)` for `PositionedGlyphRunCache`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64, usize)` - Tuple `(cache_hits, cache_misses, entry_count)`.
    #[must_use]
    pub(crate) fn stats(&self) -> (u64, u64, usize) {
        let Self {
            cache_hits,
            cache_misses,
            entries,
            ..
        } = self;
        (*cache_hits, *cache_misses, entries.len())
    }

    /// Computes initial power-of-two probe slot index for `(key_hash, width_bits, phys_scale_milli)`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Deterministic text+style FxHash.
    /// - `u32` - Logical width IEEE-754 bits.
    /// - `u32` - Quantized physical scale factor in milli-units.
    /// - `usize` - Power-of-two slot bitmask.
    ///
    /// # Returns
    ///
    /// - `usize` - Initial probe index in `0..=mask`.
    #[inline(always)]
    #[must_use]
    fn slot_start(key_hash: u64, width_bits: u32, phys_scale_milli: u32, mask: usize) -> usize {
        let packed: u64 = (width_bits as u64) | ((phys_scale_milli as u64) << 32);
        let mixed: u64 = (key_hash ^ packed).wrapping_mul(FX_HASH_K64);
        ((mixed ^ (mixed >> 32)) as usize) & mask
    }

    /// Compacts `entries` and `glyph_slab` down to `target_count` entries and `target_glyphs` slab slots with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    /// - `usize` - Maximum entry count to retain after eviction.
    /// - `usize` - Maximum glyph slab occupancy to retain after eviction.
    fn compact_lru_to(&mut self, target_count: usize, target_glyphs: usize) {
        let Self {
            slots,
            glyph_slab,
            entries,
            entry_keys,
            entry_last_used,
            evict_keep,
            max_cached_slot,
            evictions,
            ..
        } = self;
        let count: usize = entries.len();
        if count == 0 {
            return;
        }
        let mut min_tick: u64 = u64::MAX;
        let mut max_tick: u64 = 0;
        for &tick in entry_last_used.iter().take(count) {
            min_tick = min_tick.min(tick);
            max_tick = max_tick.max(tick);
        }
        let mut cutoff: u64 = max_tick.saturating_sub(target_count as u64);
        let mut kept_est: usize = 0;
        for &tick in entry_last_used.iter().take(count) {
            if tick > cutoff {
                kept_est += 1;
            }
        }
        if kept_est < target_count / 2 && max_tick > min_tick {
            let span: u64 = max_tick.saturating_sub(min_tick);
            cutoff = min_tick.saturating_add((span.saturating_mul(3)) / 4);
        }
        evict_keep.clear();
        evict_keep.resize(count, false);
        let mut kept_count: usize = 0;
        let mut kept_glyphs: usize = 0;
        for idx in (0..count).rev() {
            if entry_last_used[idx] > cutoff {
                let g_len: usize = entries[idx].glyph_len as usize;
                if kept_count < target_count && kept_glyphs.saturating_add(g_len) <= target_glyphs {
                    evict_keep[idx] = true;
                    kept_count += 1;
                    kept_glyphs = kept_glyphs.saturating_add(g_len);
                }
            }
        }
        let evicted_now: usize = count.saturating_sub(kept_count);
        if evicted_now == 0 {
            return;
        }
        let mut slab_write: usize = 0;
        let mut write_idx: usize = 0;
        let mut next_max_slot: u32 = 0;
        for (read_idx, &kept) in evict_keep.iter().enumerate() {
            if kept {
                let mut entry: CachedPositionedGlyphRun = entries[read_idx];
                let old_s: usize = entry.glyph_start as usize;
                let old_e: usize = old_s.saturating_add(entry.glyph_len as usize);
                let new_start: u32 = slab_write as u32;
                if old_e <= glyph_slab.len() && old_s >= slab_write {
                    let run_len: usize = old_e - old_s;
                    if old_s != slab_write {
                        glyph_slab.copy_within(old_s..old_e, slab_write);
                    }
                    slab_write += run_len;
                } else {
                    entry.glyph_len = 0;
                }
                entry.glyph_start = new_start;
                entries[write_idx] = entry;
                if write_idx != read_idx {
                    entry_keys[write_idx] = entry_keys[read_idx];
                    entry_last_used[write_idx] = entry_last_used[read_idx];
                }
                next_max_slot = next_max_slot.max(entry.max_glyph_slot);
                write_idx += 1;
            }
        }
        entries.truncate(write_idx);
        entry_keys.truncate(write_idx);
        entry_last_used.truncate(write_idx);
        glyph_slab.truncate(slab_write);
        *max_cached_slot = next_max_slot;
        *evictions = evictions.saturating_add(evicted_now as u64);
        slots.fill(EMPTY_POSITIONED_RUN_SLOT);
        if !slots.is_empty() {
            let mask: usize = slots.len() - 1;
            for (slot_entry_idx, &(kh, wb, sm)) in entry_keys.iter().enumerate() {
                let mut idx: usize = Self::slot_start(kh, wb, sm, mask);
                while slots[idx].entry_idx != u32::MAX {
                    idx = (idx + 1) & mask;
                }
                slots[idx] = PositionedGlyphRunSlot {
                    key_hash: kh,
                    width_bits: wb,
                    phys_scale_milli: sm,
                    entry_idx: slot_entry_idx as u32,
                };
            }
        }
    }

    /// Evicts least-recently-used positioned glyph runs at frame boundaries when count or slab usage exceeds configured ceilings.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    pub(crate) fn evict_lru_if_needed(&mut self) {
        let (count, slab_len): (usize, usize) = {
            let Self {
                entries,
                glyph_slab,
                ..
            } = self;
            (entries.len(), glyph_slab.len())
        };
        let slab_trigger: usize =
            POSITIONED_RUN_GLYPH_SLAB_CAP.saturating_sub(POSITIONED_RUN_MAX_TEXT_LEN);
        if count < POSITIONED_RUN_CACHE_LIMIT && slab_len <= slab_trigger {
            return;
        }
        let target_count: usize = POSITIONED_RUN_CACHE_LIMIT / 4;
        let target_glyphs: usize = POSITIONED_RUN_GLYPH_SLAB_CAP / 4;
        self.compact_lru_to(target_count, target_glyphs);
    }

    /// Probes the cache for `(key_hash, width_bits, phys_scale_milli)` returning the cached descriptor and flat glyph slice on hit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    /// - `u64` - Deterministic text+style hash.
    /// - `u32` - Logical box width bits.
    /// - `u32` - Quantized physical scale factor in milli-units.
    ///
    /// # Returns
    ///
    /// - `Option<(CachedPositionedGlyphRun, &[PositionedGlyph])>` - Cached descriptor and relative glyph slice if resident.
    pub(crate) fn lookup(
        &mut self,
        key_hash: u64,
        width_bits: u32,
        phys_scale_milli: u32,
    ) -> Option<(CachedPositionedGlyphRun, &[PositionedGlyph])> {
        let Self {
            slots,
            glyph_slab,
            entries,
            entry_last_used,
            lru_clock,
            cache_hits,
            miss_streak,
            ..
        } = self;
        if slots.is_empty() {
            return None;
        }
        let mask: usize = slots.len() - 1;
        let mut idx: usize = Self::slot_start(key_hash, width_bits, phys_scale_milli, mask);
        loop {
            let slot: PositionedGlyphRunSlot = slots[idx];
            if slot.entry_idx == u32::MAX {
                return None;
            }
            if slot.key_hash == key_hash
                && slot.width_bits == width_bits
                && slot.phys_scale_milli == phys_scale_milli
            {
                *cache_hits = cache_hits.wrapping_add(1);
                *miss_streak = 0;
                *lru_clock = lru_clock.wrapping_add(1);
                if let Some(tick) = entry_last_used.get_mut(slot.entry_idx as usize) {
                    *tick = *lru_clock;
                }
                let run: CachedPositionedGlyphRun = *entries.get(slot.entry_idx as usize)?;
                let g_s: usize = run.glyph_start as usize;
                let g_e: usize = g_s.saturating_add(run.glyph_len as usize);
                let slice: &[PositionedGlyph] = glyph_slab.get(g_s..g_e)?;
                return Some((run, slice));
            }
            idx = (idx + 1) & mask;
        }
    }

    /// Populates a new relative glyph run directly inside `glyph_slab` with zero heap allocations and returns its descriptor and slice.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable positioned glyph run cache.
    /// - `(u64, u32, u32)` - Tuple `(key_hash, width_bits, phys_scale_milli)`.
    /// - `usize` - Upper-bound glyph count needed for this run (bounded by `POSITIONED_RUN_MAX_TEXT_LEN`).
    /// - `CallbackFn` - Builder appending relative `PositionedGlyph` entries directly into `glyph_slab` and returning `(has_fractional_x, max_glyph_slot)`.
    ///
    /// # Returns
    ///
    /// - `(CachedPositionedGlyphRun, &[PositionedGlyph])` - Inserted descriptor and borrowed relative glyph slice.
    pub(crate) fn insert_with<CallbackFn>(
        &mut self,
        key: (u64, u32, u32),
        max_glyphs: usize,
        build_fn: CallbackFn,
    ) -> (CachedPositionedGlyphRun, &[PositionedGlyph])
    where
        CallbackFn: FnOnce(&mut Vec<PositionedGlyph>) -> (bool, u32),
    {
        self.ensure_initialized();
        let needs_evict: bool = {
            let Self {
                entries,
                glyph_slab,
                ..
            } = self;
            entries.len() >= POSITIONED_RUN_CACHE_LIMIT
                || glyph_slab.len().saturating_add(max_glyphs) > POSITIONED_RUN_GLYPH_SLAB_CAP
        };
        if needs_evict {
            let target_count: usize = POSITIONED_RUN_CACHE_LIMIT / 4;
            let target_glyphs: usize = POSITIONED_RUN_GLYPH_SLAB_CAP
                .saturating_sub(max_glyphs.max(POSITIONED_RUN_MAX_TEXT_LEN))
                .min(POSITIONED_RUN_GLYPH_SLAB_CAP / 4);
            self.compact_lru_to(target_count, target_glyphs);
        }
        let (key_hash, width_bits, phys_scale_milli): (u64, u32, u32) = key;
        let Self {
            slots,
            glyph_slab,
            entries,
            entry_keys,
            entry_last_used,
            lru_clock,
            max_cached_slot,
            cache_misses,
            miss_streak,
            frame_misses,
            ..
        } = self;
        let glyph_start: usize = glyph_slab.len();
        let (has_fractional_x, max_glyph_slot): (bool, u32) = build_fn(glyph_slab);
        let glyph_end: usize = glyph_slab.len();
        let run: CachedPositionedGlyphRun = CachedPositionedGlyphRun {
            glyph_start: glyph_start as u32,
            glyph_len: (glyph_end.saturating_sub(glyph_start)) as u32,
            has_fractional_x,
            max_glyph_slot,
        };
        *cache_misses = cache_misses.wrapping_add(1);
        *miss_streak = miss_streak.saturating_add(1);
        *frame_misses = frame_misses.saturating_add(1);
        *lru_clock = lru_clock.wrapping_add(1);
        *max_cached_slot = (*max_cached_slot).max(max_glyph_slot);
        let entry_idx: u32 = entries.len() as u32;
        entries.push(run);
        entry_keys.push((key_hash, width_bits, phys_scale_milli));
        entry_last_used.push(*lru_clock);
        let mask: usize = slots.len() - 1;
        let mut idx: usize = Self::slot_start(key_hash, width_bits, phys_scale_milli, mask);
        while slots[idx].entry_idx != u32::MAX {
            idx = (idx + 1) & mask;
        }
        slots[idx] = PositionedGlyphRunSlot {
            key_hash,
            width_bits,
            phys_scale_milli,
            entry_idx,
        };
        (run, &glyph_slab[glyph_start..glyph_end])
    }
}

/// Precomputed rounded-clip corner coverage cache operations for `CornerMaskCache`.
impl CornerMaskCache {
    /// Returns the number of cached quadrant coverage masks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of cached quadrant masks.
    #[must_use]
    pub(crate) fn len(&self) -> usize {
        let Self { entries } = self;
        entries.len()
    }

    /// Returns the read-only slice of cached quadrant masks shared across band workers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `&[CachedCornerMask]` - Contiguous cached corner mask slice.
    #[must_use]
    pub(crate) fn entries(&self) -> &[CachedCornerMask] {
        let Self { entries } = self;
        entries.as_slice()
    }

    /// Clears all cached corner masks when exceeding the bounded retention limit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    pub(crate) fn clear(&mut self) {
        let Self { entries } = self;
        entries.clear();
    }

    /// Builds an exact `0..=16` 4x4 RGSS coverage grid and per-row span table for one corner quadrant.
    ///
    /// # Arguments
    ///
    /// - `f32` - Clamped physical corner radius (`> 0.25`).
    /// - `u8` - Quadrant index (`0 = TL`, `1 = TR`, `2 = BR`, `3 = BL`).
    /// - `bool` - True when 4x4 RGSS anti-aliasing is active.
    ///
    /// # Returns
    ///
    /// - `CachedCornerMask` - Precomputed coverage grid and row spans.
    #[must_use]
    fn build_quadrant(radius: f32, quadrant: u8, aa_enabled: bool) -> CachedCornerMask {
        let dim: usize = (radius + 1.0).ceil().max(1.0) as usize;
        let dim_f: f32 = dim as f32;
        let half_extent: f32 = dim_f + 64.0;
        let cx_lim: f32 = half_extent - radius;
        let r_in: f32 = radius - 1.0;
        let r_in_sq: f32 = r_in * r_in;
        let r_out: f32 = radius + 1.0;
        let r_out_sq: f32 = r_out * r_out;
        let r_sq: f32 = radius * radius;
        let mut cov: Vec<u8> = vec![16; dim * dim];
        let mut row_spans: Vec<CornerMaskRowSpan> = Vec::with_capacity(dim);
        let is_left: bool = quadrant == 0 || quadrant == 3;
        let is_top: bool = quadrant == 0 || quadrant == 1;
        for my in 0..dim {
            let py: f32 = if is_top {
                (my as f32) + 0.5 - half_extent
            } else {
                (my as f32) + 0.5 + (half_extent - dim_f)
            };
            let qy: f32 = py.abs() - cx_lim;
            let row_off: usize = my * dim;
            for mx in 0..dim {
                let px: f32 = if is_left {
                    (mx as f32) + 0.5 - half_extent
                } else {
                    (mx as f32) + 0.5 + (half_extent - dim_f)
                };
                let qx: f32 = px.abs() - cx_lim;
                let hits: u8 = if qx <= 0.0 || qy <= 0.0 {
                    let dist: f32 = qx.max(qy) - radius;
                    if dist <= -1.0 {
                        16
                    } else if dist >= 1.0 {
                        0
                    } else if !aa_enabled {
                        if dist <= 0.0 { 16 } else { 0 }
                    } else {
                        let char_item: f32 = rounded_box_supersampled_coverage(
                            px,
                            py,
                            half_extent,
                            half_extent,
                            radius,
                            0.0,
                        )
                        .0;
                        (char_item * 16.0).round() as u8
                    }
                } else {
                    let d_sq: f32 = qx * qx + qy * qy;
                    if r_in >= 0.0 && d_sq <= r_in_sq {
                        16
                    } else if d_sq >= r_out_sq {
                        0
                    } else if !aa_enabled {
                        if d_sq <= r_sq { 16 } else { 0 }
                    } else {
                        let color_item: f32 = rounded_box_supersampled_coverage(
                            px,
                            py,
                            half_extent,
                            half_extent,
                            radius,
                            0.0,
                        )
                        .0;
                        (color_item * 16.0).round() as u8
                    }
                };
                cov[row_off + mx] = hits;
            }
            let row_slice: &[u8] = &cov[row_off..row_off + dim];
            let span: CornerMaskRowSpan = if is_left {
                let dirty_end: usize = row_slice
                    .iter()
                    .rposition(|&cell_item: &u8| cell_item < 16)
                    .map(|idx: usize| idx + 1)
                    .unwrap_or(0);
                let ext_end: usize = row_slice
                    .iter()
                    .take(dirty_end)
                    .take_while(|&&component_val: &&u8| component_val == 0)
                    .count();
                CornerMaskRowSpan {
                    ext_start: 0,
                    ext_end: ext_end as u16,
                    aa_start: ext_end as u16,
                    aa_end: dirty_end as u16,
                    dirty_start: 0,
                    dirty_end: dirty_end as u16,
                }
            } else {
                let dirty_start: usize = row_slice
                    .iter()
                    .position(|&char_item_primary: &u8| char_item_primary < 16)
                    .unwrap_or(dim);
                let trailing_zeros: usize = row_slice[dirty_start..]
                    .iter()
                    .rev()
                    .take_while(|&&char_item_secondary: &&u8| char_item_secondary == 0)
                    .count();
                let ext_start: usize = dim - trailing_zeros;
                CornerMaskRowSpan {
                    ext_start: ext_start as u16,
                    ext_end: dim as u16,
                    aa_start: dirty_start as u16,
                    aa_end: ext_start.max(dirty_start) as u16,
                    dirty_start: dirty_start as u16,
                    dirty_end: dim as u16,
                }
            };
            row_spans.push(span);
        }
        CachedCornerMask {
            radius_bits: radius.to_bits(),
            quadrant,
            aa_enabled,
            dim: dim as u16,
            cov,
            row_spans,
        }
    }

    /// Returns the cached mask index for `(radius, quadrant, aa_enabled)`, building and caching it on a miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    /// - `f32` - Clamped physical corner radius.
    /// - `u8` - Quadrant index (`0 = TL`, `1 = TR`, `2 = BR`, `3 = BL`).
    /// - `bool` - True when anti-aliasing is enabled.
    ///
    /// # Returns
    ///
    /// - `u32` - Index into `entries()`.
    fn get_or_build(&mut self, radius: f32, quadrant: u8, aa_enabled: bool) -> u32 {
        let bits: u32 = radius.to_bits();
        let Self { entries } = self;
        for (idx, entry) in entries.iter().enumerate() {
            if entry.radius_bits == bits
                && entry.quadrant == quadrant
                && entry.aa_enabled == aa_enabled
            {
                return idx as u32;
            }
        }
        let idx: u32 = entries.len() as u32;
        entries.push(Self::build_quadrant(radius, quadrant, aa_enabled));
        idx
    }

    /// Resolves cached quadrant mask IDs `[tl, tr, br, bl]` for an integer-snapped `RoundedClipMask`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    /// - `Rect` - Physical clip rectangle.
    /// - `CornerRadius` - Physical corner radii.
    /// - `AntialiasingMode` - Active anti-aliasing policy.
    ///
    /// # Returns
    ///
    /// - `[u32; 4]` - Quadrant mask IDs (`u32::MAX` when inactive or uncached).
    pub(crate) fn resolve_quadrants(
        &mut self,
        rect: Rect,
        radius: CornerRadius,
        aa: AntialiasingMode,
    ) -> [u32; 4] {
        let mut ids: [u32; 4] = [u32::MAX; 4];
        let half_w: f32 = rect.get_width() * 0.5;
        let half_h: f32 = rect.get_height() * 0.5;
        let max_r: f32 = half_w.min(half_h).max(0.0);
        if max_r <= 0.25 {
            return ids;
        }
        let x0: f32 = rect.get_x();
        let y0: f32 = rect.get_y();
        let x1: f32 = rect.right();
        let y1: f32 = rect.bottom();
        if (x0 - x0.round()).abs() > 1e-4
            || (y0 - y0.round()).abs() > 1e-4
            || (x1 - x1.round()).abs() > 1e-4
            || (y1 - y1.round()).abs() > 1e-4
        {
            return ids;
        }
        let aa_enabled: bool = aa != AntialiasingMode::None;
        let radii: [f32; 4] = [
            radius.get_top_left().min(max_r),
            radius.get_top_right().min(max_r),
            radius.get_bottom_right().min(max_r),
            radius.get_bottom_left().min(max_r),
        ];
        for (query_val, red_val) in radii.into_iter().enumerate() {
            if red_val > 0.25 && red_val + 1.5 < half_w && red_val + 1.5 < half_h {
                let dim: u32 = (red_val + 1.0).ceil() as u32;
                if dim > 0 && dim <= CORNER_MASK_MAX_DIM {
                    ids[query_val] = self.get_or_build(red_val, query_val as u8, aa_enabled);
                }
            }
        }
        ids
    }
}

/// Multi-core lossless analytical-SDF and tile-band software rasterizer methods for `SoftwareRenderer`.
impl SoftwareRenderer {
    /// Creates a software renderer configured for `width x height` physical pixels.
    ///
    /// # Arguments
    ///
    /// - `u32` - Physical width.
    /// - `u32` - Physical height.
    /// - `RenderConfig` - Rendering configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-draw software renderer.
    #[must_use]
    pub fn with_config(width: u32, height: u32, config: RenderConfig) -> Self {
        Self::with_font_provider(width, height, config, NativeSystemFont::deterministic())
    }

    /// Creates a software renderer configured with an explicit `NativeSystemFont` provider.
    ///
    /// # Arguments
    ///
    /// - `u32` - Physical width.
    /// - `u32` - Physical height.
    /// - `RenderConfig` - Rendering configuration.
    /// - `NativeSystemFont` - Native OS or deterministic font provider.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-draw software renderer.
    #[must_use]
    pub fn with_font_provider(
        width: u32,
        height: u32,
        config: RenderConfig,
        font_provider: NativeSystemFont,
    ) -> Self {
        let allocate_cpu_fb: bool = !config.get_direct_gpu_present() && width > 0 && height > 0;
        let (
            framebuffer,
            text_layout_cache,
            clip_cap,
            prepped_cap,
            rc_cap,
            glyph_cap,
            line_cap,
            caret_cap,
        ): (
            Option<Framebuffer>,
            TextLayoutCache,
            usize,
            usize,
            usize,
            usize,
            usize,
            usize,
        ) = if allocate_cpu_fb {
            (
                Some(Framebuffer::allocate(width, height)),
                TextLayoutCache::default(),
                16,
                128,
                16,
                256,
                64,
                8,
            )
        } else {
            (None, TextLayoutCache::default(), 0, 0, 0, 0, 0, 0)
        };
        let cull_cap: usize = if allocate_cpu_fb { 128 } else { 0 };
        let sentinel_cap: usize = if allocate_cpu_fb { 16 } else { 0 };
        Self {
            framebuffer,
            glyph_atlas: GlyphAtlas::default(),
            font_provider,
            measurer: DeterministicTextMeasurer,
            text_layout_cache,
            positioned_glyph_run_cache: PositionedGlyphRunCache::default(),
            blur_horiz_scratch: Vec::new(),
            cull_keep_scratch: Vec::with_capacity(cull_cap),
            cull_compacted_scratch: Vec::with_capacity(cull_cap),
            cull_sentinels_scratch: Vec::with_capacity(sentinel_cap),
            clip_stack: Vec::with_capacity(clip_cap),
            rounded_clip_stack: Vec::with_capacity(clip_cap),
            antialiasing: config.get_antialiasing(),
            tile_size: config.get_tile_size().max(16),
            base_cache_width: 0,
            base_cache_height: 0,
            base_cache_hash: 0,
            prev_base_hash: 0,
            base_cache_pixels: Vec::new(),
            prepped_scratch: Vec::with_capacity(prepped_cap),
            rounded_clips_scratch: Vec::with_capacity(rc_cap),
            positioned_glyphs_scratch: Vec::with_capacity(glyph_cap),
            line_glyphs_scratch: Vec::with_capacity(line_cap),
            caret_rects_scratch: Vec::with_capacity(caret_cap),
            corner_mask_cache: CornerMaskCache::default(),
            prev_portal_bounds: None,
            prev_portal_scrim: None,
            prepped_bounds: None,
            prepped_fg_bounds: None,
            clip_scope_scratch: Vec::with_capacity(clip_cap),
            cached_scrim_color: None,
            cached_scrim_luts: None,
            serial_dispatches: 0,
            parallel_dispatches: 0,
            prepare_pass_count: 0,
            culled_occluded_commands: 0,
            adaptive_parallel_threshold_pixels: ADAPTIVE_PARALLEL_DEFAULT_PIXELS,
            adaptive_threshold_override: 0,
            last_serial_us: 0,
            last_parallel_us: 0,
            rendered_frames: 0,
            telemetry_enabled: false,
            high_frequency_active: false,
            hash_tiles: Vec::new(),
            hash_dirty_bits: Vec::new(),
            hash_tiles_w: 0,
            hash_tiles_h: 0,
            hash_tiles_valid: false,
            #[cfg(not(target_arch = "wasm32"))]
            band_dispatch_scratch: BandDispatchScratch::default(),
        }
    }

    /// Marks every `128x16` hash tile intersecting physical `rect` as dirty for O(dirty_tiles) incremental hashing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    /// - `Rect` - Physical pixel rectangle mutated on the current frame.
    fn mark_hash_dirty_rect(&mut self, rect: Rect) {
        let Self {
            hash_dirty_bits,
            hash_tiles_w,
            hash_tiles_h,
            hash_tiles_valid,
            ..
        } = self;
        if !*hash_tiles_valid || *hash_tiles_w == 0 || *hash_tiles_h == 0 {
            return;
        }
        let width_val: u32 = *hash_tiles_w;
        let height_val: u32 = *hash_tiles_h;
        let x0: u32 = (rect.get_x().floor().max(0.0) as u32).min(width_val);
        let y0: u32 = (rect.get_y().floor().max(0.0) as u32).min(height_val);
        let x1: u32 = (rect.right().ceil().max(0.0) as u32).min(width_val);
        let y1: u32 = (rect.bottom().ceil().max(0.0) as u32).min(height_val);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let tiles_x: u32 = width_val.div_ceil(FB_HASH_TILE_W);
        let tx0: u32 = x0 / FB_HASH_TILE_W;
        let tx1: u32 = (x1 - 1) / FB_HASH_TILE_W;
        let ty0: u32 = y0 / FB_HASH_TILE_H;
        let ty1: u32 = (y1 - 1) / FB_HASH_TILE_H;
        for ty in ty0..=ty1 {
            let row_base: usize = (ty as usize).saturating_mul(tiles_x as usize);
            for tx in tx0..=tx1 {
                let tile_idx: usize = row_base.saturating_add(tx as usize);
                let word_idx: usize = tile_idx >> 6;
                let bit_mask: u64 = 1_u64 << (tile_idx & 63);
                if let Some(word) = hash_dirty_bits.get_mut(word_idx) {
                    *word |= bit_mask;
                }
            }
        }
    }

    /// Computes a deterministic framebuffer hash bit-exact with `Framebuffer::fnv1a_hash` by rehashing only tiles dirtied since the previous hash.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic framebuffer hash bit-exact with `get_framebuffer().fnv1a_hash()`.
    #[must_use]
    pub(crate) fn incremental_framebuffer_hash(&mut self) -> u64 {
        let Self {
            framebuffer,
            hash_tiles,
            hash_dirty_bits,
            hash_tiles_w,
            hash_tiles_h,
            hash_tiles_valid,
            ..
        } = self;
        let Some(frame_pixels) = framebuffer.as_ref() else {
            return EMPTY_FRAMEBUFFER.fnv1a_hash();
        };
        let width_val: u32 = frame_pixels.get_width();
        let height_val: u32 = frame_pixels.get_height();
        if width_val == 0 || height_val == 0 || frame_pixels.get_pixels().is_empty() {
            *hash_tiles_valid = false;
            return frame_pixels.fnv1a_hash();
        }
        let tiles_x: u32 = width_val.div_ceil(FB_HASH_TILE_W);
        let tiles_y: u32 = height_val.div_ceil(FB_HASH_TILE_H);
        let total_tiles: usize = (tiles_x as usize).saturating_mul(tiles_y as usize);
        if !*hash_tiles_valid
            || *hash_tiles_w != width_val
            || *hash_tiles_h != height_val
            || hash_tiles.len() != total_tiles
        {
            hash_tiles.resize(total_tiles, 0);
            let dirty_words: usize = total_tiles.div_ceil(64);
            hash_dirty_bits.clear();
            hash_dirty_bits.resize(dirty_words, 0);
            #[cfg(not(target_arch = "wasm32"))]
            let hashed_parallel: bool = if total_tiles >= 256
                && let Some(pool) = try_get_ready_band_worker_pool()
            {
                pool.execute_hash_tiles(frame_pixels, hash_tiles.as_mut_slice(), None, tiles_x);
                true
            } else {
                false
            };
            #[cfg(target_arch = "wasm32")]
            let hashed_parallel: bool = false;
            if !hashed_parallel {
                let mut idx: usize = 0;
                for ty in 0..tiles_y {
                    for tx in 0..tiles_x {
                        hash_tiles[idx] = frame_pixels.hash_tile_fnv1a(tx, ty);
                        idx += 1;
                    }
                }
            }
            *hash_tiles_w = width_val;
            *hash_tiles_h = height_val;
            *hash_tiles_valid = true;
            return Framebuffer::fold_tile_hashes(width_val, height_val, hash_tiles.as_slice());
        }
        let mut dirty_tile_count: usize = 0;
        for &word in hash_dirty_bits.iter() {
            dirty_tile_count = dirty_tile_count.saturating_add(word.count_ones() as usize);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if dirty_tile_count >= 256
            && let Some(pool) = try_get_ready_band_worker_pool()
        {
            pool.execute_hash_tiles(
                frame_pixels,
                hash_tiles.as_mut_slice(),
                Some(hash_dirty_bits.as_slice()),
                tiles_x,
            );
            hash_dirty_bits.fill(0);
            return Framebuffer::fold_tile_hashes(width_val, height_val, hash_tiles.as_slice());
        }
        for (word_idx, word_ref) in hash_dirty_bits.iter_mut().enumerate() {
            let mut word: u64 = *word_ref;
            if word == 0 {
                continue;
            }
            *word_ref = 0;
            let base_tile: usize = word_idx << 6;
            while word != 0 {
                let bit: usize = word.trailing_zeros() as usize;
                word &= word - 1;
                let tile_idx: usize = base_tile.saturating_add(bit);
                if tile_idx < total_tiles {
                    let ty: u32 = (tile_idx / (tiles_x as usize)) as u32;
                    let tx: u32 = (tile_idx % (tiles_x as usize)) as u32;
                    hash_tiles[tile_idx] = frame_pixels.hash_tile_fnv1a(tx, ty);
                }
            }
        }
        Framebuffer::fold_tile_hashes(width_val, height_val, hash_tiles.as_slice())
    }

    /// Returns a reference to the resident RGBA8 framebuffer, or a zero-sized empty sentinel when unallocated.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `&Framebuffer` - Resident framebuffer or zero-byte empty sentinel.
    #[must_use]
    pub fn get_framebuffer(&self) -> &Framebuffer {
        self.framebuffer.as_ref().unwrap_or(&EMPTY_FRAMEBUFFER)
    }

    /// Returns the resident RGBA8 framebuffer if allocated, or `None` when GPU direct-draw skips CPU framebuffer allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Framebuffer>` - Resident framebuffer reference, if present.
    #[must_use]
    pub fn framebuffer_opt(&self) -> Option<&Framebuffer> {
        let Self { framebuffer, .. } = self;
        framebuffer.as_ref()
    }

    /// Returns total allocated CPU framebuffer bytes currently held by this software renderer (`0` when unallocated).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Allocated CPU RGBA8 framebuffer byte count.
    #[must_use]
    pub fn allocated_framebuffer_bytes(&self) -> usize {
        let Self { framebuffer, .. } = self;
        framebuffer.as_ref().map_or(0, Framebuffer::allocated_bytes)
    }

    /// Releases the resident CPU RGBA8 framebuffer and cached portal backdrop bytes to reclaim host RAM in GPU direct-draw mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    pub fn release_framebuffer(&mut self) {
        let Self {
            framebuffer,
            base_cache_width,
            base_cache_height,
            base_cache_hash,
            prev_base_hash,
            base_cache_pixels,
            prev_portal_bounds,
            prev_portal_scrim,
            ..
        } = self;
        *framebuffer = None;
        *base_cache_width = 0;
        *base_cache_height = 0;
        *base_cache_hash = 0;
        *prev_base_hash = 0;
        base_cache_pixels.clear();
        base_cache_pixels.shrink_to_fit();
        *prev_portal_bounds = None;
        *prev_portal_scrim = None;
    }

    /// Ensures the internal RGBA8 framebuffer is allocated and resized to `width x height`, returning `(&mut Framebuffer, resized)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    /// - `u32` - Required physical width in pixels.
    /// - `u32` - Required physical height in pixels.
    ///
    /// # Returns
    ///
    /// - `(&mut Framebuffer, bool)` - Mutable framebuffer reference and whether allocation or resize occurred.
    pub(crate) fn ensure_framebuffer(
        &mut self,
        width: u32,
        height: u32,
    ) -> (&mut Framebuffer, bool) {
        let Self { framebuffer, .. } = self;
        let mut resized: bool = false;
        let target_framebuffer: &mut Framebuffer = framebuffer.get_or_insert_with(|| {
            resized = true;
            Framebuffer::allocate(width, height)
        });
        if !resized {
            resized = target_framebuffer.resize(width, height);
        }
        (target_framebuffer, resized)
    }

    /// Replaces the active native/deterministic font provider and invalidates cached positioned glyph runs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    /// - `NativeSystemFont` - Replacement font provider.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable renderer for call chaining.
    pub fn set_font_provider(&mut self, font_provider: NativeSystemFont) -> &mut Self {
        let Self {
            font_provider: slot,
            positioned_glyph_run_cache,
            ..
        } = self;
        *slot = font_provider;
        positioned_glyph_run_cache.clear();
        self
    }

    /// Updates adaptive worker-pool hybrid spin mode (`true` = active animation/scroll ~3072 spins, `false` = immediate 0-spin park).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    /// - `bool` - Whether high-frequency animation or scrolling is currently active.
    pub fn set_high_frequency_active(&mut self, active: bool) {
        let Self {
            high_frequency_active,
            ..
        } = self;
        *high_frequency_active = active;
        set_band_worker_spin_active(active);
    }

    /// Returns the current persistent horizontal scratch buffer capacity (in RGBA pixels) retained for separable `BackdropBlur`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Allocated scratch capacity in RGBA pixels.
    #[must_use]
    pub fn blur_scratch_capacity(&self) -> usize {
        self.get_blur_horiz_scratch().capacity()
    }

    /// Returns the retained portal backdrop base-cache capacity in bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Allocated base-cache capacity in bytes.
    #[must_use]
    pub fn base_cache_capacity(&self) -> usize {
        self.get_base_cache_pixels().capacity()
    }

    /// Returns the retained physical clip-stack scratch capacity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Allocated clip-stack capacity in rectangles.
    #[must_use]
    pub fn clip_scratch_capacity(&self) -> usize {
        self.get_clip_stack().capacity()
    }

    /// Returns cumulative `PositionedGlyphRunCache` telemetry `(hits, misses, cached_entries)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64, usize)` - Tuple `(cache_hits, cache_misses, entry_count)`.
    #[must_use]
    pub fn positioned_glyph_run_cache_stats(&self) -> (u64, u64, usize) {
        self.get_positioned_glyph_run_cache().stats()
    }

    /// Records completion of a rendered frame and triggers asynchronous `BandWorkerPool` warm-up strictly after Frame 1.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    fn finish_frame_render(&mut self) {
        let was_first_frame: bool = self.get_rendered_frames() == 0;
        let Self {
            rendered_frames, ..
        } = self;
        *rendered_frames = rendered_frames.saturating_add(1);
        if was_first_frame {
            warm_band_worker_pool_async();
        }
    }

    /// Configures an explicit pixel-area threshold for serial-vs-parallel band dispatch (`None` re-enables adaptive tuning).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    /// - `Option<usize>` - Explicit minimum damaged pixel area before waking band workers, or `None` for automatic adaptation.
    pub fn set_adaptive_parallel_threshold(&mut self, min_pixels: Option<usize>) {
        let Self {
            adaptive_threshold_override,
            adaptive_parallel_threshold_pixels,
            ..
        } = self;
        match min_pixels {
            Some(px) => {
                let clamped: usize = px.max(1);
                *adaptive_threshold_override = clamped;
                *adaptive_parallel_threshold_pixels = clamped;
            }
            None => {
                *adaptive_threshold_override = 0;
                *adaptive_parallel_threshold_pixels = ADAPTIVE_PARALLEL_DEFAULT_PIXELS;
            }
        }
    }

    /// Returns the currently active pixel-area threshold separating serial execution from parallel band dispatch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Active minimum damaged pixel area required before waking worker threads.
    #[must_use]
    pub fn adaptive_parallel_threshold(&self) -> usize {
        if self.get_adaptive_threshold_override() > 0 {
            self.get_adaptive_threshold_override()
        } else if self.get_adaptive_parallel_threshold_pixels() > 0 {
            self.get_adaptive_parallel_threshold_pixels()
        } else {
            ADAPTIVE_PARALLEL_DEFAULT_PIXELS
        }
    }

    /// Detects whether `prepped_scratch[0]` is a pure full-viewport borderless unrounded translucent scrim.
    ///
    /// # Arguments
    ///
    /// - `&[DrawCommand]` - Full display list commands.
    /// - `&[PreppedCommand]` - Prepped portal commands.
    /// - `(u32, u32, f32)` - Tuple `(phys_w, phys_h, scale)`.
    ///
    /// # Returns
    ///
    /// - `Option<Color>` - Full-viewport translucent scrim color if fusable into backdrop restore.
    #[must_use]
    fn detect_full_viewport_scrim(
        commands: &[DrawCommand],
        prepped: &[PreppedCommand],
        dims: (u32, u32, f32),
    ) -> Option<Color> {
        let (phys_w, phys_h, scale): (u32, u32, f32) = dims;
        let first: &PreppedCommand = prepped.first()?;
        if first.get_cmd_index() == usize::MAX || first.get_rounded_clip_len() != 0 {
            return None;
        }
        let clip: Rect = first.get_active_clip();
        let fw: f32 = phys_w as f32;
        let fh: f32 = phys_h as f32;
        if clip.get_x() > 0.0 || clip.get_y() > 0.0 || clip.right() < fw || clip.bottom() < fh {
            return None;
        }
        if let DrawCommand::FillRoundedRect {
            rect,
            color,
            radius,
            border,
        } = &commands[first.get_cmd_index()]
        {
            let sa: u8 = color.get_alpha();
            if sa > 0 && sa < 255 && radius.max_radius() <= 0.0 && border.get_width() <= 0.0 {
                let phys: Rect = snap_physical_rect(*rect, scale);
                if phys.get_x() <= 0.0
                    && phys.get_y() <= 0.0
                    && phys.right() >= fw
                    && phys.bottom() >= fh
                {
                    return Some(*color);
                }
            }
        }
        None
    }

    /// Computes the clamped integer physical pixel area covered by `rect` within `(phys_w, phys_h)`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Physical rectangle to measure.
    /// - `u32` - Surface physical width.
    /// - `u32` - Surface physical height.
    ///
    /// # Returns
    ///
    /// - `usize` - Clamped integer pixel count.
    #[must_use]
    fn rect_pixel_area(rect: Rect, phys_w: u32, phys_h: u32) -> usize {
        let x0: u32 = (rect.get_x().floor().max(0.0) as u32).min(phys_w);
        let y0: u32 = (rect.get_y().floor().max(0.0) as u32).min(phys_h);
        let x1: u32 = (rect.right().ceil().max(0.0) as u32).clamp(x0, phys_w);
        let y1: u32 = (rect.bottom().ceil().max(0.0) as u32).clamp(y0, phys_h);
        ((x1 - x0) as usize).saturating_mul((y1 - y0) as usize)
    }

    /// Invalidates cached portal backdrop and incremental framebuffer tile-hash state after a framebuffer resize or orientation swap.
    pub(crate) fn invalidate_resize_caches(&mut self) {
        self.set_base_cache_hash(0);
        self.set_prev_base_hash(0);
        self.set_base_cache_width(0);
        self.set_base_cache_height(0);
        self.set_prev_portal_bounds(None);
        self.set_prev_portal_scrim(None);
        let Self {
            hash_tiles_valid, ..
        } = self;
        *hash_tiles_valid = false;
    }

    /// Ensures the internal RGBA8 framebuffer matches `width x height` and invalidates resize-sensitive caches when dimensions change.
    ///
    /// # Arguments
    ///
    /// - `u32` - Required physical width in pixels.
    /// - `u32` - Required physical height in pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the framebuffer was allocated or resized.
    pub(crate) fn resize_framebuffer_and_invalidate(&mut self, width: u32, height: u32) -> bool {
        let resized: bool = self.ensure_framebuffer(width, height).1;
        if resized {
            self.invalidate_resize_caches();
        }
        resized
    }

    /// Rasterizes `display_list` into the internal `Framebuffer` clipped to `damage` using multi-core parallel horizontal bands and dirty-rect scoped portal backdrop caching.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Backend-agnostic draw command stream.
    /// - `DamageRegion` - Optional dirty damage region for partial rasterization.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Tuple of `(tiles_updated, pixels_shaded)`.
    pub fn render(&mut self, display_list: &DisplayList, damage: DamageRegion) -> (usize, usize) {
        self.render_with_physical_size(display_list, damage, None)
    }

    /// Rasterizes `display_list` into the internal `Framebuffer` using authoritative physical backing dimensions when provided.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Backend-agnostic draw command stream.
    /// - `DamageRegion` - Optional dirty damage region for partial rasterization.
    /// - `Option<(u32, u32)>` - Authoritative `(physical_width, physical_height)` preventing `(logical * scale).round()` drift.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Tuple of `(tiles_updated, pixels_shaded)`.
    pub fn render_with_physical_size(
        &mut self,
        display_list: &DisplayList,
        damage: DamageRegion,
        physical_size: Option<(u32, u32)>,
    ) -> (usize, usize) {
        let scale: f32 = sanitize_render_scale(display_list.get_scale_factor()).max(0.5);
        let (phys_w, phys_h): (u32, u32) =
            sanitize_physical_dims(physical_size, display_list.get_viewport(), scale);
        let resized: bool = self.resize_framebuffer_and_invalidate(phys_w, phys_h);
        let effective_damage: DamageRegion = if resized {
            DamageRegion::full()
        } else {
            damage
        };
        let (norm_rects, norm_count): ([Rect; 8], usize) =
            effective_damage.normalized_rects(phys_w, phys_h);
        if norm_count == 0 {
            return (0, 0);
        }
        let tile_sz: u32 = self.get_tile_size().max(16);
        let commands: &[DrawCommand] = display_list.get_commands().as_slice();
        let split: usize = display_list.get_portal_split_index().min(commands.len());
        let has_portals: bool = split > 0 && split < commands.len();
        if norm_count > 1 {
            let mut sum_area: usize = 0;
            for sub in norm_rects.iter().take(norm_count) {
                sum_area = sum_area.saturating_add(Self::rect_pixel_area(*sub, phys_w, phys_h));
            }
            let union_clip_opt: Option<Rect> = effective_damage.resolve(phys_w, phys_h);
            let union_area: usize = union_clip_opt.map_or(0, |rect_bounds: Rect| {
                Self::rect_pixel_area(rect_bounds, phys_w, phys_h)
            });
            if sum_area.saturating_mul(4) < union_area.saturating_mul(3)
                && let Some(union_clip) = union_clip_opt
            {
                if !has_portals {
                    self.set_prev_base_hash(0);
                }
                self.set_prev_portal_bounds(None);
                self.set_prev_portal_scrim(None);
                self.prepare_frame_range(
                    display_list,
                    (0, commands.len()),
                    union_clip,
                    &norm_rects[..norm_count],
                    (phys_w, phys_h, scale),
                );
                let mut total_tiles: usize = 0;
                let mut total_shaded: usize = 0;
                for sub_clip in norm_rects.iter().take(norm_count).copied() {
                    let tx: usize =
                        ((sub_clip.get_width().ceil() as u32).div_ceil(tile_sz)) as usize;
                    let ty: usize =
                        ((sub_clip.get_height().ceil() as u32).div_ceil(tile_sz)) as usize;
                    total_tiles = total_tiles.saturating_add(tx.saturating_mul(ty));
                    let shaded: usize = self.execute_prepared_bands(
                        commands,
                        sub_clip,
                        (phys_w, phys_h, scale),
                        (false, None, 0),
                    );
                    self.mark_hash_dirty_rect(sub_clip);
                    total_shaded = total_shaded.saturating_add(shaded);
                }
                self.finish_frame_render();
                return (total_tiles, total_shaded);
            }
        }
        let root_clip: Rect = if norm_count == 1 {
            norm_rects[0]
        } else {
            let Some(resolved) = effective_damage.resolve(phys_w, phys_h) else {
                return (0, 0);
            };
            resolved
        };
        let tiles_x: usize = ((root_clip.get_width().ceil() as u32).div_ceil(tile_sz)) as usize;
        let tiles_y: usize = ((root_clip.get_height().ceil() as u32).div_ceil(tile_sz)) as usize;
        let tiles_updated: usize = tiles_x.saturating_mul(tiles_y);
        let is_full_frame: bool = root_clip.get_x() <= 0.0
            && root_clip.get_y() <= 0.0
            && root_clip.get_width() >= (phys_w as f32)
            && root_clip.get_height() >= (phys_h as f32);
        if has_portals && is_full_frame {
            let base_hash: u64 = display_list.base_layer_hash();
            let fb_len: usize = self
                .framebuffer_opt()
                .map_or(0, |target_framebuffer: &Framebuffer| {
                    target_framebuffer.get_pixels().len()
                });
            let cache_hit: bool = base_hash != 0
                && self.get_base_cache_hash() == base_hash
                && self.get_base_cache_width() == phys_w
                && self.get_base_cache_height() == phys_h
                && self.get_base_cache_pixels().len() == fb_len;
            if cache_hit {
                self.prepare_frame_range(
                    display_list,
                    (split, commands.len()),
                    root_clip,
                    &[],
                    (phys_w, phys_h, scale),
                );
                let cur_scrim: Option<Color> = Self::detect_full_viewport_scrim(
                    commands,
                    self.get_prepped_scratch().as_slice(),
                    (phys_w, phys_h, scale),
                );
                let (cur_fg_bounds, prev_scrim, prev_bounds): (
                    Option<Rect>,
                    Option<Color>,
                    Option<Rect>,
                ) = {
                    let Self {
                        prepped_fg_bounds,
                        prepped_bounds,
                        prev_portal_scrim,
                        prev_portal_bounds,
                        ..
                    } = self;
                    let fg: Option<Rect> = if cur_scrim.is_some() {
                        *prepped_fg_bounds
                    } else {
                        *prepped_bounds
                    };
                    (fg, *prev_portal_scrim, *prev_portal_bounds)
                };
                self.set_prev_portal_scrim(cur_scrim);
                self.set_prev_portal_bounds(cur_fg_bounds);
                let prepped_start: usize = usize::from(cur_scrim.is_some());
                let (portal_rects, portal_count): ([Rect; 8], usize) =
                    if cur_scrim == prev_scrim && prev_bounds.is_some() {
                        let mut portal_damage: DamageRegion = DamageRegion::default();
                        if let Some(prev_r) = prev_bounds {
                            portal_damage.add_rect(prev_r);
                        }
                        if let Some(cur_r) = cur_fg_bounds {
                            portal_damage.add_rect(cur_r);
                        }
                        portal_damage.normalized_rects(phys_w, phys_h)
                    } else {
                        let mut full_arr: [Rect; 8] = [Rect::default(); 8];
                        full_arr[0] = root_clip;
                        (full_arr, 1)
                    };
                if portal_count == 0 {
                    self.finish_frame_render();
                    return (tiles_updated, 1);
                }
                let mut total_portal_shaded: usize = 0;
                for dirty_clip in portal_rects.iter().take(portal_count).copied() {
                    let scrim_shaded: usize = if cur_scrim.is_some() {
                        Self::rect_pixel_area(dirty_clip, phys_w, phys_h)
                    } else {
                        0
                    };
                    let band_shaded: usize = self.execute_prepared_bands(
                        commands,
                        dirty_clip,
                        (phys_w, phys_h, scale),
                        (true, cur_scrim, prepped_start),
                    );
                    self.mark_hash_dirty_rect(dirty_clip);
                    total_portal_shaded = total_portal_shaded
                        .saturating_add(scrim_shaded)
                        .saturating_add(band_shaded);
                }
                self.finish_frame_render();
                return (tiles_updated, total_portal_shaded.max(1));
            }
            self.prepare_frame_range(
                display_list,
                (0, split),
                root_clip,
                &[],
                (phys_w, phys_h, scale),
            );
            let base_shaded: usize = self.execute_prepared_bands(
                commands,
                root_clip,
                (phys_w, phys_h, scale),
                (false, None, 0),
            );
            let base_stable: bool = base_hash != 0 && self.get_prev_base_hash() == base_hash;
            self.set_prev_base_hash(base_hash);
            if base_stable {
                let Self {
                    framebuffer,
                    base_cache_pixels,
                    base_cache_width,
                    base_cache_height,
                    base_cache_hash,
                    ..
                } = self;
                if let Some(frame_pixels) = framebuffer.as_ref() {
                    let src_pixels: &[u8] = frame_pixels.get_pixels().as_slice();
                    if base_cache_pixels.len() == src_pixels.len() {
                        base_cache_pixels.copy_from_slice(src_pixels);
                    } else {
                        base_cache_pixels.clear();
                        base_cache_pixels.extend_from_slice(src_pixels);
                    }
                    *base_cache_width = phys_w;
                    *base_cache_height = phys_h;
                    *base_cache_hash = base_hash;
                }
            }
            self.prepare_frame_range(
                display_list,
                (split, commands.len()),
                root_clip,
                &[],
                (phys_w, phys_h, scale),
            );
            let cur_scrim: Option<Color> = Self::detect_full_viewport_scrim(
                commands,
                self.get_prepped_scratch().as_slice(),
                (phys_w, phys_h, scale),
            );
            let cur_fg_bounds: Option<Rect> = {
                let Self {
                    prepped_fg_bounds,
                    prepped_bounds,
                    ..
                } = self;
                if cur_scrim.is_some() {
                    *prepped_fg_bounds
                } else {
                    *prepped_bounds
                }
            };
            self.set_prev_portal_scrim(cur_scrim);
            self.set_prev_portal_bounds(cur_fg_bounds);
            let portal_shaded: usize = self.execute_prepared_bands(
                commands,
                root_clip,
                (phys_w, phys_h, scale),
                (false, None, 0),
            );
            let Self {
                hash_tiles_valid, ..
            } = self;
            *hash_tiles_valid = false;
            self.finish_frame_render();
            return (tiles_updated, base_shaded.saturating_add(portal_shaded));
        }
        self.set_prev_portal_bounds(None);
        self.set_prev_portal_scrim(None);
        self.prepare_frame_range(
            display_list,
            (0, commands.len()),
            root_clip,
            &[],
            (phys_w, phys_h, scale),
        );
        let pixels_shaded: usize = self.execute_prepared_bands(
            commands,
            root_clip,
            (phys_w, phys_h, scale),
            (false, None, 0),
        );
        if is_full_frame {
            let Self {
                hash_tiles_valid, ..
            } = self;
            *hash_tiles_valid = false;
        } else {
            self.mark_hash_dirty_rect(root_clip);
        }
        self.finish_frame_render();
        (tiles_updated, pixels_shaded)
    }

    /// Executes one contiguous non-blur `PreppedCommand` slice across `BandWorkerPool` or serially, gating `Instant::now()` behind `telemetry_enabled`.
    ///
    /// # Arguments
    ///
    /// - `&mut Framebuffer` - Target mutable RGBA8 framebuffer.
    /// - `(u32, u32, u32, u32, u32)` - Tuple `(phys_w, clip_x0, clip_y0, clip_x1, clip_y1)`.
    /// - `(&[DrawCommand], &[PreppedCommand])` - Full display list commands and contiguous prepared slice.
    /// - `(BandAuxSlices<'_>, &GlyphAtlas)` - Pre-positioned glyphs/masks auxiliary slices paired with shared read-only glyph atlas.
    /// - `(f32, AntialiasingMode, BandRestoreSpec<'_>, bool, bool)` - Tuple `(scale, aa, restore_spec, allow_parallel, telemetry_enabled)`.
    /// - `(&mut u64, &mut u64, &mut usize, usize, &mut u64, &mut u64)` - Dispatch counters and adaptive threshold telemetry.
    /// - `&mut BandDispatchScratch` - Renderer-owned CSR band-binning scratch (non-WASM targets).
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixel count across the slice.
    fn execute_prepared_slice(
        framebuffer: &mut Framebuffer,
        clip_spec: (u32, u32, u32, u32, u32),
        cmd_slices: (&[DrawCommand], &[PreppedCommand]),
        aux_atlas: (BandAuxSlices<'_>, &GlyphAtlas),
        render_opts: (f32, AntialiasingMode, BandRestoreSpec<'_>, bool, bool),
        dispatch_state: (&mut u64, &mut u64, &mut usize, usize, &mut u64, &mut u64),
        #[cfg(not(target_arch = "wasm32"))] dispatch_scratch: &mut BandDispatchScratch,
    ) -> usize {
        let (aux, atlas_ref): (BandAuxSlices<'_>, &GlyphAtlas) = aux_atlas;
        let (phys_w, clip_x0, clip_y0, clip_x1, clip_y1): (u32, u32, u32, u32, u32) = clip_spec;
        let (commands, prepped_slice): (&[DrawCommand], &[PreppedCommand]) = cmd_slices;
        let (scale, aa, restore_spec, allow_parallel, telemetry_enabled): (
            f32,
            AntialiasingMode,
            BandRestoreSpec<'_>,
            bool,
            bool,
        ) = render_opts;
        let (
            serial_dispatches,
            parallel_dispatches,
            adaptive_parallel_threshold_pixels,
            adaptive_threshold_override,
            last_serial_us,
            last_parallel_us,
        ): (&mut u64, &mut u64, &mut usize, usize, &mut u64, &mut u64) = dispatch_state;
        let restore_base_cache: bool = restore_spec.base_pixels.is_some();
        if prepped_slice.is_empty() && !restore_base_cache {
            return 0;
        }
        let clip_w: u32 = clip_x1.saturating_sub(clip_x0);
        let clip_h: u32 = clip_y1.saturating_sub(clip_y0);
        if clip_w == 0 || clip_h == 0 {
            return 0;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let mut has_backdrop_blur: bool = false;
        #[cfg(not(target_arch = "wasm32"))]
        let mut complexity_bonus: usize = aux.rounded_clips.len().saturating_mul(16_384);
        #[cfg(not(target_arch = "wasm32"))]
        for item in prepped_slice.iter() {
            let idx: usize = item.get_cmd_index();
            if idx != usize::MAX {
                match &commands[idx] {
                    DrawCommand::BackdropBlur { .. } => {
                        has_backdrop_blur = true;
                        break;
                    }
                    DrawCommand::BoxShadow { .. } => {
                        complexity_bonus = complexity_bonus.saturating_add(12_288);
                    }
                    DrawCommand::TextRun { .. } => {
                        complexity_bonus = complexity_bonus.saturating_add(4_096);
                    }
                    _ => {}
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let pixel_area: usize = (clip_w as usize).saturating_mul(clip_h as usize);
        #[cfg(not(target_arch = "wasm32"))]
        let active_min_pixels: usize = if adaptive_threshold_override > 0 {
            adaptive_threshold_override
        } else if *adaptive_parallel_threshold_pixels > 0 {
            *adaptive_parallel_threshold_pixels
        } else {
            ADAPTIVE_PARALLEL_DEFAULT_PIXELS
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let many_cmds: bool =
                prepped_slice.len() >= BAND_DISPATCH_MIN_CMDS || restore_base_cache;
            let large_area: bool = pixel_area >= BAND_DISPATCH_MIN_PIXELS.saturating_mul(2);
            let enough_work: bool = many_cmds || large_area;
            if allow_parallel
                && !has_backdrop_blur
                && pixel_area >= active_min_pixels.max(SMALL_DAMAGE_SINGLE_THREAD_PIXELS)
                && clip_h >= BAND_DISPATCH_MIN_HEIGHT
                && enough_work
            {
                let effective_area: usize = pixel_area.saturating_add(complexity_bonus);
                if effective_area >= BAND_DISPATCH_MIN_PIXELS.saturating_mul(2)
                    && let Some(pool) = try_get_ready_band_worker_pool()
                {
                    let desired_threads: usize =
                        (effective_area / BAND_DISPATCH_MIN_PIXELS).clamp(1, pool.total_threads());
                    let strip_count: usize = (desired_threads.saturating_mul(2))
                        .min((clip_h / 24) as usize)
                        .max(1);
                    if strip_count > 1 && desired_threads > 1 {
                        *parallel_dispatches = parallel_dispatches.wrapping_add(1);
                        let t0_opt: Option<Instant> = if telemetry_enabled {
                            Some(Instant::now())
                        } else {
                            None
                        };
                        let shaded: usize = pool.execute(
                            framebuffer,
                            (
                                clip_y0,
                                clip_y1,
                                strip_count,
                                desired_threads.saturating_sub(1),
                            ),
                            (commands, prepped_slice),
                            (aux, atlas_ref),
                            (scale, aa, restore_spec),
                            dispatch_scratch,
                        );
                        if let Some(t0) = t0_opt {
                            let elapsed_us: u64 = t0.elapsed().as_micros() as u64;
                            *last_parallel_us = elapsed_us;
                            if adaptive_threshold_override == 0 && elapsed_us < 280 {
                                let step: usize = (active_min_pixels / 2).max(16_384);
                                *adaptive_parallel_threshold_pixels = active_min_pixels
                                    .saturating_add(step)
                                    .min(ADAPTIVE_PARALLEL_MAX_PIXELS);
                            }
                        }
                        return shaded;
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: bool = allow_parallel;
            let _: bool = telemetry_enabled;
            let _: &mut u64 = parallel_dispatches;
            let _: &mut usize = adaptive_parallel_threshold_pixels;
            let _: usize = adaptive_threshold_override;
            let _: &mut u64 = last_serial_us;
            let _: &mut u64 = last_parallel_us;
        }
        *serial_dispatches = serial_dispatches.wrapping_add(1);
        #[cfg(not(target_arch = "wasm32"))]
        let serial_t0_opt: Option<Instant> = if telemetry_enabled {
            Some(Instant::now())
        } else {
            None
        };
        let row_stride: usize = (phys_w as usize) * 4;
        let start_byte: usize = (clip_y0 as usize) * row_stride;
        let end_byte: usize = (clip_y1 as usize) * row_stride;
        let Some(slice) = framebuffer.get_mut_pixels().get_mut(start_byte..end_byte) else {
            return 0;
        };
        if let Some(src_buf) = restore_spec.base_pixels
            && let Some(src_slice) = src_buf.get(start_byte..end_byte)
        {
            restore_band_strip(
                slice,
                src_slice,
                (
                    row_stride,
                    clip_h as usize,
                    (restore_spec.x0 as usize) * 4,
                    (restore_spec.x1.saturating_sub(restore_spec.x0) as usize) * 4,
                ),
                restore_spec.scrim_luts,
            );
        }
        let mut band: PixelBand<'_> = PixelBand {
            width: phys_w,
            y_offset: clip_y0,
            height: clip_h,
            pixels: slice,
        };
        let shaded_serial: usize = Self::render_band(
            &mut band,
            commands,
            prepped_slice,
            aux,
            atlas_ref,
            (scale, aa, clip_x0, clip_x1),
        );
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(serial_t0) = serial_t0_opt {
            let elapsed_us: u64 = serial_t0.elapsed().as_micros() as u64;
            *last_serial_us = elapsed_us;
            if adaptive_threshold_override == 0 && !has_backdrop_blur {
                if pixel_area >= ADAPTIVE_PARALLEL_MIN_PIXELS && elapsed_us > 900 {
                    let step: usize = (active_min_pixels / 8).max(4096);
                    *adaptive_parallel_threshold_pixels = active_min_pixels
                        .saturating_sub(step)
                        .max(ADAPTIVE_PARALLEL_MIN_PIXELS);
                } else if pixel_area >= ADAPTIVE_PARALLEL_MIN_PIXELS && elapsed_us < 220 {
                    let step: usize = (active_min_pixels / 16).max(2048);
                    *adaptive_parallel_threshold_pixels = active_min_pixels
                        .saturating_add(step)
                        .min(ADAPTIVE_PARALLEL_MAX_PIXELS);
                }
            }
        }
        shaded_serial
    }

    /// Executes an unclipped `DrawCommand::BackdropBlur` via a parallel sliding-window separable `O(W*H)` two-pass filter with persistent scratch reuse.
    ///
    /// # Arguments
    ///
    /// - `&mut Framebuffer` - Target mutable RGBA8 framebuffer containing previously painted backdrop pixels.
    /// - `&mut Vec<[u8; 4]>` - Persistent Pass-1 horizontal scratch buffer (zero steady-state allocations).
    /// - `Rect` - Logical backdrop-blur destination rectangle.
    /// - `CornerRadius` - Logical corner radii clipping the blurred region.
    /// - `(f32, f32)` - Tuple `(blur_radius_logical, scale)`.
    /// - `Rect` - Active physical scissor clip rectangle.
    /// - `(bool, &mut u64, &mut u64)` - Tuple `(allow_parallel, serial_dispatches, parallel_dispatches)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of destination pixels updated.
    fn execute_backdrop_blur_separable(
        framebuffer: &mut Framebuffer,
        blur_horiz_scratch: &mut Vec<[u8; 4]>,
        rect: Rect,
        radius: CornerRadius,
        blur_and_scale: (f32, f32),
        clip: Rect,
        dispatch_opts: (bool, &mut u64, &mut u64),
    ) -> usize {
        let (blur_radius, scale): (f32, f32) = blur_and_scale;
        let (allow_parallel, serial_dispatches, parallel_dispatches): (bool, &mut u64, &mut u64) =
            dispatch_opts;
        let phys_rect: Rect = snap_physical_rect(rect, scale);
        let phys_radius: CornerRadius = Self::scale_radius(radius, scale);
        let phys_blur: f32 = (blur_radius * scale).clamp(0.5, BLUR_MAX_PHYS_RADIUS);
        let Some(vis) = phys_rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = framebuffer.get_width();
        let fb_h: u32 = framebuffer.get_height();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).clamp(x0, fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(fb_h);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(y0, fb_h);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let rad: u32 = kawase_matched_box_radius(phys_blur);
        let clip_x0: u32 = (clip.get_x().floor().max(0.0) as u32).min(fb_w);
        let clip_x1: u32 = (clip.right().ceil().max(0.0) as u32).clamp(clip_x0, fb_w);
        let clip_y0: u32 = (clip.get_y().floor().max(0.0) as u32).min(fb_h);
        let clip_y1: u32 = (clip.bottom().ceil().max(0.0) as u32).clamp(clip_y0, fb_h);
        let sx0: u32 = x0.saturating_sub(rad).max(clip_x0);
        let sx1: u32 = x1.saturating_add(rad).min(clip_x1);
        let sy0: u32 = y0.saturating_sub(rad).max(clip_y0);
        let sy1: u32 = y1.saturating_add(rad).min(clip_y1);
        let stroke_width: u32 = sx1.saturating_sub(sx0);
        let sh: u32 = sy1.saturating_sub(sy0);
        let needed: usize = (stroke_width as usize).saturating_mul(sh as usize);
        if needed == 0 {
            return 0;
        }
        if blur_horiz_scratch.len() < needed {
            blur_horiz_scratch.resize(needed, [0, 0, 0, 0]);
        }
        let fb_pixels: &mut [u8] = framebuffer.get_mut_pixels().as_mut_slice();
        let desc: BlurPassDesc = BlurPassDesc {
            #[cfg(not(target_arch = "wasm32"))]
            fb_ptr: RawAddr::from_mut_ptr(fb_pixels.as_mut_ptr()).as_usize(),
            #[cfg(not(target_arch = "wasm32"))]
            fb_len: fb_pixels.len(),
            fb_w,
            #[cfg(not(target_arch = "wasm32"))]
            horiz_ptr: RawAddr::from_mut_ptr(blur_horiz_scratch.as_mut_ptr()).as_usize(),
            #[cfg(not(target_arch = "wasm32"))]
            horiz_len: needed,
            sx0,
            sy0,
            sw: stroke_width,
            sh,
            x0,
            x1,
            y0,
            y1,
            rad,
            inv_win_q24: blur_inv_window_q24(rad),
            has_radius: phys_radius.max_radius() > 0.25,
            rect: phys_rect,
            radius: phys_radius,
            #[cfg(not(target_arch = "wasm32"))]
            strip_count: 1,
            #[cfg(not(target_arch = "wasm32"))]
            strip_rows: 1,
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let blur_h: u32 = y1.saturating_sub(y0);
            let blur_area: usize =
                ((x1.saturating_sub(x0)) as usize).saturating_mul(blur_h as usize);
            if allow_parallel
                && blur_area >= BLUR_PARALLEL_MIN_PIXELS
                && blur_h >= BLUR_PARALLEL_MIN_HEIGHT
                && let Some(pool) = try_get_ready_band_worker_pool()
            {
                let desired_threads: usize =
                    (blur_area / BLUR_PARALLEL_MIN_PIXELS).clamp(1, pool.total_threads());
                if desired_threads > 1 {
                    let mut pass_desc: BlurPassDesc = desc;
                    let h_strips: usize = desired_threads
                        .saturating_mul(2)
                        .min((sh / 8).max(1) as usize)
                        .max(1);
                    if h_strips > 1 {
                        pass_desc.strip_count = h_strips;
                        pass_desc.strip_rows = sh.div_ceil(h_strips as u32).max(1);
                        let _: usize = pool.execute_blur_pass(
                            BandJobKind::BlurHoriz,
                            pass_desc,
                            desired_threads.saturating_sub(1),
                        );
                    } else {
                        blur_horiz_strip(&pass_desc, 0, sh as usize);
                    }
                    let v_strips: usize = desired_threads
                        .saturating_mul(2)
                        .min((blur_h / 8).max(1) as usize)
                        .max(1);
                    if v_strips > 1 {
                        pass_desc.strip_count = v_strips;
                        pass_desc.strip_rows = blur_h.div_ceil(v_strips as u32).max(1);
                        *parallel_dispatches = parallel_dispatches.wrapping_add(1);
                        return pool.execute_blur_pass(
                            BandJobKind::BlurVert,
                            pass_desc,
                            desired_threads.saturating_sub(1),
                        );
                    }
                    *serial_dispatches = serial_dispatches.wrapping_add(1);
                    return blur_vert_strip(&pass_desc, y0, y1);
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: bool = allow_parallel;
            let _: &mut u64 = parallel_dispatches;
        }
        *serial_dispatches = serial_dispatches.wrapping_add(1);
        let horiz_slice: &mut [[u8; 4]] = &mut blur_horiz_scratch[..needed];
        blur_horiz_strip_slices(fb_pixels, horiz_slice, &desc, (0, sh as usize));
        let fb_stride: usize = (fb_w as usize) * 4;
        let strip_start: usize = (y0 as usize).saturating_mul(fb_stride);
        let strip_end: usize = (y1 as usize).saturating_mul(fb_stride);
        let Some(fb_strip) = fb_pixels.get_mut(strip_start..strip_end) else {
            return 0;
        };
        blur_vert_strip_slices(fb_strip, horiz_slice, &desc, (y0, y1))
    }

    /// Executes prepared scratch buffers across horizontal bands with parallel separable `BackdropBlur`, optional dirty-rect backdrop restore, and fused scrim LUT.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer holding populated scratch buffers.
    /// - `&[DrawCommand]` - Full frame draw command slice.
    /// - `Rect` - Root physical damage clip rectangle.
    /// - `(u32, u32, f32)` - Tuple `(phys_w, phys_h, scale)`.
    /// - `(bool, Option<Color>, usize)` - Tuple `(restore_base_cache, fused_scrim_color, prepped_start)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixel count.
    fn execute_prepared_bands(
        &mut self,
        commands: &[DrawCommand],
        root_clip: Rect,
        dims: (u32, u32, f32),
        restore_opts: (bool, Option<Color>, usize),
    ) -> usize {
        let (phys_w, phys_h, scale): (u32, u32, f32) = dims;
        let (restore_base_cache, scrim_color, prepped_start): (bool, Option<Color>, usize) =
            restore_opts;
        let clip_x0: u32 = (root_clip.get_x().floor().max(0.0) as u32).min(phys_w);
        let clip_y0: u32 = (root_clip.get_y().floor().max(0.0) as u32).min(phys_h);
        let clip_x1: u32 = (root_clip.right().ceil().max(0.0) as u32).clamp(clip_x0, phys_w);
        let clip_y1: u32 = (root_clip.bottom().ceil().max(0.0) as u32).clamp(clip_y0, phys_h);
        let clip_w: u32 = clip_x1.saturating_sub(clip_x0);
        let clip_h: u32 = clip_y1.saturating_sub(clip_y0);
        if clip_w == 0 || clip_h == 0 {
            return 0;
        }
        let Self {
            framebuffer,
            glyph_atlas,
            blur_horiz_scratch,
            base_cache_pixels,
            prepped_scratch,
            positioned_glyphs_scratch,
            caret_rects_scratch,
            rounded_clips_scratch,
            corner_mask_cache,
            antialiasing,
            cached_scrim_color,
            cached_scrim_luts,
            serial_dispatches,
            parallel_dispatches,
            adaptive_parallel_threshold_pixels,
            adaptive_threshold_override,
            last_serial_us,
            last_parallel_us,
            rendered_frames,
            telemetry_enabled,
            #[cfg(not(target_arch = "wasm32"))]
            band_dispatch_scratch,
            ..
        } = self;
        let Some(frame_pixels) = framebuffer.as_mut() else {
            return 0;
        };
        let aa: AntialiasingMode = *antialiasing;
        let allow_parallel: bool = *rendered_frames > 0
            || (clip_w as usize).saturating_mul(clip_h as usize) >= FIRST_FRAME_PARALLEL_MIN_PIXELS;
        let record_timing: bool = *telemetry_enabled;
        let threshold_override: usize = *adaptive_threshold_override;
        let clamped_start: usize = prepped_start.min(prepped_scratch.len());
        let prepped_slice: &[PreppedCommand] = &prepped_scratch.as_slice()[clamped_start..];
        if prepped_slice.is_empty() && !restore_base_cache {
            return 0;
        }
        let scrim_luts_ref: Option<&[[u8; 256]; 4]> = if let Some(scrim_c) = scrim_color {
            if *cached_scrim_color != Some(scrim_c) || cached_scrim_luts.is_none() {
                *cached_scrim_color = Some(scrim_c);
                let next_luts: [[u8; 256]; 4] = build_linear_blend_luts(scrim_c);
                if let Some(existing) = cached_scrim_luts.as_deref_mut() {
                    *existing = next_luts;
                } else {
                    *cached_scrim_luts = Some(Box::new(next_luts));
                }
            }
            cached_scrim_luts.as_deref()
        } else {
            None
        };
        let aux: BandAuxSlices<'_> = BandAuxSlices {
            positioned_glyphs: positioned_glyphs_scratch.as_slice(),
            caret_rects: caret_rects_scratch.as_slice(),
            rounded_clips: rounded_clips_scratch.as_slice(),
            corner_masks: corner_mask_cache.entries(),
            band_indices: None,
        };
        let atlas_ref: &GlyphAtlas = glyph_atlas;
        let restore_spec: BandRestoreSpec<'_> = BandRestoreSpec {
            base_pixels: if restore_base_cache {
                Some(base_cache_pixels.as_slice())
            } else {
                None
            },
            x0: clip_x0,
            x1: clip_x1,
            scrim_luts: scrim_luts_ref,
        };
        let empty_restore: BandRestoreSpec<'_> = BandRestoreSpec {
            base_pixels: None,
            x0: clip_x0,
            x1: clip_x1,
            scrim_luts: None,
        };
        let mut total_shaded: usize = 0;
        let mut chunk_start: usize = 0;
        let mut pending_restore: bool = restore_base_cache;
        for (pos, item) in prepped_slice.iter().enumerate() {
            let cmd_idx: usize = item.get_cmd_index();
            if cmd_idx != usize::MAX
                && item.get_rounded_clip_len() == 0
                && let DrawCommand::BackdropBlur {
                    rect,
                    radius,
                    blur_radius,
                } = &commands[cmd_idx]
            {
                if chunk_start < pos || pending_restore {
                    let spec: BandRestoreSpec<'_> = if pending_restore {
                        restore_spec
                    } else {
                        empty_restore
                    };
                    total_shaded = total_shaded.saturating_add(Self::execute_prepared_slice(
                        frame_pixels,
                        (phys_w, clip_x0, clip_y0, clip_x1, clip_y1),
                        (commands, &prepped_slice[chunk_start..pos]),
                        (aux, atlas_ref),
                        (scale, aa, spec, allow_parallel, record_timing),
                        (
                            serial_dispatches,
                            parallel_dispatches,
                            adaptive_parallel_threshold_pixels,
                            threshold_override,
                            last_serial_us,
                            last_parallel_us,
                        ),
                        #[cfg(not(target_arch = "wasm32"))]
                        band_dispatch_scratch,
                    ));
                    pending_restore = false;
                }
                if let Some(blur_clip) = item.get_active_clip().intersect(root_clip) {
                    total_shaded =
                        total_shaded.saturating_add(Self::execute_backdrop_blur_separable(
                            frame_pixels,
                            blur_horiz_scratch,
                            *rect,
                            *radius,
                            (*blur_radius, scale),
                            blur_clip,
                            (allow_parallel, serial_dispatches, parallel_dispatches),
                        ));
                }
                chunk_start = pos + 1;
            }
        }
        if chunk_start < prepped_slice.len() || pending_restore {
            let spec: BandRestoreSpec<'_> = if pending_restore {
                restore_spec
            } else {
                empty_restore
            };
            total_shaded = total_shaded.saturating_add(Self::execute_prepared_slice(
                frame_pixels,
                (phys_w, clip_x0, clip_y0, clip_x1, clip_y1),
                (commands, &prepped_slice[chunk_start..]),
                (aux, atlas_ref),
                (scale, aa, spec, allow_parallel, record_timing),
                (
                    serial_dispatches,
                    parallel_dispatches,
                    adaptive_parallel_threshold_pixels,
                    threshold_override,
                    last_serial_us,
                    last_parallel_us,
                ),
                #[cfg(not(target_arch = "wasm32"))]
                band_dispatch_scratch,
            ));
        }
        total_shaded
    }

    /// Returns `true` when `damage_rects` is empty or `rect` overlaps at least one disjoint damage sub-rectangle.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Candidate physical primitive or clip rectangle.
    /// - `&[Rect]` - Optional disjoint physical damage sub-rectangles (empty means no sub-rect filter).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `rect` may contribute pixels to the active damage region.
    #[inline(always)]
    #[must_use]
    fn rect_intersects_any(rect: Rect, damage_rects: &[Rect]) -> bool {
        if damage_rects.is_empty() {
            return true;
        }
        for sub in damage_rects.iter() {
            if rect.intersect(*sub).is_some() {
                return true;
            }
        }
        false
    }

    /// Runs a lightweight main-thread pre-pass over `commands[range.0..range.1]` into reusable scratch buffers to resolve clips, opaque shadow cutouts, cached text layouts, and pre-positioned glyphs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable software renderer.
    /// - `&DisplayList` - Incoming command stream.
    /// - `(usize, usize)` - Command slice `(start_idx, end_idx)` into `display_list.get_commands()`.
    /// - `Rect` - Root physical damage clip rectangle.
    /// - `&[Rect]` - Optional disjoint physical damage sub-rectangles for multi-rect culling.
    /// - `(u32, u32, f32)` - Tuple `(phys_w, phys_h, scale)`.
    fn prepare_frame_range(
        &mut self,
        display_list: &DisplayList,
        range: (usize, usize),
        root_clip: Rect,
        damage_rects: &[Rect],
        dims: (u32, u32, f32),
    ) {
        let (start_idx, end_idx): (usize, usize) = range;
        let (phys_w, phys_h, scale): (u32, u32, f32) = dims;
        let commands: &[DrawCommand] = display_list.get_commands().as_slice();
        let clamped_end: usize = end_idx.min(commands.len());
        let clamped_start: usize = start_idx.min(clamped_end);
        let Self {
            glyph_atlas,
            font_provider,
            measurer,
            text_layout_cache,
            positioned_glyph_run_cache,
            cull_keep_scratch,
            cull_compacted_scratch,
            cull_sentinels_scratch,
            clip_stack,
            rounded_clip_stack,
            prepped_scratch: prepped,
            rounded_clips_scratch: rounded_clips,
            positioned_glyphs_scratch: positioned_glyphs,
            line_glyphs_scratch: line_scratch,
            caret_rects_scratch: caret_rects,
            corner_mask_cache,
            prepped_bounds,
            prepped_fg_bounds,
            clip_scope_scratch: clip_scopes,
            antialiasing,
            prepare_pass_count,
            culled_occluded_commands,
            ..
        } = self;
        *prepare_pass_count = prepare_pass_count.wrapping_add(1);
        let aa: AntialiasingMode = *antialiasing;
        prepped.clear();
        prepped.reserve(clamped_end - clamped_start);
        *prepped_bounds = None;
        *prepped_fg_bounds = None;
        rounded_clips.clear();
        positioned_glyphs.clear();
        caret_rects.clear();
        clip_stack.clear();
        clip_stack.push(root_clip);
        rounded_clip_stack.clear();
        rounded_clip_stack.push(None);
        let root_y0: u32 = (root_clip.get_y().floor().max(0.0) as u32).min(phys_h);
        let root_y1: u32 = (root_clip.bottom().ceil().max(0.0) as u32).min(phys_h);
        clip_scopes.clear();
        clip_scopes.push((root_y0, root_y1, None));
        let mut empty_clip_depth: usize = 0;
        let mut has_first_cmd: bool = false;
        glyph_atlas.evict_if_over_budget();
        positioned_glyph_run_cache.sync_atlas_epoch(glyph_atlas);
        positioned_glyph_run_cache.begin_frame();
        glyph_atlas.set_slots_pinned(true);
        text_layout_cache.evict_lru_if_needed();
        positioned_glyph_run_cache.evict_lru_if_needed();
        if corner_mask_cache.len() > CORNER_MASK_CACHE_LIMIT {
            corner_mask_cache.clear();
        }
        let pre_culled: usize = if clamped_start == 0 {
            Self::pre_setup_cull_occluded_commands(
                &commands[clamped_start..clamped_end],
                root_clip,
                (phys_w, phys_h, scale),
                cull_keep_scratch,
            )
        } else {
            0
        };
        if pre_culled > 0 {
            *culled_occluded_commands = culled_occluded_commands.saturating_add(pre_culled as u64);
        }
        for (offset, cmd) in commands[clamped_start..clamped_end].iter().enumerate() {
            if empty_clip_depth > 0 {
                match cmd {
                    DrawCommand::PushClip(_) | DrawCommand::PushRoundedClip { .. } => {
                        empty_clip_depth += 1;
                    }
                    DrawCommand::PopClip => {
                        empty_clip_depth -= 1;
                    }
                    _ => {}
                }
                continue;
            }
            if pre_culled > 0
                && !matches!(
                    cmd,
                    DrawCommand::PushClip(_)
                        | DrawCommand::PushRoundedClip { .. }
                        | DrawCommand::PopClip
                )
                && !cull_keep_scratch[offset]
            {
                continue;
            }
            let cmd_index: usize = clamped_start + offset;
            let active_clip: Rect = clip_stack.last().copied().unwrap_or(root_clip);
            match cmd {
                DrawCommand::PushClip(rect) => {
                    let phys: Rect = snap_physical_rect(*rect, scale);
                    let Some(next) = active_clip.intersect(phys) else {
                        empty_clip_depth = 1;
                        continue;
                    };
                    if !Self::rect_intersects_any(next, damage_rects) {
                        empty_clip_depth = 1;
                        continue;
                    }
                    let nx0: u32 = (next.get_x().floor().max(0.0) as u32).min(phys_w);
                    let nx1: u32 = (next.right().ceil().max(0.0) as u32).min(phys_w);
                    let ny0: u32 = (next.get_y().floor().max(0.0) as u32).min(phys_h);
                    let ny1: u32 = (next.bottom().ceil().max(0.0) as u32).min(phys_h);
                    if nx0 >= nx1 || ny0 >= ny1 {
                        empty_clip_depth = 1;
                        continue;
                    }
                    clip_stack.push(next);
                    rounded_clip_stack.push(None);
                    let (parent_y0, parent_y1, _): (u32, u32, Option<usize>) = clip_scopes
                        .last()
                        .copied()
                        .unwrap_or((root_y0, root_y1, None));
                    if ny0 > parent_y0 || ny1 < parent_y1 {
                        let slot_idx: usize = prepped.len();
                        prepped.push(PreppedCommand {
                            cmd_index: usize::MAX,
                            active_clip: next,
                            y0: ny0,
                            y1: ny1,
                            opaque_cutout_h: Rect::default(),
                            opaque_cutout_v: Rect::default(),
                            glyph_run_start: 0,
                            glyph_run_len: 0,
                            caret_rect_idx: u32::MAX,
                            rounded_clip_start: 0,
                            rounded_clip_len: 0,
                            skip_delta: 1,
                        });
                        clip_scopes.push((ny0, ny1, Some(slot_idx)));
                    } else {
                        clip_scopes.push((parent_y0, parent_y1, None));
                    }
                }
                DrawCommand::PushRoundedClip { rect, radius } => {
                    let phys: Rect = snap_physical_rect(*rect, scale);
                    let Some(next) = active_clip.intersect(phys) else {
                        empty_clip_depth = 1;
                        continue;
                    };
                    if !Self::rect_intersects_any(next, damage_rects) {
                        empty_clip_depth = 1;
                        continue;
                    }
                    let nx0: u32 = (next.get_x().floor().max(0.0) as u32).min(phys_w);
                    let nx1: u32 = (next.right().ceil().max(0.0) as u32).min(phys_w);
                    let ny0: u32 = (next.get_y().floor().max(0.0) as u32).min(phys_h);
                    let ny1: u32 = (next.bottom().ceil().max(0.0) as u32).min(phys_h);
                    if nx0 >= nx1 || ny0 >= ny1 {
                        empty_clip_depth = 1;
                        continue;
                    }
                    clip_stack.push(next);
                    let phys_r: CornerRadius = Self::scale_radius(*radius, scale);
                    if phys.get_width() > 0.0
                        && phys.get_height() > 0.0
                        && phys_r.max_radius() > 0.25
                    {
                        let corner_mask_ids: [u32; 4] =
                            corner_mask_cache.resolve_quadrants(phys, phys_r, aa);
                        rounded_clip_stack.push(Some(RoundedClipMask {
                            rect: phys,
                            radius: phys_r,
                            corner_mask_ids,
                        }));
                    } else {
                        rounded_clip_stack.push(None);
                    }
                    let (parent_y0, parent_y1, _): (u32, u32, Option<usize>) = clip_scopes
                        .last()
                        .copied()
                        .unwrap_or((root_y0, root_y1, None));
                    if ny0 > parent_y0 || ny1 < parent_y1 {
                        let slot_idx: usize = prepped.len();
                        prepped.push(PreppedCommand {
                            cmd_index: usize::MAX,
                            active_clip: next,
                            y0: ny0,
                            y1: ny1,
                            opaque_cutout_h: Rect::default(),
                            opaque_cutout_v: Rect::default(),
                            glyph_run_start: 0,
                            glyph_run_len: 0,
                            caret_rect_idx: u32::MAX,
                            rounded_clip_start: 0,
                            rounded_clip_len: 0,
                            skip_delta: 1,
                        });
                        clip_scopes.push((ny0, ny1, Some(slot_idx)));
                    } else {
                        clip_scopes.push((parent_y0, parent_y1, None));
                    }
                }
                DrawCommand::PopClip => {
                    if clip_stack.len() > 1 {
                        clip_stack.pop();
                        let _: Option<Option<RoundedClipMask>> = rounded_clip_stack.pop();
                        if let Some((_, _, Some(slot_idx))) = clip_scopes.pop() {
                            let span_len: usize = prepped.len().saturating_sub(slot_idx);
                            if span_len <= 1 {
                                prepped.truncate(slot_idx);
                            } else if span_len == 2 {
                                let only_cmd: PreppedCommand = prepped[slot_idx + 1];
                                prepped[slot_idx] = only_cmd;
                                let _: Option<PreppedCommand> = prepped.pop();
                            } else {
                                prepped[slot_idx].skip_delta = span_len as u32;
                            }
                        }
                    }
                }
                DrawCommand::Clear(clear_color) => {
                    let y0: u32 = (active_clip.get_y().floor().max(0.0) as u32).min(phys_h);
                    let y1: u32 = (active_clip.bottom().ceil().max(0.0) as u32).min(phys_h);
                    if y0 < y1 {
                        let (mut rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                            rounded_clip_stack.as_slice(),
                            rounded_clips,
                            active_clip,
                        );
                        let covers_root: bool = active_clip.get_x() <= root_clip.get_x()
                            && active_clip.get_y() <= root_clip.get_y()
                            && active_clip.right() >= root_clip.right()
                            && active_clip.bottom() >= root_clip.bottom();
                        let no_open_sentinels: bool = clip_scopes
                            .iter()
                            .all(|&(_, _, slot): &(u32, u32, Option<usize>)| slot.is_none());
                        if clamped_start == 0
                            && !prepped.is_empty()
                            && rc_len == 0
                            && clear_color.get_alpha() == 255
                            && covers_root
                            && no_open_sentinels
                        {
                            prepped.clear();
                            rounded_clips.clear();
                            positioned_glyphs.clear();
                            caret_rects.clear();
                            *prepped_bounds = None;
                            *prepped_fg_bounds = None;
                            has_first_cmd = false;
                            rc_start = 0;
                        }
                        if has_first_cmd {
                            expand_opt_rect(prepped_fg_bounds, active_clip);
                        }
                        has_first_cmd = true;
                        expand_opt_rect(prepped_bounds, active_clip);
                        let (cut_h, cut_v): (Rect, Rect) = if rc_len == 0
                            && cmd_index + 1 < clamped_end
                            && clear_color.get_alpha() == 255
                        {
                            Self::resolve_opaque_clear_cutout(commands.get(cmd_index + 1), scale)
                        } else {
                            (Rect::default(), Rect::default())
                        };
                        prepped.push(PreppedCommand {
                            cmd_index,
                            active_clip,
                            y0,
                            y1,
                            opaque_cutout_h: cut_h,
                            opaque_cutout_v: cut_v,
                            glyph_run_start: 0,
                            glyph_run_len: 0,
                            caret_rect_idx: u32::MAX,
                            rounded_clip_start: rc_start,
                            rounded_clip_len: rc_len,
                            skip_delta: 0,
                        });
                    }
                }
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    border,
                } => {
                    let phys: Rect = snap_physical_rect(*rect, scale);
                    if let Some(vis) = phys.intersect(active_clip)
                        && Self::rect_intersects_any(vis, damage_rects)
                    {
                        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(phys_h);
                        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                        if y0 < y1 {
                            let (mut rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                                rounded_clip_stack.as_slice(),
                                rounded_clips,
                                vis,
                            );
                            let no_border: bool =
                                border.get_width() <= 0.0 || border.get_color().get_alpha() == 0;
                            let covers_root: bool = vis.get_x() <= root_clip.get_x()
                                && vis.get_y() <= root_clip.get_y()
                                && vis.right() >= root_clip.right()
                                && vis.bottom() >= root_clip.bottom();
                            let no_open_sentinels: bool = clip_scopes
                                .iter()
                                .all(|&(_, _, slot): &(u32, u32, Option<usize>)| slot.is_none());
                            if clamped_start == 0
                                && !prepped.is_empty()
                                && rc_len == 0
                                && color.get_alpha() == 255
                                && radius.max_radius() <= 0.0
                                && no_border
                                && covers_root
                                && no_open_sentinels
                            {
                                prepped.clear();
                                rounded_clips.clear();
                                positioned_glyphs.clear();
                                caret_rects.clear();
                                *prepped_bounds = None;
                                *prepped_fg_bounds = None;
                                has_first_cmd = false;
                                rc_start = 0;
                            }
                            if has_first_cmd {
                                expand_opt_rect(prepped_fg_bounds, vis);
                            }
                            has_first_cmd = true;
                            expand_opt_rect(prepped_bounds, vis);
                            prepped.push(PreppedCommand {
                                cmd_index,
                                active_clip,
                                y0,
                                y1,
                                opaque_cutout_h: Rect::default(),
                                opaque_cutout_v: Rect::default(),
                                glyph_run_start: 0,
                                glyph_run_len: 0,
                                caret_rect_idx: u32::MAX,
                                rounded_clip_start: rc_start,
                                rounded_clip_len: rc_len,
                                skip_delta: 0,
                            });
                        }
                    }
                }
                DrawCommand::LinearGradientRect { rect, .. }
                | DrawCommand::RadialGradientRect { rect, .. }
                | DrawCommand::ConicGradientRect { rect, .. }
                | DrawCommand::BackdropBlur { rect, .. }
                | DrawCommand::Image { rect, .. }
                | DrawCommand::SharedImage { rect, .. }
                | DrawCommand::SpriteRegion { rect, .. }
                | DrawCommand::ExternalSurface { rect, .. } => {
                    let phys: Rect = snap_physical_rect(*rect, scale);
                    if let Some(vis) = phys.intersect(active_clip)
                        && Self::rect_intersects_any(vis, damage_rects)
                    {
                        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(phys_h);
                        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                        if y0 < y1 {
                            let (rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                                rounded_clip_stack.as_slice(),
                                rounded_clips,
                                vis,
                            );
                            if has_first_cmd {
                                expand_opt_rect(prepped_fg_bounds, vis);
                            }
                            has_first_cmd = true;
                            expand_opt_rect(prepped_bounds, vis);
                            prepped.push(PreppedCommand {
                                cmd_index,
                                active_clip,
                                y0,
                                y1,
                                opaque_cutout_h: Rect::default(),
                                opaque_cutout_v: Rect::default(),
                                glyph_run_start: 0,
                                glyph_run_len: 0,
                                caret_rect_idx: u32::MAX,
                                rounded_clip_start: rc_start,
                                rounded_clip_len: rc_len,
                                skip_delta: 0,
                            });
                        }
                    }
                }
                DrawCommand::BoxShadow { rect, shadow, .. } => {
                    if shadow.get_color().get_alpha() == 0 {
                        continue;
                    }
                    let spread: f32 = shadow.get_spread_radius() * scale;
                    let blur: f32 = (shadow.get_blur_radius().max(0.5) * scale).min(96.0);
                    let sigma: f32 = (blur * 0.5).max(0.75);
                    let pad: f32 = (sigma * 3.0).ceil();
                    let base_rect: Rect = snap_physical_rect(*rect, scale);
                    let caster_rect: Rect = Rect::new(
                        base_rect.get_x() + (shadow.get_offset_x() * scale).round() - spread,
                        base_rect.get_y() + (shadow.get_offset_y() * scale).round() - spread,
                        (base_rect.get_width() + spread * 2.0).max(1.0),
                        (base_rect.get_height() + spread * 2.0).max(1.0),
                    );
                    let shadow_rect: Rect = Rect::new(
                        caster_rect.get_x() - pad,
                        caster_rect.get_y() - pad,
                        caster_rect.get_width() + pad * 2.0,
                        caster_rect.get_height() + pad * 2.0,
                    );
                    if let Some(vis) = shadow_rect.intersect(active_clip)
                        && Self::rect_intersects_any(vis, damage_rects)
                    {
                        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(phys_h);
                        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                        if y0 < y1 {
                            let (cut_h, cut_v): (Rect, Rect) = Self::resolve_opaque_shadow_cutout(
                                commands.get(cmd_index + 1),
                                scale,
                            );
                            let (rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                                rounded_clip_stack.as_slice(),
                                rounded_clips,
                                vis,
                            );
                            if has_first_cmd {
                                expand_opt_rect(prepped_fg_bounds, vis);
                            }
                            has_first_cmd = true;
                            expand_opt_rect(prepped_bounds, vis);
                            prepped.push(PreppedCommand {
                                cmd_index,
                                active_clip,
                                y0,
                                y1,
                                opaque_cutout_h: cut_h,
                                opaque_cutout_v: cut_v,
                                glyph_run_start: 0,
                                glyph_run_len: 0,
                                caret_rect_idx: u32::MAX,
                                rounded_clip_start: rc_start,
                                rounded_clip_len: rc_len,
                                skip_delta: 0,
                            });
                        }
                    }
                }
                DrawCommand::TextRun { rect, text, style } => {
                    if text.is_empty() || style.get_color().get_alpha() == 0 {
                        continue;
                    }
                    let phys_rect: Rect = Self::scale_rect(*rect, scale);
                    let pad: f32 = style.get_font_size() * scale * 0.5;
                    let expanded: Rect = Rect::new(
                        phys_rect.get_x() - pad,
                        phys_rect.get_y() - pad,
                        phys_rect.get_width() + pad * 2.0,
                        phys_rect.get_height() + pad * 2.0,
                    );
                    let Some(vis) = expanded.intersect(active_clip) else {
                        continue;
                    };
                    if !Self::rect_intersects_any(vis, damage_rects) {
                        continue;
                    }
                    let vis_y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(phys_h);
                    let vis_y1: u32 = (vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                    if vis_y0 >= vis_y1 {
                        continue;
                    }
                    let key_hash: u64 = hash_text_layout_key(text, *style);
                    let width_bits: u32 = rect.get_width().to_bits();
                    let phys_scale_milli: u32 = (scale * 1000.0).round() as u32;
                    let base_x_phys: f32 = (rect.get_x() * scale).round();
                    let base_y_phys: f32 = (rect.get_y() * scale).round();
                    let use_native_metrics: bool = !font_provider.get_deterministic_only();
                    let wrap_w: Option<f32> = if matches!(
                        style.get_overflow(),
                        TextOverflow::Wrap | TextOverflow::Ellipsis
                    ) {
                        Some(rect.get_width().max(1.0))
                    } else {
                        None
                    };
                    let (glyph_run_start, glyph_run_len): (u32, u32) =
                        with_native_text_metrics(use_native_metrics, scale, || {
                            if text.len() <= POSITIONED_RUN_MAX_TEXT_LEN {
                                if let Some((cached_run, cached_glyphs)) =
                                    positioned_glyph_run_cache.lookup(
                                        key_hash,
                                        width_bits,
                                        phys_scale_milli,
                                    )
                                {
                                    if !cached_run.has_fractional_x || base_x_phys >= 0.0 {
                                        Self::emit_cached_glyph_run(
                                            cached_glyphs,
                                            (base_x_phys as i32, base_y_phys as i32),
                                            (active_clip, phys_w, phys_h),
                                            positioned_glyphs,
                                        )
                                    } else if let Some((line_str, line_h)) =
                                        measurer.try_single_line(text, *style, wrap_w)
                                    {
                                        Self::resolve_single_line_glyphs(
                                            (line_str, line_h),
                                            *rect,
                                            *style,
                                            (active_clip, phys_w, phys_h, scale),
                                            (glyph_atlas, font_provider),
                                            positioned_glyphs,
                                            line_scratch,
                                        )
                                    } else {
                                        Self::resolve_wrapped_text_run_glyphs(
                                            measurer,
                                            (text, wrap_w),
                                            (*rect, *style),
                                            (active_clip, phys_w, phys_h, scale),
                                            (glyph_atlas, font_provider),
                                            positioned_glyphs,
                                            line_scratch,
                                        )
                                    }
                                } else if let Some((line_str, line_h)) =
                                    measurer.try_single_line(text, *style, wrap_w)
                                {
                                    if style.get_align() == TextAlign::Left
                                        && line_str.is_ascii()
                                        && base_x_phys >= 0.0
                                    {
                                        let run_start: u32 = positioned_glyphs.len() as u32;
                                        let clip_x0_i: i32 =
                                            active_clip.get_x().ceil().max(0.0) as i32;
                                        let clip_y0_i: i32 = (active_clip.get_y().ceil().max(0.0)
                                            as i32)
                                            .min(phys_h as i32);
                                        let clip_x1_i: i32 = (active_clip.right().floor().max(0.0)
                                            as i32)
                                            .min(phys_w as i32);
                                        let clip_y1_i: i32 = (active_clip.bottom().floor().max(0.0)
                                            as i32)
                                            .min(phys_h as i32);
                                        let bx_i: i32 = base_x_phys as i32;
                                        let by_i: i32 = base_y_phys as i32;
                                        let phys_font_size: f32 = style.get_font_size() * scale;
                                        let size_tenths: u16 =
                                            (phys_font_size.clamp(6.0, 256.0) * 10.0 + 0.5) as u16;
                                        let bold: bool = style.get_weight().is_bold();
                                        let family: FontFamily = style.get_family();
                                        let italic: bool = style.get_italic();
                                        let key_meta: (u16, bool, FontFamily, bool) =
                                            (size_tenths, bold, family, italic);
                                        let ascii_table_idx: usize = glyph_atlas.ascii_table_index(
                                            size_tenths,
                                            bold,
                                            family,
                                            italic,
                                        );
                                        let line_h_phys: f32 = line_h * scale;
                                        let letter_sp: f32 = style.get_letter_spacing() * scale;
                                        let line_bytes: &[u8] = line_str.as_bytes();
                                        let space_step: f32 = if line_bytes.contains(&b' ') {
                                            measure_effective_glyph_advance_phys(' ', *style, scale)
                                        } else {
                                            0.0
                                        };
                                        let tab_step: f32 = if line_bytes.contains(&b'\t') {
                                            measure_effective_glyph_advance_phys(
                                                '\t', *style, scale,
                                            )
                                        } else {
                                            0.0
                                        };
                                        let clip_ok: bool =
                                            clip_x0_i < clip_x1_i && clip_y0_i < clip_y1_i;
                                        if positioned_glyph_run_cache.is_streaming() {
                                            positioned_glyph_run_cache.record_streaming_miss();
                                            if clip_ok {
                                                let mut pen_x: f32 = 0.0;
                                                for &byte in line_str.as_bytes() {
                                                    if byte == b' ' {
                                                        pen_x += space_step;
                                                        continue;
                                                    }
                                                    if byte == b'\t' {
                                                        pen_x += tab_step;
                                                        continue;
                                                    }
                                                    if bx_i + (pen_x.round() as i32)
                                                        >= clip_x1_i + 16
                                                    {
                                                        break;
                                                    }
                                                    let slot: u32 = glyph_atlas
                                                        .get_or_rasterize_ascii_slot_with(
                                                            ascii_table_idx,
                                                            byte,
                                                            key_meta,
                                                            font_provider,
                                                        );
                                                    let glyph: &RasterizedGlyph =
                                                        glyph_atlas.glyph_by_slot(slot);
                                                    let adv_phys: f32 =
                                                        glyph.advance_px().max(1.0) + letter_sp;
                                                    let bearing_x: f32 =
                                                        glyph.get_bearing_x() as f32;
                                                    let gx0: i32 =
                                                        bx_i + ((pen_x + bearing_x).round() as i32);
                                                    let gw_u32: u32 = glyph.get_width();
                                                    let gh_u32: u32 = glyph.get_height();
                                                    let gw_u16: u16 =
                                                        gw_u32.min(u16::MAX as u32) as u16;
                                                    let gh_u16: u16 =
                                                        gh_u32.min(u16::MAX as u32) as u16;
                                                    if gx0 + (gw_u16 as i32) > clip_x0_i
                                                        && gx0 < clip_x1_i
                                                    {
                                                        let gy0: i32 = by_i
                                                            + (glyph.line_y_offset(
                                                                line_h_phys,
                                                                phys_font_size,
                                                            )
                                                                as i32);
                                                        if gy0 < clip_y1_i
                                                            && gy0 + (gh_u16 as i32) > clip_y0_i
                                                        {
                                                            positioned_glyphs.push(
                                                                PositionedGlyph::new(
                                                                    slot, gx0, gy0, gw_u16, gh_u16,
                                                                ),
                                                            );
                                                        }
                                                    }
                                                    pen_x += adv_phys;
                                                }
                                            }
                                        } else {
                                            let (_, _): (
                                                CachedPositionedGlyphRun,
                                                &[PositionedGlyph],
                                            ) = positioned_glyph_run_cache.insert_with(
                                                (key_hash, width_bits, phys_scale_milli),
                                                line_str.len(),
                                                |out_slab: &mut Vec<PositionedGlyph>| {
                                                    let mut pen_x: f32 = 0.0;
                                                    let mut has_frac: bool = false;
                                                    let mut max_slot: u32 = 0;
                                                    for &byte in line_str.as_bytes() {
                                                        if byte == b' ' {
                                                            pen_x += space_step;
                                                            continue;
                                                        }
                                                        if byte == b'\t' {
                                                            pen_x += tab_step;
                                                            continue;
                                                        }
                                                        let slot: u32 = glyph_atlas
                                                            .get_or_rasterize_ascii_slot_with(
                                                                ascii_table_idx,
                                                                byte,
                                                                key_meta,
                                                                font_provider,
                                                            );
                                                        max_slot = max_slot.max(slot);
                                                        let glyph: &RasterizedGlyph =
                                                            glyph_atlas.glyph_by_slot(slot);
                                                        let adv_phys: f32 =
                                                            glyph.advance_px().max(1.0) + letter_sp;
                                                        let draw_x: f32 =
                                                            pen_x + (glyph.get_bearing_x() as f32);
                                                        let draw_x_round: f32 = draw_x.round();
                                                        if (draw_x - draw_x_round).abs() > 1e-4 {
                                                            has_frac = true;
                                                        }
                                                        let gw_u32: u32 = glyph.get_width();
                                                        let gh_u32: u32 = glyph.get_height();
                                                        let gw_u16: u16 =
                                                            gw_u32.min(u16::MAX as u32) as u16;
                                                        let gh_u16: u16 =
                                                            gh_u32.min(u16::MAX as u32) as u16;
                                                        let rx: i32 = draw_x_round as i32;
                                                        let ry: i32 = glyph.line_y_offset(
                                                            line_h_phys,
                                                            phys_font_size,
                                                        )
                                                            as i32;
                                                        out_slab.push(PositionedGlyph::new(
                                                            slot, rx, ry, gw_u16, gh_u16,
                                                        ));
                                                        if clip_ok {
                                                            let gx0: i32 = bx_i + rx;
                                                            let gy0: i32 = by_i + ry;
                                                            if gx0 + (gw_u16 as i32) > clip_x0_i
                                                                && gx0 < clip_x1_i
                                                                && gy0 < clip_y1_i
                                                                && gy0 + (gh_u16 as i32) > clip_y0_i
                                                            {
                                                                positioned_glyphs.push(
                                                                    PositionedGlyph::new(
                                                                        slot, gx0, gy0, gw_u16,
                                                                        gh_u16,
                                                                    ),
                                                                );
                                                            }
                                                        }
                                                        pen_x += adv_phys;
                                                    }
                                                    (has_frac, max_slot)
                                                },
                                            );
                                        }
                                        let run_len: u32 = (positioned_glyphs.len() as u32)
                                            .saturating_sub(run_start);
                                        (run_start, run_len)
                                    } else {
                                        let (cached_run, cached_glyphs): (
                                            CachedPositionedGlyphRun,
                                            &[PositionedGlyph],
                                        ) = positioned_glyph_run_cache.insert_with(
                                            (key_hash, width_bits, phys_scale_milli),
                                            line_str.len(),
                                            |out_slab: &mut Vec<PositionedGlyph>| {
                                                Self::append_single_line_positioned_glyph_run(
                                                    (line_str, line_h),
                                                    *rect,
                                                    *style,
                                                    scale,
                                                    (glyph_atlas, font_provider),
                                                    line_scratch,
                                                    out_slab,
                                                )
                                            },
                                        );
                                        if !cached_run.has_fractional_x || base_x_phys >= 0.0 {
                                            Self::emit_cached_glyph_run(
                                                cached_glyphs,
                                                (base_x_phys as i32, base_y_phys as i32),
                                                (active_clip, phys_w, phys_h),
                                                positioned_glyphs,
                                            )
                                        } else {
                                            Self::resolve_single_line_glyphs(
                                                (line_str, line_h),
                                                *rect,
                                                *style,
                                                (active_clip, phys_w, phys_h, scale),
                                                (glyph_atlas, font_provider),
                                                positioned_glyphs,
                                                line_scratch,
                                            )
                                        }
                                    }
                                } else {
                                    let (cached_run, cached_glyphs): (
                                        CachedPositionedGlyphRun,
                                        &[PositionedGlyph],
                                    ) = positioned_glyph_run_cache.insert_with(
                                        (key_hash, width_bits, phys_scale_milli),
                                        text.len(),
                                        |out_slab: &mut Vec<PositionedGlyph>| {
                                            Self::append_wrapped_positioned_glyph_run(
                                                measurer,
                                                (text, wrap_w),
                                                (*rect, *style, scale),
                                                (glyph_atlas, font_provider),
                                                line_scratch,
                                                out_slab,
                                            )
                                        },
                                    );
                                    if !cached_run.has_fractional_x || base_x_phys >= 0.0 {
                                        Self::emit_cached_glyph_run(
                                            cached_glyphs,
                                            (base_x_phys as i32, base_y_phys as i32),
                                            (active_clip, phys_w, phys_h),
                                            positioned_glyphs,
                                        )
                                    } else {
                                        Self::resolve_wrapped_text_run_glyphs(
                                            measurer,
                                            (text, wrap_w),
                                            (*rect, *style),
                                            (active_clip, phys_w, phys_h, scale),
                                            (glyph_atlas, font_provider),
                                            positioned_glyphs,
                                            line_scratch,
                                        )
                                    }
                                }
                            } else {
                                Self::resolve_wrapped_text_run_glyphs(
                                    measurer,
                                    (text, wrap_w),
                                    (*rect, *style),
                                    (active_clip, phys_w, phys_h, scale),
                                    (glyph_atlas, font_provider),
                                    positioned_glyphs,
                                    line_scratch,
                                )
                            }
                        });
                    if glyph_run_len == 0 {
                        continue;
                    }
                    let clip_x0_i: i32 = active_clip.get_x().ceil().max(0.0) as i32;
                    let clip_y0_i: i32 =
                        (active_clip.get_y().ceil().max(0.0) as i32).min(phys_h as i32);
                    let clip_x1_i: i32 =
                        (active_clip.right().floor().max(0.0) as i32).min(phys_w as i32);
                    let clip_y1_i: i32 =
                        (active_clip.bottom().floor().max(0.0) as i32).min(phys_h as i32);
                    let mut min_gx: i32 = i32::MAX;
                    let mut min_gy: i32 = i32::MAX;
                    let mut max_gx: i32 = i32::MIN;
                    let mut max_gy: i32 = i32::MIN;
                    let g_s: usize = glyph_run_start as usize;
                    let g_e: usize = g_s.saturating_add(glyph_run_len as usize);
                    for green_val in positioned_glyphs[g_s..g_e].iter() {
                        let gx0: i32 = green_val.x.max(clip_x0_i);
                        let gx1: i32 = (green_val.x + green_val.width as i32).min(clip_x1_i);
                        let gy0: i32 = green_val.y.max(clip_y0_i);
                        let gy1: i32 = (green_val.y + green_val.height as i32).min(clip_y1_i);
                        if gx0 < gx1 && gy0 < gy1 {
                            min_gx = min_gx.min(gx0);
                            min_gy = min_gy.min(gy0);
                            max_gx = max_gx.max(gx1);
                            max_gy = max_gy.max(gy1);
                        }
                    }
                    let (y0, y1, run_vis): (u32, u32, Rect) = if min_gx < max_gx && min_gy < max_gy
                    {
                        let ty0: u32 = (min_gy.max(0) as u32).min(phys_h);
                        let ty1: u32 = (max_gy.max(0) as u32).min(phys_h);
                        if ty0 >= ty1 {
                            continue;
                        }
                        (
                            ty0,
                            ty1,
                            Rect::new(
                                min_gx as f32,
                                min_gy as f32,
                                (max_gx - min_gx) as f32,
                                (max_gy - min_gy) as f32,
                            ),
                        )
                    } else {
                        (vis_y0, vis_y1, vis)
                    };
                    let (rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                        rounded_clip_stack.as_slice(),
                        rounded_clips,
                        run_vis,
                    );
                    if has_first_cmd {
                        expand_opt_rect(prepped_fg_bounds, run_vis);
                    }
                    has_first_cmd = true;
                    expand_opt_rect(prepped_bounds, run_vis);
                    prepped.push(PreppedCommand {
                        cmd_index,
                        active_clip,
                        y0,
                        y1,
                        opaque_cutout_h: Rect::default(),
                        opaque_cutout_v: Rect::default(),
                        glyph_run_start,
                        glyph_run_len,
                        caret_rect_idx: u32::MAX,
                        rounded_clip_start: rc_start,
                        rounded_clip_len: rc_len,
                        skip_delta: 0,
                    });
                }
                DrawCommand::TextCaret {
                    text_rect,
                    content_rect,
                    text,
                    style,
                    caret_height,
                    color,
                    multiline,
                } => {
                    if color.get_alpha() == 0 {
                        continue;
                    }
                    let phys_content: Rect = Self::scale_rect(*content_rect, scale);
                    let Some(vis) = phys_content.intersect(active_clip) else {
                        continue;
                    };
                    if !Self::rect_intersects_any(vis, damage_rects) {
                        continue;
                    }
                    let vis_y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(phys_h);
                    let vis_y1: u32 = (vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                    if vis_y0 >= vis_y1 {
                        continue;
                    }
                    let (max_w, width_key): (Option<f32>, u32) = if *multiline {
                        let width_val: f32 = text_rect.get_width().max(1.0);
                        (
                            Some(width_val),
                            ((width_val * 10.0).round() as u32).min(u32::MAX - 1),
                        )
                    } else {
                        (None, u32::MAX)
                    };
                    let use_native_metrics: bool = !font_provider.get_deterministic_only();
                    let key_hash: u64 = hash_text_layout_key(text, *style);
                    let caret_rect: Rect =
                        with_native_text_metrics(use_native_metrics, scale, || {
                            let layout_idx: u32 =
                                text_layout_cache.get_or_insert_with(key_hash, width_key, || {
                                    measurer.measure(text, *style, max_w)
                                });
                            Self::resolve_text_caret_rect(
                                text_layout_cache.get(layout_idx),
                                text,
                                (*text_rect, *content_rect),
                                *style,
                                (*caret_height, scale, *multiline),
                                (glyph_atlas, font_provider),
                                line_scratch,
                            )
                        });
                    let Some(caret_vis) = caret_rect.intersect(active_clip) else {
                        continue;
                    };
                    let y0: u32 = (caret_vis.get_y().floor().max(0.0) as u32).min(phys_h);
                    let y1: u32 = (caret_vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                    if y0 >= y1 {
                        continue;
                    }
                    let caret_rect_idx: u32 = caret_rects.len() as u32;
                    caret_rects.push(caret_rect);
                    let (rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                        rounded_clip_stack.as_slice(),
                        rounded_clips,
                        caret_vis,
                    );
                    if has_first_cmd {
                        expand_opt_rect(prepped_fg_bounds, caret_vis);
                    }
                    has_first_cmd = true;
                    expand_opt_rect(prepped_bounds, caret_vis);
                    prepped.push(PreppedCommand {
                        cmd_index,
                        active_clip,
                        y0,
                        y1,
                        opaque_cutout_h: Rect::default(),
                        opaque_cutout_v: Rect::default(),
                        glyph_run_start: 0,
                        glyph_run_len: 0,
                        caret_rect_idx,
                        rounded_clip_start: rc_start,
                        rounded_clip_len: rc_len,
                        skip_delta: 0,
                    });
                }
                DrawCommand::Line {
                    from, to, width, ..
                }
                | DrawCommand::DashedLine {
                    from, to, width, ..
                } => {
                    let half_w: f32 = (width * scale).max(1.0) * 0.5 + 1.0;
                    let min_x: f32 = from.get_x().min(to.get_x()) * scale - half_w;
                    let min_y: f32 = from.get_y().min(to.get_y()) * scale - half_w;
                    let max_x: f32 = from.get_x().max(to.get_x()) * scale + half_w;
                    let max_y: f32 = from.get_y().max(to.get_y()) * scale + half_w;
                    if let Some(vis) =
                        Rect::new(min_x, min_y, max_x - min_x, max_y - min_y).intersect(active_clip)
                        && Self::rect_intersects_any(vis, damage_rects)
                    {
                        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(phys_h);
                        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                        if y0 < y1 {
                            let (rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                                rounded_clip_stack.as_slice(),
                                rounded_clips,
                                vis,
                            );
                            if has_first_cmd {
                                expand_opt_rect(prepped_fg_bounds, vis);
                            }
                            has_first_cmd = true;
                            expand_opt_rect(prepped_bounds, vis);
                            prepped.push(PreppedCommand {
                                cmd_index,
                                active_clip,
                                y0,
                                y1,
                                opaque_cutout_h: Rect::default(),
                                opaque_cutout_v: Rect::default(),
                                glyph_run_start: 0,
                                glyph_run_len: 0,
                                caret_rect_idx: u32::MAX,
                                rounded_clip_start: rc_start,
                                rounded_clip_len: rc_len,
                                skip_delta: 0,
                            });
                        }
                    }
                }
                DrawCommand::Circle { center, radius, .. } => {
                    let red_val: f32 = radius * scale + 1.0;
                    let bounds: Rect = Rect::new(
                        center.get_x() * scale - red_val,
                        center.get_y() * scale - red_val,
                        red_val * 2.0,
                        red_val * 2.0,
                    );
                    if let Some(vis) = bounds.intersect(active_clip)
                        && Self::rect_intersects_any(vis, damage_rects)
                    {
                        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(phys_h);
                        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                        if y0 < y1 {
                            let (rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                                rounded_clip_stack.as_slice(),
                                rounded_clips,
                                vis,
                            );
                            if has_first_cmd {
                                expand_opt_rect(prepped_fg_bounds, vis);
                            }
                            has_first_cmd = true;
                            expand_opt_rect(prepped_bounds, vis);
                            prepped.push(PreppedCommand {
                                cmd_index,
                                active_clip,
                                y0,
                                y1,
                                opaque_cutout_h: Rect::default(),
                                opaque_cutout_v: Rect::default(),
                                glyph_run_start: 0,
                                glyph_run_len: 0,
                                caret_rect_idx: u32::MAX,
                                rounded_clip_start: rc_start,
                                rounded_clip_len: rc_len,
                                skip_delta: 0,
                            });
                        }
                    }
                }
                DrawCommand::Triangle { p0, p1, p2, .. } => {
                    let min_x: f32 = p0.get_x().min(p1.get_x()).min(p2.get_x()) * scale - 1.0;
                    let min_y: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y()) * scale - 1.0;
                    let max_x: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x()) * scale + 1.0;
                    let max_y: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y()) * scale + 1.0;
                    if let Some(vis) =
                        Rect::new(min_x, min_y, max_x - min_x, max_y - min_y).intersect(active_clip)
                        && Self::rect_intersects_any(vis, damage_rects)
                    {
                        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).min(phys_h);
                        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).min(phys_h);
                        if y0 < y1 {
                            let (rc_start, rc_len): (u32, u16) = Self::collect_active_rounded(
                                rounded_clip_stack.as_slice(),
                                rounded_clips,
                                vis,
                            );
                            if has_first_cmd {
                                expand_opt_rect(prepped_fg_bounds, vis);
                            }
                            has_first_cmd = true;
                            expand_opt_rect(prepped_bounds, vis);
                            prepped.push(PreppedCommand {
                                cmd_index,
                                active_clip,
                                y0,
                                y1,
                                opaque_cutout_h: Rect::default(),
                                opaque_cutout_v: Rect::default(),
                                glyph_run_start: 0,
                                glyph_run_len: 0,
                                caret_rect_idx: u32::MAX,
                                rounded_clip_start: rc_start,
                                rounded_clip_len: rc_len,
                                skip_delta: 0,
                            });
                        }
                    }
                }
            }
        }
        while let Some((_, _, opt_slot)) = clip_scopes.pop() {
            if let Some(slot_idx) = opt_slot {
                let span_len: usize = prepped.len().saturating_sub(slot_idx);
                if span_len <= 1 {
                    prepped.truncate(slot_idx);
                } else if span_len == 2 {
                    let only_cmd: PreppedCommand = prepped[slot_idx + 1];
                    prepped[slot_idx] = only_cmd;
                    let _: Option<PreppedCommand> = prepped.pop();
                } else {
                    prepped[slot_idx].skip_delta = span_len as u32;
                }
            }
        }
        let culled_now: usize = Self::cull_occluded_prepped_commands(
            commands,
            prepped,
            (phys_w, phys_h, scale),
            cull_keep_scratch,
            cull_compacted_scratch,
            cull_sentinels_scratch,
        );
        *culled_occluded_commands = culled_occluded_commands.saturating_add(culled_now as u64);
        glyph_atlas.set_slots_pinned(false);
    }

    /// Computes a conservative physical bounding box for `cmd` used solely by order-preserving occlusion culling.
    ///
    /// # Arguments
    ///
    /// - `&DrawCommand` - Draw command to bound.
    /// - `Rect` - Active intersected physical clip rectangle.
    /// - `f32` - Active display scale factor.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Conservative visible physical bounds, or `None` for non-cullable control commands.
    #[must_use]
    fn command_cull_bounds(cmd: &DrawCommand, active_clip: Rect, scale: f32) -> Option<Rect> {
        let raw: Rect = match cmd {
            DrawCommand::Clear(_) => active_clip,
            DrawCommand::FillRoundedRect { rect, .. }
            | DrawCommand::LinearGradientRect { rect, .. }
            | DrawCommand::RadialGradientRect { rect, .. }
            | DrawCommand::ConicGradientRect { rect, .. }
            | DrawCommand::Image { rect, .. }
            | DrawCommand::SharedImage { rect, .. }
            | DrawCommand::SpriteRegion { rect, .. }
            | DrawCommand::ExternalSurface { rect, .. }
            | DrawCommand::BackdropBlur { rect, .. } => snap_physical_rect(*rect, scale),
            DrawCommand::BoxShadow { rect, shadow, .. } => {
                let spread: f32 = shadow.get_spread_radius() * scale;
                let blur: f32 = (shadow.get_blur_radius().max(0.5) * scale).min(96.0);
                let sigma: f32 = (blur * 0.5).max(0.75);
                let pad: f32 = (sigma * 3.0).ceil();
                let base: Rect = snap_physical_rect(*rect, scale);
                Rect::new(
                    base.get_x() + (shadow.get_offset_x() * scale).round() - spread - pad,
                    base.get_y() + (shadow.get_offset_y() * scale).round() - spread - pad,
                    (base.get_width() + spread * 2.0).max(1.0) + pad * 2.0,
                    (base.get_height() + spread * 2.0).max(1.0) + pad * 2.0,
                )
            }
            DrawCommand::TextRun { rect, style, .. } => {
                let phys: Rect = Self::scale_rect(*rect, scale);
                let pad: f32 = style.get_font_size() * scale * 0.5 + 2.0;
                Rect::new(
                    phys.get_x() - pad,
                    phys.get_y() - pad,
                    phys.get_width() + pad * 2.0,
                    phys.get_height() + pad * 2.0,
                )
            }
            DrawCommand::TextCaret { content_rect, .. } => snap_physical_rect(*content_rect, scale),
            DrawCommand::Line {
                from, to, width, ..
            }
            | DrawCommand::DashedLine {
                from, to, width, ..
            } => {
                let pad: f32 = (width * scale).max(1.0) + 2.0;
                let x0: f32 = from.get_x().min(to.get_x()) * scale - pad;
                let y0: f32 = from.get_y().min(to.get_y()) * scale - pad;
                let x1: f32 = from.get_x().max(to.get_x()) * scale + pad;
                let y1: f32 = from.get_y().max(to.get_y()) * scale + pad;
                Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
            }
            DrawCommand::Circle { center, radius, .. } => {
                let red_val: f32 = radius * scale + 2.0;
                Rect::new(
                    center.get_x() * scale - red_val,
                    center.get_y() * scale - red_val,
                    red_val * 2.0,
                    red_val * 2.0,
                )
            }
            DrawCommand::Triangle { p0, p1, p2, .. } => {
                let x0: f32 = p0.get_x().min(p1.get_x()).min(p2.get_x()) * scale - 2.0;
                let y0: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y()) * scale - 2.0;
                let x1: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x()) * scale + 2.0;
                let y1: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y()) * scale + 2.0;
                Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
            }
            DrawCommand::PushClip(_)
            | DrawCommand::PushRoundedClip { .. }
            | DrawCommand::PopClip => {
                return None;
            }
        };
        raw.intersect(active_clip)
    }

    /// Extracts the strictly opaque inner inscribed physical rectangle for sharp or rounded opaque cards and gradients.
    ///
    /// # Arguments
    ///
    /// - `&DrawCommand` - Candidate occluder draw command.
    /// - `PreppedCommand` - Prepared clip metadata for the candidate.
    /// - `f32` - Active display scale factor.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Strictly opaque inscribed physical rectangle (`rect.inset(max_radius)` for rounded cards), or `None`.
    #[must_use]
    fn opaque_inscribed_rect(cmd: &DrawCommand, item: PreppedCommand, scale: f32) -> Option<Rect> {
        if item.get_rounded_clip_len() != 0 {
            return None;
        }
        let (rect, radius): (Rect, CornerRadius) = match cmd {
            DrawCommand::FillRoundedRect {
                rect,
                color,
                radius,
                border,
            } if color.get_alpha() == 255
                && (border.get_width() <= 0.0 || border.get_color().get_alpha() == 255) =>
            {
                (*rect, *radius)
            }
            DrawCommand::LinearGradientRect {
                rect,
                gradient,
                radius,
            } if gradient.get_start_color().get_alpha() == 255
                && gradient.get_end_color().get_alpha() == 255 =>
            {
                (*rect, *radius)
            }
            DrawCommand::RadialGradientRect {
                rect,
                gradient,
                radius,
            } if gradient.get_inner_color().get_alpha() == 255
                && gradient.get_outer_color().get_alpha() == 255 =>
            {
                (*rect, *radius)
            }
            DrawCommand::ConicGradientRect {
                rect,
                gradient,
                radius,
            } if gradient.get_start_color().get_alpha() == 255
                && gradient.get_end_color().get_alpha() == 255 =>
            {
                (*rect, *radius)
            }
            _ => return None,
        };
        let phys: Rect = snap_physical_rect(rect, scale);
        let phys_r: CornerRadius = Self::scale_radius(radius, scale);
        let max_r: f32 = phys_r
            .max_radius()
            .min(phys.get_width() * 0.5)
            .min(phys.get_height() * 0.5);
        let inscribed: Rect = if max_r > 0.0 {
            phys.inset(Edges::all(max_r.ceil()))
        } else {
            phys
        };
        if inscribed.get_width() < 1.0 || inscribed.get_height() < 1.0 {
            return None;
        }
        let occ: Rect = inscribed.intersect(item.get_active_clip())?;
        if occ.get_width() >= 1.0 && occ.get_height() >= 1.0 {
            Some(occ)
        } else {
            None
        }
    }

    /// Performs a zero-allocation backward `occlusion_tile_mask` pre-pass before command setup so fully occluded text, shadow, and rounded-clip commands skip layout and SDF preparation entirely.
    ///
    /// # Arguments
    ///
    /// - `&[DrawCommand]` - Slice of draw commands scheduled for preparation.
    /// - `Rect` - Root physical viewport clip rectangle.
    /// - `(u32, u32, f32)` - Tuple `(phys_w, phys_h, scale)` describing target physical dimensions and DPI scale.
    /// - `&mut Vec<bool>` - Reusable per-command visibility mask populated with `false` for occluded non-control commands.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of occluded commands eliminated prior to preparation.
    fn pre_setup_cull_occluded_commands(
        cmd_slice: &[DrawCommand],
        root_clip: Rect,
        dims: (u32, u32, f32),
        keep: &mut Vec<bool>,
    ) -> usize {
        let len: usize = cmd_slice.len();
        if len < 4 {
            return 0;
        }
        let (phys_w, phys_h, scale): (u32, u32, f32) = dims;
        keep.clear();
        keep.resize(len, true);
        let mut occluders: [Rect; OCCLUSION_MAX_OCCLUDERS] =
            [Rect::default(); OCCLUSION_MAX_OCCLUDERS];
        let mut occluder_count: usize = 0;
        let mut combined_tile_mask: u64 = 0;
        let mut nested_clip_depth: usize = 0;
        let mut culled: usize = 0;
        for idx in (0..len).rev() {
            let cmd: &DrawCommand = &cmd_slice[idx];
            match cmd {
                DrawCommand::PopClip => {
                    nested_clip_depth = nested_clip_depth.saturating_add(1);
                    continue;
                }
                DrawCommand::PushClip(_) | DrawCommand::PushRoundedClip { .. } => {
                    nested_clip_depth = nested_clip_depth.saturating_sub(1);
                    continue;
                }
                DrawCommand::BackdropBlur { .. } => {
                    occluder_count = 0;
                    combined_tile_mask = 0;
                    continue;
                }
                _ => {}
            }
            if (occluder_count > 0 || combined_tile_mask != 0)
                && let Some(vis) = Self::command_cull_bounds(cmd, root_clip, scale)
            {
                let vis_mask: u64 = occlusion_tile_mask_overlapped(vis, phys_w, phys_h);
                let mut covered: bool =
                    vis_mask != 0 && (vis_mask & combined_tile_mask) == vis_mask;
                if !covered {
                    for occ in occluders.iter().take(occluder_count) {
                        if vis.get_x() >= occ.get_x()
                            && vis.get_y() >= occ.get_y()
                            && vis.right() <= occ.right()
                            && vis.bottom() <= occ.bottom()
                        {
                            covered = true;
                            break;
                        }
                    }
                }
                if covered {
                    keep[idx] = false;
                    culled += 1;
                    continue;
                }
            }
            if nested_clip_depth == 0 {
                let occ_opt: Option<Rect> = match cmd {
                    DrawCommand::Clear(clear_c) if clear_c.get_alpha() == 255 => Some(root_clip),
                    DrawCommand::FillRoundedRect {
                        rect,
                        color,
                        radius,
                        border,
                    } if color.get_alpha() == 255
                        && (border.get_width() <= 0.0 || border.get_color().get_alpha() == 255) =>
                    {
                        let phys: Rect = snap_physical_rect(*rect, scale);
                        let phys_r: CornerRadius = Self::scale_radius(*radius, scale);
                        let max_r: f32 = phys_r
                            .max_radius()
                            .min(phys.get_width() * 0.5)
                            .min(phys.get_height() * 0.5);
                        let inscribed: Rect = if max_r > 0.0 {
                            phys.inset(Edges::all(max_r.ceil()))
                        } else {
                            phys
                        };
                        inscribed
                            .intersect(root_clip)
                            .filter(|r: &Rect| r.get_width() >= 1.0 && r.get_height() >= 1.0)
                    }
                    DrawCommand::LinearGradientRect {
                        rect,
                        gradient,
                        radius,
                    } if gradient.get_start_color().get_alpha() == 255
                        && gradient.get_end_color().get_alpha() == 255 =>
                    {
                        let phys: Rect = snap_physical_rect(*rect, scale);
                        let phys_r: CornerRadius = Self::scale_radius(*radius, scale);
                        let max_r: f32 = phys_r
                            .max_radius()
                            .min(phys.get_width() * 0.5)
                            .min(phys.get_height() * 0.5);
                        let inscribed: Rect = if max_r > 0.0 {
                            phys.inset(Edges::all(max_r.ceil()))
                        } else {
                            phys
                        };
                        inscribed
                            .intersect(root_clip)
                            .filter(|r: &Rect| r.get_width() >= 1.0 && r.get_height() >= 1.0)
                    }
                    DrawCommand::RadialGradientRect {
                        rect,
                        gradient,
                        radius,
                    } if gradient.get_inner_color().get_alpha() == 255
                        && gradient.get_outer_color().get_alpha() == 255 =>
                    {
                        let phys: Rect = snap_physical_rect(*rect, scale);
                        let phys_r: CornerRadius = Self::scale_radius(*radius, scale);
                        let max_r: f32 = phys_r
                            .max_radius()
                            .min(phys.get_width() * 0.5)
                            .min(phys.get_height() * 0.5);
                        let inscribed: Rect = if max_r > 0.0 {
                            phys.inset(Edges::all(max_r.ceil()))
                        } else {
                            phys
                        };
                        inscribed
                            .intersect(root_clip)
                            .filter(|r: &Rect| r.get_width() >= 1.0 && r.get_height() >= 1.0)
                    }
                    DrawCommand::ConicGradientRect {
                        rect,
                        gradient,
                        radius,
                    } if gradient.get_start_color().get_alpha() == 255
                        && gradient.get_end_color().get_alpha() == 255 =>
                    {
                        let phys: Rect = snap_physical_rect(*rect, scale);
                        let phys_r: CornerRadius = Self::scale_radius(*radius, scale);
                        let max_r: f32 = phys_r
                            .max_radius()
                            .min(phys.get_width() * 0.5)
                            .min(phys.get_height() * 0.5);
                        let inscribed: Rect = if max_r > 0.0 {
                            phys.inset(Edges::all(max_r.ceil()))
                        } else {
                            phys
                        };
                        inscribed
                            .intersect(root_clip)
                            .filter(|r: &Rect| r.get_width() >= 1.0 && r.get_height() >= 1.0)
                    }
                    _ => None,
                };
                if let Some(occ) = occ_opt {
                    combined_tile_mask |= occlusion_tile_mask_contained(occ, phys_w, phys_h);
                    if occluder_count < OCCLUSION_MAX_OCCLUDERS {
                        occluders[occluder_count] = occ;
                        occluder_count += 1;
                    } else {
                        let occ_area: f32 = occ.get_width() * occ.get_height();
                        let mut min_i: usize = 0;
                        let mut min_area: f32 =
                            occluders[0].get_width() * occluders[0].get_height();
                        for (slot, occ_ref) in occluders
                            .iter()
                            .enumerate()
                            .take(OCCLUSION_MAX_OCCLUDERS)
                            .skip(1)
                        {
                            let area: f32 = occ_ref.get_width() * occ_ref.get_height();
                            if area < min_area {
                                min_area = area;
                                min_i = slot;
                            }
                        }
                        if occ_area > min_area {
                            occluders[min_i] = occ;
                        }
                    }
                }
            }
        }
        culled
    }

    /// Removes strictly opaque-occluded earlier commands (including rounded cards via inner inscribed boxes and a 64-bit coarse tile mask) while preserving exact paint order and backdrop-blur sampling dependencies.
    ///
    /// # Arguments
    ///
    /// - `&[DrawCommand]` - Full display list commands.
    /// - `&mut Vec<PreppedCommand>` - Preprocessed command stream to compact in place.
    /// - `(u32, u32, f32)` - Tuple `(phys_w, phys_h, scale)`.
    /// - `&mut Vec<bool>` - Reusable keep-flag scratch buffer.
    /// - `&mut Vec<PreppedCommand>` - Reusable compacted command scratch buffer.
    /// - `&mut Vec<(usize, usize)>` - Reusable open-sentinel scratch stack.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of fully occluded commands culled.
    fn cull_occluded_prepped_commands(
        commands: &[DrawCommand],
        prepped: &mut Vec<PreppedCommand>,
        dims: (u32, u32, f32),
        keep: &mut Vec<bool>,
        compacted: &mut Vec<PreppedCommand>,
        open_sentinels: &mut Vec<(usize, usize)>,
    ) -> usize {
        let (phys_w, phys_h, scale): (u32, u32, f32) = dims;
        let len: usize = prepped.len();
        if len < 2 {
            return 0;
        }
        keep.clear();
        keep.resize(len, true);
        let mut occluders: [Rect; OCCLUSION_MAX_OCCLUDERS] =
            [Rect::default(); OCCLUSION_MAX_OCCLUDERS];
        let mut occluder_count: usize = 0;
        let mut combined_tile_mask: u64 = 0;
        let mut culled: usize = 0;
        for idx in (0..len).rev() {
            let item: PreppedCommand = prepped[idx];
            if item.get_cmd_index() == usize::MAX {
                continue;
            }
            let cmd: &DrawCommand = &commands[item.get_cmd_index()];
            if matches!(cmd, DrawCommand::BackdropBlur { .. }) {
                occluder_count = 0;
                combined_tile_mask = 0;
                continue;
            }
            if (occluder_count > 0 || combined_tile_mask != 0)
                && let Some(vis) = Self::command_cull_bounds(cmd, item.get_active_clip(), scale)
            {
                let vis_mask: u64 = occlusion_tile_mask_overlapped(vis, phys_w, phys_h);
                let mut covered: bool =
                    vis_mask != 0 && (vis_mask & combined_tile_mask) == vis_mask;
                if !covered {
                    for occ in occluders.iter().take(occluder_count) {
                        if vis.get_x() >= occ.get_x()
                            && vis.get_y() >= occ.get_y()
                            && vis.right() <= occ.right()
                            && vis.bottom() <= occ.bottom()
                        {
                            covered = true;
                            break;
                        }
                    }
                }
                if covered {
                    keep[idx] = false;
                    culled += 1;
                    continue;
                }
            }
            if let Some(occ) = Self::opaque_inscribed_rect(cmd, item, scale) {
                combined_tile_mask |= occlusion_tile_mask_contained(occ, phys_w, phys_h);
                if occluder_count < OCCLUSION_MAX_OCCLUDERS {
                    occluders[occluder_count] = occ;
                    occluder_count += 1;
                } else {
                    let occ_area: f32 = occ.get_width() * occ.get_height();
                    let mut min_i: usize = 0;
                    let mut min_area: f32 = occluders[0].get_width() * occluders[0].get_height();
                    for (slot, occ_ref) in occluders
                        .iter()
                        .enumerate()
                        .take(OCCLUSION_MAX_OCCLUDERS)
                        .skip(1)
                    {
                        let area: f32 = occ_ref.get_width() * occ_ref.get_height();
                        if area < min_area {
                            min_area = area;
                            min_i = slot;
                        }
                    }
                    if occ_area > min_area {
                        occluders[min_i] = occ;
                    }
                }
            }
        }
        if culled == 0 {
            return 0;
        }
        compacted.clear();
        compacted.reserve(len.saturating_sub(culled));
        open_sentinels.clear();
        for (old_idx, &kept) in keep.iter().enumerate() {
            while let Some(&(new_s, old_end)) = open_sentinels.last() {
                if old_end <= old_idx {
                    let _: Option<(usize, usize)> = open_sentinels.pop();
                    let span: u32 = (compacted.len().saturating_sub(new_s)).max(1) as u32;
                    compacted[new_s].set_skip_delta(span);
                } else {
                    break;
                }
            }
            if kept {
                let item: PreppedCommand = prepped[old_idx];
                if item.get_cmd_index() == usize::MAX {
                    let old_end: usize = old_idx.saturating_add(item.get_skip_delta() as usize);
                    open_sentinels.push((compacted.len(), old_end));
                }
                compacted.push(item);
            }
        }
        while let Some((new_s, _)) = open_sentinels.pop() {
            let span: u32 = (compacted.len().saturating_sub(new_s)).max(1) as u32;
            compacted[new_s].set_skip_delta(span);
        }
        swap(prepped, compacted);
        culled
    }

    /// Applies a full-fidelity sliding-window `O(W*H)` separable box-filter backdrop blur over `rect` clipped to `clip` and `radius` using thread-local scratch reuse.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target mutable pixel band containing previously painted backdrop pixels.
    /// - `Rect` - Physical backdrop-blur destination rectangle.
    /// - `CornerRadius` - Physical corner radii clipping the blurred region.
    /// - `f32` - Physical blur radius in pixels.
    /// - `Rect` - Active physical scissor clip rectangle.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of destination pixels updated.
    fn raster_backdrop_blur(
        band: &mut PixelBand<'_>,
        rect: Rect,
        radius: CornerRadius,
        blur_radius: f32,
        clip: Rect,
    ) -> usize {
        if !blur_radius.is_finite() || blur_radius <= 0.0 {
            return 0;
        }
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let border_width: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(border_width);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).clamp(x0, border_width);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let rad: u32 = kawase_matched_box_radius(blur_radius);
        let clip_x0: u32 = (clip.get_x().floor().max(0.0) as u32).min(border_width);
        let clip_x1: u32 = (clip.right().ceil().max(0.0) as u32).clamp(clip_x0, border_width);
        let clip_y0: u32 = (clip.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let clip_y1: u32 = (clip.bottom().ceil().max(0.0) as u32).clamp(clip_y0, band_y1);
        let sx0: u32 = x0.saturating_sub(rad).max(clip_x0);
        let sx1: u32 = x1.saturating_add(rad).min(clip_x1);
        let sy0: u32 = y0.saturating_sub(rad).max(clip_y0);
        let sy1: u32 = y1.saturating_add(rad).min(clip_y1);
        let stroke_width: u32 = sx1.saturating_sub(sx0);
        let sh: u32 = sy1.saturating_sub(sy0);
        let needed: usize = (stroke_width as usize).saturating_mul(sh as usize);
        if needed == 0 {
            return 0;
        }
        let mut horiz: Vec<[u8; 4]> = BAND_BLUR_HORIZ_SCRATCH
            .try_with(|cell: &RefCell<Vec<[u8; 4]>>| {
                cell.try_borrow_mut()
                    .ok()
                    .map(|mut guard: RefMut<'_, Vec<[u8; 4]>>| take(&mut *guard))
            })
            .ok()
            .flatten()
            .unwrap_or_default();
        if horiz.len() < needed {
            horiz.resize(needed, [0, 0, 0, 0]);
        }
        let y0_rel: u32 = y0.saturating_sub(band_y0);
        let y1_rel: u32 = y1.saturating_sub(band_y0);
        let sy0_rel: u32 = sy0.saturating_sub(band_y0);
        let shifted_rect: Rect = Rect::new(
            rect.get_x(),
            rect.get_y() - (band_y0 as f32),
            rect.get_width(),
            rect.get_height(),
        );
        let desc: BlurPassDesc = BlurPassDesc {
            #[cfg(not(target_arch = "wasm32"))]
            fb_ptr: 0,
            #[cfg(not(target_arch = "wasm32"))]
            fb_len: 0,
            fb_w: border_width,
            #[cfg(not(target_arch = "wasm32"))]
            horiz_ptr: 0,
            #[cfg(not(target_arch = "wasm32"))]
            horiz_len: needed,
            sx0,
            sy0: sy0_rel,
            sw: stroke_width,
            sh,
            x0,
            x1,
            y0: y0_rel,
            y1: y1_rel,
            rad,
            inv_win_q24: blur_inv_window_q24(rad),
            has_radius: radius.max_radius() > 0.25,
            rect: shifted_rect,
            radius,
            #[cfg(not(target_arch = "wasm32"))]
            strip_count: 1,
            #[cfg(not(target_arch = "wasm32"))]
            strip_rows: sh.max(1),
        };
        let horiz_slice: &mut [[u8; 4]] = &mut horiz[..needed];
        blur_horiz_strip_slices(band.pixels, horiz_slice, &desc, (0, sh as usize));
        let fb_stride: usize = (border_width as usize) * 4;
        let strip_start: usize = (y0_rel as usize).saturating_mul(fb_stride);
        let strip_end: usize = (y1_rel as usize).saturating_mul(fb_stride);
        let shaded: usize = if let Some(fb_strip) = band.pixels.get_mut(strip_start..strip_end) {
            blur_vert_strip_slices(fb_strip, horiz_slice, &desc, (y0_rel, y1_rel))
        } else {
            0
        };
        let _: bool = BAND_BLUR_HORIZ_SCRATCH
            .try_with(|cell: &RefCell<Vec<[u8; 4]>>| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    *guard = horiz;
                }
            })
            .is_ok();
        shaded
    }

    /// Returns cumulative `TextLayoutCache` telemetry `(hits, misses, evictions, resident_bytes)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Software renderer reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64, u64, usize)` - Tuple `(cache_hits, cache_misses, evictions, resident_bytes)`.
    #[must_use]
    pub fn text_layout_cache_stats(&self) -> (u64, u64, u64, usize) {
        self.get_text_layout_cache().stats()
    }

    /// Appends relative-offset `PositionedGlyph` entries for one line directly into `out_glyphs` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `(&str, f32)` - Tuple `(line_str, line_off_y)` of single line slice and physical vertical offset.
    /// - `(f32, f32, f32, f32, f32, f32)` - Tuple `(line_h_phys, box_w_phys, scale, letter_sp, space_step, tab_step)`.
    /// - `(TextStyle, usize, (u16, bool, FontFamily, bool))` - Tuple `(style, ascii_table_idx, key_meta)`.
    /// - `(&mut GlyphAtlas, &NativeSystemFont)` - Mutable glyph atlas and system font provider.
    /// - `&mut Vec<(u32, f32, i16, u16, u16, u16)>` - Reusable single-line scratch buffer for alignment and bearing offsets.
    /// - `&mut Vec<PositionedGlyph>` - Destination flat glyph slab receiving relative glyphs.
    /// - `(&mut bool, &mut u32)` - Running `(has_fractional_x, max_glyph_slot)` accumulators.
    fn append_relative_line_glyphs(
        line_info: (&str, f32),
        metrics: (f32, f32, f32, f32, f32, f32),
        font_meta: (TextStyle, usize, (u16, bool, FontFamily, bool)),
        atlas_and_font: (&mut GlyphAtlas, &NativeSystemFont),
        line_scratch: &mut Vec<(u32, f32, i16, u16, u16, u16)>,
        out_glyphs: &mut Vec<PositionedGlyph>,
        state: (&mut bool, &mut u32),
    ) {
        let (line_str, line_off_y): (&str, f32) = line_info;
        let (line_h_phys, box_w_phys, scale, letter_sp, space_step, tab_step): (
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = metrics;
        let (style, ascii_table_idx, key_meta): (TextStyle, usize, (u16, bool, FontFamily, bool)) =
            font_meta;
        let align: TextAlign = style.get_align();
        let (glyph_atlas, font_provider): (&mut GlyphAtlas, &NativeSystemFont) = atlas_and_font;
        let (has_fractional_x, max_glyph_slot): (&mut bool, &mut u32) = state;
        line_scratch.clear();
        let mut line_w_phys: f32 = 0.0;
        if line_str.is_ascii() {
            for &byte in line_str.as_bytes() {
                if byte == b' ' {
                    line_w_phys += space_step;
                    line_scratch.push((u32::MAX, space_step, 0, 0, 0, 0));
                } else if byte == b'\t' {
                    line_w_phys += tab_step;
                    line_scratch.push((u32::MAX, tab_step, 0, 0, 0, 0));
                } else {
                    let slot: u32 = glyph_atlas.get_or_rasterize_ascii_slot_with(
                        ascii_table_idx,
                        byte,
                        key_meta,
                        font_provider,
                    );
                    *max_glyph_slot = (*max_glyph_slot).max(slot);
                    let glyph: &RasterizedGlyph = glyph_atlas.glyph_by_slot(slot);
                    let adv_phys: f32 = glyph.advance_px().max(1.0) + letter_sp;
                    line_w_phys += adv_phys;
                    line_scratch.push((
                        slot,
                        adv_phys,
                        glyph.get_bearing_x(),
                        glyph.get_width().min(u16::MAX as u32) as u16,
                        glyph.get_height().min(u16::MAX as u32) as u16,
                        glyph.get_baseline_y(),
                    ));
                }
            }
        } else {
            let phys_font_size: f32 = style.get_font_size() * scale;
            line_w_phys = Self::collect_non_ascii_line_clusters(
                line_str,
                (phys_font_size, scale, letter_sp, space_step, tab_step),
                (ascii_table_idx, key_meta, style),
                (glyph_atlas, font_provider),
                line_scratch,
                Some(max_glyph_slot),
            );
        }
        let align_x: f32 = match align {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((box_w_phys - line_w_phys) * 0.5).max(0.0),
            TextAlign::Right => (box_w_phys - line_w_phys).max(0.0),
        };
        let mut pen_x: f32 = align_x.round();
        for &(slot, adv_phys, bearing_x, gw_u16, gh_u16, baseline_y) in line_scratch.iter() {
            if slot == u32::MAX {
                pen_x += adv_phys;
                continue;
            }
            let draw_x: f32 = pen_x + (bearing_x as f32);
            let draw_x_round: f32 = draw_x.round();
            if (draw_x - draw_x_round).abs() > 1e-4 {
                *has_fractional_x = true;
            }
            let glyph_v_off: f32 = glyph_baseline_v_offset(
                line_h_phys,
                style.get_font_size() * scale,
                gh_u16 as f32,
                baseline_y,
            );
            out_glyphs.push(PositionedGlyph::new(
                slot,
                draw_x_round as i32,
                (line_off_y + glyph_v_off) as i32,
                gw_u16,
                gh_u16,
            ));
            pen_x += adv_phys;
        }
    }

    /// Appends origin-relative glyphs for a single-line unwrapped run straight into `out_glyphs` without allocating a `TextLayoutResult`.
    ///
    /// # Arguments
    ///
    /// - `(&str, f32)` - Tuple `(line_str, line_height_px)` of single-line text slice and logical line height.
    /// - `Rect` - Logical text bounding box.
    /// - `TextStyle` - Typography style.
    /// - `f32` - Active DPI scale factor.
    /// - `(&mut GlyphAtlas, &NativeSystemFont)` - Mutable glyph atlas and system font provider.
    /// - `&mut Vec<(u32, f32, i16, u16, u16, u16)>` - Reusable single-line scratch buffer.
    /// - `&mut Vec<PositionedGlyph>` - Destination flat glyph slab.
    ///
    /// # Returns
    ///
    /// - `(bool, u32)` - Tuple `(has_fractional_x, max_glyph_slot)`.
    fn append_single_line_positioned_glyph_run(
        line_info: (&str, f32),
        rect: Rect,
        style: TextStyle,
        scale: f32,
        atlas_and_font: (&mut GlyphAtlas, &NativeSystemFont),
        line_scratch: &mut Vec<(u32, f32, i16, u16, u16, u16)>,
        out_glyphs: &mut Vec<PositionedGlyph>,
    ) -> (bool, u32) {
        let (line_str, line_height_px): (&str, f32) = line_info;
        let (glyph_atlas, font_provider): (&mut GlyphAtlas, &NativeSystemFont) = atlas_and_font;
        let phys_font_size: f32 = style.get_font_size() * scale;
        let size_tenths: u16 = (phys_font_size.clamp(6.0, 256.0) * 10.0 + 0.5) as u16;
        let bold: bool = style.get_weight().is_bold();
        let family: FontFamily = style.get_family();
        let italic: bool = style.get_italic();
        let key_meta: (u16, bool, FontFamily, bool) = (size_tenths, bold, family, italic);
        let ascii_table_idx: usize =
            glyph_atlas.ascii_table_index(size_tenths, bold, family, italic);
        let line_h_phys: f32 = line_height_px * scale;
        let box_w_phys: f32 = rect.get_width() * scale;
        let letter_sp: f32 = style.get_letter_spacing() * scale;
        let space_step: f32 = measure_effective_glyph_advance_phys(' ', style, scale);
        let tab_step: f32 = measure_effective_glyph_advance_phys('\t', style, scale);
        let mut has_fractional_x: bool = false;
        let mut max_glyph_slot: u32 = 0;
        Self::append_relative_line_glyphs(
            (line_str, 0.0),
            (
                line_h_phys,
                box_w_phys,
                scale,
                letter_sp,
                space_step,
                tab_step,
            ),
            (style, ascii_table_idx, key_meta),
            (glyph_atlas, font_provider),
            line_scratch,
            out_glyphs,
            (&mut has_fractional_x, &mut max_glyph_slot),
        );
        (has_fractional_x, max_glyph_slot)
    }

    /// Appends origin-relative glyphs for a multi-line `TextLayoutResult` directly into `out_glyphs` with zero intermediate `Vec` allocations.
    ///
    /// # Arguments
    ///
    /// - `&DeterministicTextMeasurer` - Deterministic line-wrapping text measurer.
    /// - `(&str, Option<f32>)` - Tuple `(text, wrap_w)` of text slice and optional wrap width.
    /// - `(Rect, TextStyle, f32)` - Tuple `(rect, style, scale)` of logical box, typography style, and DPI scale.
    /// - `(&mut GlyphAtlas, &NativeSystemFont)` - Mutable glyph atlas and system font provider.
    /// - `&mut Vec<(u32, f32, i16, u16, u16, u16)>` - Reusable single-line scratch buffer.
    /// - `&mut Vec<PositionedGlyph>` - Destination flat glyph slab.
    ///
    /// # Returns
    ///
    /// - `(bool, u32)` - Tuple `(has_fractional_x, max_glyph_slot)`.
    fn append_wrapped_positioned_glyph_run(
        measurer: &DeterministicTextMeasurer,
        text_and_wrap: (&str, Option<f32>),
        layout_spec: (Rect, TextStyle, f32),
        atlas_and_font: (&mut GlyphAtlas, &NativeSystemFont),
        line_scratch: &mut Vec<(u32, f32, i16, u16, u16, u16)>,
        out_glyphs: &mut Vec<PositionedGlyph>,
    ) -> (bool, u32) {
        let (text, wrap_w): (&str, Option<f32>) = text_and_wrap;
        let (rect, style, scale): (Rect, TextStyle, f32) = layout_spec;
        let (glyph_atlas, font_provider): (&mut GlyphAtlas, &NativeSystemFont) = atlas_and_font;
        let phys_font_size: f32 = style.get_font_size() * scale;
        let size_tenths: u16 = (phys_font_size.clamp(6.0, 256.0) * 10.0 + 0.5) as u16;
        let bold: bool = style.get_weight().is_bold();
        let family: FontFamily = style.get_family();
        let italic: bool = style.get_italic();
        let key_meta: (u16, bool, FontFamily, bool) = (size_tenths, bold, family, italic);
        let ascii_table_idx: usize =
            glyph_atlas.ascii_table_index(size_tenths, bold, family, italic);
        let line_h_phys: f32 = (style.get_font_size() * style.get_line_height()).max(1.0) * scale;
        let box_w_phys: f32 = rect.get_width() * scale;
        let letter_sp: f32 = style.get_letter_spacing() * scale;
        let space_step: f32 = measure_effective_glyph_advance_phys(' ', style, scale);
        let tab_step: f32 = measure_effective_glyph_advance_phys('\t', style, scale);
        let mut has_fractional_x: bool = false;
        let mut max_glyph_slot: u32 = 0;
        let mut line_idx: usize = 0;
        let _: f32 = measurer.for_each_wrapped_line(text, style, wrap_w, |line_str: &str| {
            let line_off_y: f32 = ((line_idx as f32) * line_h_phys).round();
            Self::append_relative_line_glyphs(
                (line_str, line_off_y),
                (
                    line_h_phys,
                    box_w_phys,
                    scale,
                    letter_sp,
                    space_step,
                    tab_step,
                ),
                (style, ascii_table_idx, key_meta),
                (glyph_atlas, font_provider),
                line_scratch,
                out_glyphs,
                (&mut has_fractional_x, &mut max_glyph_slot),
            );
            line_idx += 1;
        });
        (has_fractional_x, max_glyph_slot)
    }

    /// Emits clipped translated `PositionedGlyph` entries from a cached flat-slab slice without touching `GlyphAtlas` or `TextLayoutCache`.
    ///
    /// # Arguments
    ///
    /// - `&[PositionedGlyph]` - Cached origin-relative glyph slice.
    /// - `(i32, i32)` - Snapped physical origin `(base_x_phys, base_y_phys)`.
    /// - `(Rect, u32, u32)` - Tuple `(active_clip, phys_w, phys_h)`.
    /// - `&mut Vec<PositionedGlyph>` - Frame-wide flat output buffer for pre-positioned glyphs.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - `(start_index, count)` range inside `out_glyphs`.
    fn emit_cached_glyph_run(
        cached_glyphs: &[PositionedGlyph],
        origin: (i32, i32),
        clip_dims: (Rect, u32, u32),
        out_glyphs: &mut Vec<PositionedGlyph>,
    ) -> (u32, u32) {
        let (base_x, base_y): (i32, i32) = origin;
        let (clip, phys_w, phys_h): (Rect, u32, u32) = clip_dims;
        let clip_x0: i32 = clip.get_x().ceil().max(0.0) as i32;
        let clip_y0: i32 = (clip.get_y().ceil().max(0.0) as i32).min(phys_h as i32);
        let clip_x1: i32 = (clip.right().floor().max(0.0) as i32).min(phys_w as i32);
        let clip_y1: i32 = (clip.bottom().floor().max(0.0) as i32).min(phys_h as i32);
        if clip_x0 >= clip_x1 || clip_y0 >= clip_y1 {
            return (0, 0);
        }
        let run_start: u32 = out_glyphs.len() as u32;
        for green_val in cached_glyphs.iter() {
            let gx0: i32 = base_x + green_val.get_x();
            let gw: i32 = green_val.get_width() as i32;
            if gx0 + gw > clip_x0 && gx0 < clip_x1 {
                let gy0: i32 = base_y + green_val.get_y();
                let gh: i32 = green_val.get_height() as i32;
                if gy0 < clip_y1 && gy0 + gh > clip_y0 {
                    out_glyphs.push(PositionedGlyph::new(
                        green_val.get_glyph_idx(),
                        gx0,
                        gy0,
                        green_val.get_width(),
                        green_val.get_height(),
                    ));
                }
            }
        }
        let run_len: u32 = (out_glyphs.len() as u32).saturating_sub(run_start);
        (run_start, run_len)
    }

    /// Resolves and positions one unwrapped single-line text run directly into `out_glyphs` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `(&str, f32)` - Tuple `(line_str, line_height_px)` of single-line text slice and logical line height.
    /// - `Rect` - Logical text bounding box.
    /// - `TextStyle` - Typography style.
    /// - `(Rect, u32, u32, f32)` - Tuple `(active_clip, phys_w, phys_h, scale)`.
    /// - `(&mut GlyphAtlas, &NativeSystemFont)` - Mutable glyph atlas and system font provider.
    /// - `&mut Vec<PositionedGlyph>` - Frame-wide flat output buffer.
    /// - `&mut Vec<(u32, f32, i16, u16, u16, u16)>` - Reusable single-line scratch buffer.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - `(start_index, count)` range inside `out_glyphs`.
    fn resolve_single_line_glyphs(
        line_info: (&str, f32),
        rect: Rect,
        style: TextStyle,
        clip_dims: (Rect, u32, u32, f32),
        atlas_and_font: (&mut GlyphAtlas, &NativeSystemFont),
        out_glyphs: &mut Vec<PositionedGlyph>,
        line_scratch: &mut Vec<(u32, f32, i16, u16, u16, u16)>,
    ) -> (u32, u32) {
        let (line_str, line_height_px): (&str, f32) = line_info;
        let (clip, phys_w, phys_h, scale): (Rect, u32, u32, f32) = clip_dims;
        let (glyph_atlas, font_provider): (&mut GlyphAtlas, &NativeSystemFont) = atlas_and_font;
        let clip_x0: i32 = clip.get_x().ceil().max(0.0) as i32;
        let clip_y0: i32 = (clip.get_y().ceil().max(0.0) as i32).min(phys_h as i32);
        let clip_x1: i32 = (clip.right().floor().max(0.0) as i32).min(phys_w as i32);
        let clip_y1: i32 = (clip.bottom().floor().max(0.0) as i32).min(phys_h as i32);
        if clip_x0 >= clip_x1 || clip_y0 >= clip_y1 {
            return (0, 0);
        }
        let line_h_phys: f32 = line_height_px * scale;
        let base_x_phys: f32 = (rect.get_x() * scale).round();
        let base_y_phys: f32 = (rect.get_y() * scale).round();
        if (base_y_phys + line_h_phys) < (clip_y0 as f32) || base_y_phys > (clip_y1 as f32) {
            return (0, 0);
        }
        let phys_font_size: f32 = style.get_font_size() * scale;
        let size_tenths: u16 = (phys_font_size.clamp(6.0, 256.0) * 10.0 + 0.5) as u16;
        let bold: bool = style.get_weight().is_bold();
        let family: FontFamily = style.get_family();
        let italic: bool = style.get_italic();
        let key_meta: (u16, bool, FontFamily, bool) = (size_tenths, bold, family, italic);
        let ascii_table_idx: usize =
            glyph_atlas.ascii_table_index(size_tenths, bold, family, italic);
        let box_w_phys: f32 = rect.get_width() * scale;
        let letter_sp: f32 = style.get_letter_spacing() * scale;
        let space_step: f32 = measure_effective_glyph_advance_phys(' ', style, scale);
        let tab_step: f32 = measure_effective_glyph_advance_phys('\t', style, scale);
        let align: TextAlign = style.get_align();
        let run_start: u32 = out_glyphs.len() as u32;
        let clip_x1_f: f32 = clip_x1 as f32;
        line_scratch.clear();
        let line_w_phys: f32 = if line_str.is_ascii() {
            let mut acc_w: f32 = 0.0;
            for &byte in line_str.as_bytes() {
                if byte == b' ' {
                    acc_w += space_step;
                    line_scratch.push((u32::MAX, space_step, 0, 0, 0, 0));
                } else if byte == b'\t' {
                    acc_w += tab_step;
                    line_scratch.push((u32::MAX, tab_step, 0, 0, 0, 0));
                } else {
                    let slot: u32 = glyph_atlas.get_or_rasterize_ascii_slot_with(
                        ascii_table_idx,
                        byte,
                        key_meta,
                        font_provider,
                    );
                    let glyph: &RasterizedGlyph = glyph_atlas.glyph_by_slot(slot);
                    let adv_phys: f32 = glyph.advance_px().max(1.0) + letter_sp;
                    acc_w += adv_phys;
                    line_scratch.push((
                        slot,
                        adv_phys,
                        glyph.get_bearing_x(),
                        glyph.get_width().min(u16::MAX as u32) as u16,
                        glyph.get_height().min(u16::MAX as u32) as u16,
                        glyph.get_baseline_y(),
                    ));
                }
            }
            acc_w
        } else {
            Self::collect_non_ascii_line_clusters(
                line_str,
                (phys_font_size, scale, letter_sp, space_step, tab_step),
                (ascii_table_idx, key_meta, style),
                (glyph_atlas, font_provider),
                line_scratch,
                None,
            )
        };
        let align_x: f32 = match align {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((box_w_phys - line_w_phys) * 0.5).max(0.0),
            TextAlign::Right => (box_w_phys - line_w_phys).max(0.0),
        };
        let mut pen_x: f32 = base_x_phys + align_x.round();
        for &(slot, adv_phys, bearing_x, gw_u16, gh_u16, baseline_y) in line_scratch.iter() {
            if pen_x > clip_x1_f + 16.0 {
                break;
            }
            if slot == u32::MAX {
                pen_x += adv_phys;
                continue;
            }
            let gx0: i32 = (pen_x + (bearing_x as f32)).round() as i32;
            let gw: i32 = gw_u16 as i32;
            if gx0 + gw > clip_x0 && gx0 < clip_x1 {
                let gy0: i32 = (base_y_phys
                    + glyph_baseline_v_offset(
                        line_h_phys,
                        style.get_font_size() * scale,
                        gh_u16 as f32,
                        baseline_y,
                    )) as i32;
                if gy0 < clip_y1 && gy0 + (gh_u16 as i32) > clip_y0 {
                    out_glyphs.push(PositionedGlyph::new(slot, gx0, gy0, gw_u16, gh_u16));
                }
            }
            pen_x += adv_phys;
        }
        let run_len: u32 = (out_glyphs.len() as u32).saturating_sub(run_start);
        (run_start, run_len)
    }

    /// Resolves and positions every visible glyph of a `TextRun` once on the main thread using direct ASCII slot tables.
    ///
    /// # Arguments
    ///
    /// - `&DeterministicTextMeasurer` - Deterministic line-wrapping text measurer.
    /// - `(&str, Option<f32>)` - Tuple `(text, wrap_w)` of text slice and optional wrap width.
    /// - `(Rect, TextStyle)` - Tuple `(rect, style)` of logical bounding box and typography style.
    /// - `(Rect, u32, u32, f32)` - Tuple `(active_clip, phys_w, phys_h, scale)`.
    /// - `(&mut GlyphAtlas, &NativeSystemFont)` - Mutable glyph atlas and system font provider.
    /// - `&mut Vec<PositionedGlyph>` - Frame-wide flat output buffer for pre-positioned glyphs.
    /// - `&mut Vec<(u32, f32, i16, u16, u16, u16)>` - Reusable single-line scratch buffer for alignment and bearing offsets.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - `(start_index, count)` range inside `out_glyphs`.
    fn resolve_wrapped_text_run_glyphs(
        measurer: &DeterministicTextMeasurer,
        text_and_wrap: (&str, Option<f32>),
        text_spec: (Rect, TextStyle),
        clip_dims: (Rect, u32, u32, f32),
        atlas_and_font: (&mut GlyphAtlas, &NativeSystemFont),
        out_glyphs: &mut Vec<PositionedGlyph>,
        line_scratch: &mut Vec<(u32, f32, i16, u16, u16, u16)>,
    ) -> (u32, u32) {
        let (text, wrap_w): (&str, Option<f32>) = text_and_wrap;
        let (rect, style): (Rect, TextStyle) = text_spec;
        let (clip, phys_w, phys_h, scale): (Rect, u32, u32, f32) = clip_dims;
        let (glyph_atlas, font_provider): (&mut GlyphAtlas, &NativeSystemFont) = atlas_and_font;
        let clip_x0: i32 = clip.get_x().ceil().max(0.0) as i32;
        let clip_y0: i32 = (clip.get_y().ceil().max(0.0) as i32).min(phys_h as i32);
        let clip_x1: i32 = (clip.right().floor().max(0.0) as i32).min(phys_w as i32);
        let clip_y1: i32 = (clip.bottom().floor().max(0.0) as i32).min(phys_h as i32);
        if clip_x0 >= clip_x1 || clip_y0 >= clip_y1 {
            return (0, 0);
        }
        let phys_font_size: f32 = style.get_font_size() * scale;
        let size_tenths: u16 = (phys_font_size.clamp(6.0, 256.0) * 10.0 + 0.5) as u16;
        let bold: bool = style.get_weight().is_bold();
        let family: FontFamily = style.get_family();
        let italic: bool = style.get_italic();
        let key_meta: (u16, bool, FontFamily, bool) = (size_tenths, bold, family, italic);
        let ascii_table_idx: usize =
            glyph_atlas.ascii_table_index(size_tenths, bold, family, italic);
        let line_h_phys: f32 = (style.get_font_size() * style.get_line_height()).max(1.0) * scale;
        let box_w_phys: f32 = rect.get_width() * scale;
        let letter_sp: f32 = style.get_letter_spacing() * scale;
        let space_step: f32 = measure_effective_glyph_advance_phys(' ', style, scale);
        let tab_step: f32 = measure_effective_glyph_advance_phys('\t', style, scale);
        let base_x_phys: f32 = (rect.get_x() * scale).round();
        let base_y_phys: f32 = (rect.get_y() * scale).round();
        let clip_x1_f: f32 = clip_x1 as f32;
        let clip_y0_f: f32 = clip_y0 as f32;
        let clip_y1_f: f32 = clip_y1 as f32;
        let align: TextAlign = style.get_align();
        let run_start: u32 = out_glyphs.len() as u32;
        let mut line_idx: usize = 0;
        let _: f32 = measurer.for_each_wrapped_line(text, style, wrap_w, |line_str: &str| {
            let line_off_y: f32 = ((line_idx as f32) * line_h_phys).round();
            line_idx += 1;
            let pen_y: f32 = base_y_phys + line_off_y;
            if (pen_y + line_h_phys) < clip_y0_f || pen_y > clip_y1_f {
                return;
            }
            line_scratch.clear();
            let mut line_w_phys: f32 = 0.0;
            if line_str.is_ascii() {
                for &byte in line_str.as_bytes() {
                    if byte == b' ' {
                        line_w_phys += space_step;
                        line_scratch.push((u32::MAX, space_step, 0, 0, 0, 0));
                    } else if byte == b'\t' {
                        line_w_phys += tab_step;
                        line_scratch.push((u32::MAX, tab_step, 0, 0, 0, 0));
                    } else {
                        let slot: u32 = glyph_atlas.get_or_rasterize_ascii_slot_with(
                            ascii_table_idx,
                            byte,
                            key_meta,
                            font_provider,
                        );
                        let glyph: &RasterizedGlyph = glyph_atlas.glyph_by_slot(slot);
                        let adv_phys: f32 = glyph.advance_px().max(1.0) + letter_sp;
                        line_w_phys += adv_phys;
                        line_scratch.push((
                            slot,
                            adv_phys,
                            glyph.get_bearing_x(),
                            glyph.get_width().min(u16::MAX as u32) as u16,
                            glyph.get_height().min(u16::MAX as u32) as u16,
                            glyph.get_baseline_y(),
                        ));
                    }
                }
            } else {
                line_w_phys = Self::collect_non_ascii_line_clusters(
                    line_str,
                    (phys_font_size, scale, letter_sp, space_step, tab_step),
                    (ascii_table_idx, key_meta, style),
                    (glyph_atlas, font_provider),
                    line_scratch,
                    None,
                );
            }
            let align_x: f32 = match align {
                TextAlign::Left => 0.0,
                TextAlign::Center => ((box_w_phys - line_w_phys) * 0.5).max(0.0),
                TextAlign::Right => (box_w_phys - line_w_phys).max(0.0),
            };
            let mut pen_x: f32 = base_x_phys + align_x.round();
            for &(slot, adv_phys, bearing_x, gw_u16, gh_u16, baseline_y) in line_scratch.iter() {
                if slot == u32::MAX {
                    pen_x += adv_phys;
                    continue;
                }
                if pen_x > clip_x1_f + 16.0 {
                    break;
                }
                let gx0: i32 = (pen_x + (bearing_x as f32)).round() as i32;
                let gw: i32 = gw_u16 as i32;
                let gh: i32 = gh_u16 as i32;
                if gx0 + gw > clip_x0 && gx0 < clip_x1 {
                    let glyph_v_off: f32 = glyph_baseline_v_offset(
                        line_h_phys,
                        style.get_font_size() * scale,
                        gh as f32,
                        baseline_y,
                    );
                    let gy0: i32 = (pen_y + glyph_v_off) as i32;
                    if gy0 < clip_y1 && gy0 + gh > clip_y0 {
                        out_glyphs.push(PositionedGlyph::new(slot, gx0, gy0, gw_u16, gh_u16));
                    }
                }
                pen_x += adv_phys;
            }
        });
        let run_len: u32 = (out_glyphs.len() as u32).saturating_sub(run_start);
        (run_start, run_len)
    }

    /// Returns `true` when `ch` is an invisible Unicode BiDi formatting or isolate control character.
    ///
    /// # Arguments
    ///
    /// - `char` - Candidate Unicode scalar value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for Arabic/LTR/RTL marks, embeddings, overrides, and isolates.
    #[must_use]
    fn is_bidi_format_control(ch: char) -> bool {
        let cp: u32 = ch as u32;
        let is_mark: bool = cp == 0x061C || (0x200E..=0x200F).contains(&cp);
        let is_ctrl: bool = (0x202A..=0x202E).contains(&cp) || (0x2066..=0x2069).contains(&cp);
        is_mark || is_ctrl
    }

    /// Rasterizes one extended grapheme cluster (with optional BiDi L4 mirroring and shaped physical advance) into `line_scratch`.
    ///
    /// # Arguments
    ///
    /// - `(&str, Option<f32>, bool)` - Tuple `(cluster, shaped_adv_phys, is_rtl)`.
    /// - `(f32, f32, f32, f32)` - Tuple `(phys_font_size, letter_sp, space_step, tab_step)`.
    /// - `(usize, (u16, bool, FontFamily, bool), TextStyle)` - Tuple `(ascii_table_idx, key_meta, style)`.
    /// - `(&mut GlyphAtlas, &NativeSystemFont)` - Mutable glyph atlas and system font provider.
    /// - `&mut Vec<(u32, f32, i16, u16, u16, u16)>` - Destination per-line scratch buffer.
    /// - `Option<&mut u32>` - Optional running maximum non-cluster glyph slot tracker.
    ///
    /// # Returns
    ///
    /// - `f32` - Physical advance width contributed by this cluster.
    fn push_non_ascii_cluster(
        cluster_info: (&str, Option<f32>, bool),
        metrics: (f32, f32, f32, f32),
        style_meta: (usize, (u16, bool, FontFamily, bool), TextStyle),
        atlas_and_font: (&mut GlyphAtlas, &NativeSystemFont),
        line_scratch: &mut Vec<(u32, f32, i16, u16, u16, u16)>,
        max_glyph_slot: Option<&mut u32>,
    ) -> f32 {
        let (cluster, shaped_adv_phys, is_rtl): (&str, Option<f32>, bool) = cluster_info;
        let (phys_font_size, letter_sp, space_step, tab_step): (f32, f32, f32, f32) = metrics;
        let (ascii_table_idx, key_meta, style): (usize, (u16, bool, FontFamily, bool), TextStyle) =
            style_meta;
        let (size_tenths, bold, family, italic): (u16, bool, FontFamily, bool) = key_meta;
        let (glyph_atlas, font_provider): (&mut GlyphAtlas, &NativeSystemFont) = atlas_and_font;
        if cluster == " " {
            let adv: f32 = shaped_adv_phys.unwrap_or(space_step).max(1.0);
            line_scratch.push((u32::MAX, adv, 0, 0, 0, 0));
            return adv;
        }
        if cluster == "\t" {
            let adv: f32 = shaped_adv_phys.unwrap_or(tab_step).max(1.0);
            line_scratch.push((u32::MAX, adv, 0, 0, 0, 0));
            return adv;
        }
        let Some(first_ch) = cluster.chars().next() else {
            return 0.0;
        };
        let is_single_scalar: bool = cluster.len() == first_ch.len_utf8();
        if is_single_scalar
            && (is_zero_width_or_combining(first_ch) || Self::is_bidi_format_control(first_ch))
        {
            return 0.0;
        }
        let render_ch: char = if is_single_scalar && is_rtl {
            bidi_mirror_char(first_ch)
        } else {
            first_ch
        };
        let slot: u32 = if is_single_scalar && render_ch.is_ascii() {
            let ascii_slot: u32 = glyph_atlas.get_or_rasterize_ascii_slot_with(
                ascii_table_idx,
                render_ch as u8,
                key_meta,
                font_provider,
            );
            if let Some(max_slot_ref) = max_glyph_slot {
                *max_slot_ref = (*max_slot_ref).max(ascii_slot);
            }
            ascii_slot
        } else if is_single_scalar {
            let key: GlyphKey = GlyphKey {
                codepoint: render_ch,
                size_tenths,
                bold,
                family,
                italic,
            };
            let scalar_slot: u32 = glyph_atlas.get_or_rasterize_slot_with(key, font_provider);
            if let Some(max_slot_ref) = max_glyph_slot {
                *max_slot_ref = (*max_slot_ref).max(scalar_slot);
            }
            scalar_slot
        } else {
            glyph_atlas.get_or_rasterize_cluster_slot_with(
                cluster,
                phys_font_size,
                style,
                font_provider,
            )
        };
        let glyph: &RasterizedGlyph = glyph_atlas.glyph_by_slot(slot);
        if glyph.advance_px() <= 0.0 && glyph.get_width() == 0 {
            return 0.0;
        }
        let adv_phys: f32 = match shaped_adv_phys {
            Some(shaped) => shaped.max(1.0),
            None => glyph.advance_px().max(1.0) + letter_sp,
        };
        line_scratch.push((
            slot,
            adv_phys,
            glyph.get_bearing_x(),
            glyph.get_width().min(u16::MAX as u32) as u16,
            glyph.get_height().min(u16::MAX as u32) as u16,
            glyph.get_baseline_y(),
        ));
        adv_phys
    }

    /// Resolves every extended grapheme cluster on a non-ASCII line into `line_scratch` (applying UAX #9 L2 visual ordering, L4 mirroring, and shaped advances when BiDi/complex) and returns total physical advance width.
    ///
    /// # Arguments
    ///
    /// - `&str` - Non-ASCII line text slice.
    /// - `(f32, f32, f32, f32, f32)` - Tuple `(phys_font_size, scale, letter_sp, space_step, tab_step)`.
    /// - `(usize, (u16, bool, FontFamily, bool), TextStyle)` - Tuple `(ascii_table_idx, key_meta, style)`.
    /// - `(&mut GlyphAtlas, &NativeSystemFont)` - Mutable glyph atlas and system font provider.
    /// - `&mut Vec<(u32, f32, i16, u16, u16, u16)>` - Destination per-line scratch buffer.
    /// - `Option<&mut u32>` - Optional running maximum non-cluster glyph slot tracker.
    ///
    /// # Returns
    ///
    /// - `f32` - Total horizontal physical pixel advance width of `line_str`.
    fn collect_non_ascii_line_clusters(
        line_str: &str,
        metrics: (f32, f32, f32, f32, f32),
        style_meta: (usize, (u16, bool, FontFamily, bool), TextStyle),
        atlas_and_font: (&mut GlyphAtlas, &NativeSystemFont),
        line_scratch: &mut Vec<(u32, f32, i16, u16, u16, u16)>,
        mut max_glyph_slot: Option<&mut u32>,
    ) -> f32 {
        let (phys_font_size, scale, letter_sp, space_step, tab_step): (f32, f32, f32, f32, f32) =
            metrics;
        let cluster_metrics: (f32, f32, f32, f32) =
            (phys_font_size, letter_sp, space_step, tab_step);
        let (_, _, style): (usize, (u16, bool, FontFamily, bool), TextStyle) = style_meta;
        let (glyph_atlas, font_provider): (&mut GlyphAtlas, &NativeSystemFont) = atlas_and_font;
        if !text_has_bidi_or_complex(line_str) {
            let mut line_w_phys: f32 = 0.0;
            let mut byte_idx: usize = 0;
            let total_len: usize = line_str.len();
            while byte_idx < total_len {
                let next_idx: usize = next_grapheme_boundary(line_str, byte_idx);
                let cluster: &str = &line_str[byte_idx..next_idx];
                byte_idx = next_idx;
                line_w_phys += Self::push_non_ascii_cluster(
                    (cluster, None, false),
                    cluster_metrics,
                    style_meta,
                    (glyph_atlas, font_provider),
                    line_scratch,
                    max_glyph_slot.as_deref_mut(),
                );
            }
            return line_w_phys;
        }
        let (_, _, visual_runs): (bool, Vec<u8>, Vec<BidiVisualRun>) =
            compute_bidi_levels(line_str, None);
        let mut line_w_phys: f32 = 0.0;
        let mut rtl_stack: [(usize, usize); 64] = [(0, 0); 64];
        let mut rtl_overflow: Vec<(usize, usize)> = Vec::new();
        for run in visual_runs.iter() {
            let run_str: &str = &line_str[run.get_byte_start()..run.get_byte_end()];
            let is_rtl: bool = run.get_is_rtl();
            line_w_phys +=
                with_shaped_native_line(run_str, style, is_rtl, |shaped: &ShapedGlyphRun| {
                    let shaped_advs: &[f32] = shaped.get_cluster_advances().as_slice();
                    let mut run_w_phys: f32 = 0.0;
                    if is_rtl {
                        let mut stack_len: usize = 0;
                        let mut use_overflow: bool = false;
                        let mut b_idx: usize = 0;
                        while b_idx < run_str.len() {
                            let next_b: usize = next_grapheme_boundary(run_str, b_idx);
                            if use_overflow {
                                rtl_overflow.push((b_idx, next_b));
                            } else if stack_len < rtl_stack.len() {
                                rtl_stack[stack_len] = (b_idx, next_b);
                                stack_len += 1;
                            } else {
                                rtl_overflow.clear();
                                rtl_overflow.extend_from_slice(&rtl_stack);
                                rtl_overflow.push((b_idx, next_b));
                                use_overflow = true;
                            }
                            b_idx = next_b;
                        }
                        let rtl_slice: &[(usize, usize)] = if use_overflow {
                            rtl_overflow.as_slice()
                        } else {
                            &rtl_stack[..stack_len]
                        };
                        for (idx, &(c_start, c_end)) in rtl_slice.iter().enumerate().rev() {
                            let adv_opt: Option<f32> =
                                shaped_advs.get(idx).copied().map(|adv: f32| adv * scale);
                            run_w_phys += Self::push_non_ascii_cluster(
                                (&run_str[c_start..c_end], adv_opt, true),
                                cluster_metrics,
                                style_meta,
                                (glyph_atlas, font_provider),
                                line_scratch,
                                max_glyph_slot.as_deref_mut(),
                            );
                        }
                    } else {
                        let mut b_idx: usize = 0;
                        let mut c_idx: usize = 0;
                        while b_idx < run_str.len() {
                            let next_b: usize = next_grapheme_boundary(run_str, b_idx);
                            let adv_opt: Option<f32> =
                                shaped_advs.get(c_idx).copied().map(|adv: f32| adv * scale);
                            run_w_phys += Self::push_non_ascii_cluster(
                                (&run_str[b_idx..next_b], adv_opt, false),
                                cluster_metrics,
                                style_meta,
                                (glyph_atlas, font_provider),
                                line_scratch,
                                max_glyph_slot.as_deref_mut(),
                            );
                            b_idx = next_b;
                            c_idx += 1;
                        }
                    }
                    run_w_phys
                });
        }
        line_w_phys
    }

    /// Precomputes the exact physical pixel rectangle for `DrawCommand::TextCaret` using direct ASCII slot lookup and extended grapheme cluster advances matching `TextRun`.
    ///
    /// # Arguments
    ///
    /// - `Option<&TextLayoutResult>` - Cached wrapped text layout, if present.
    /// - `&str` - Raw caret prefix text preserving trailing spaces.
    /// - `(Rect, Rect)` - Tuple `(text_rect, content_rect)` in logical pixels.
    /// - `TextStyle` - Typography style.
    /// - `(f32, f32, bool)` - Tuple `(caret_height, scale, multiline)`.
    /// - `(&mut GlyphAtlas, &NativeSystemFont)` - Mutable glyph atlas and system font provider.
    /// - `&mut Vec<(u32, f32, i16, u16, u16, u16)>` - Reusable per-line glyph scratch buffer avoiding per-frame allocations.
    ///
    /// # Returns
    ///
    /// - `Rect` - Physical pixel caret rectangle ready for band rasterization.
    #[must_use]
    fn resolve_text_caret_rect(
        layout_opt: Option<&TextLayoutResult>,
        raw_text: &str,
        rects: (Rect, Rect),
        style: TextStyle,
        caret_opts: (f32, f32, bool),
        atlas_and_font: (&mut GlyphAtlas, &NativeSystemFont),
        line_scratch: &mut Vec<(u32, f32, i16, u16, u16, u16)>,
    ) -> Rect {
        let (text_rect, content_rect): (Rect, Rect) = rects;
        let (caret_height, scale, multiline): (f32, f32, bool) = caret_opts;
        let (glyph_atlas, font_provider): (&mut GlyphAtlas, &NativeSystemFont) = atlas_and_font;
        let phys_font_size: f32 = style.get_font_size() * scale;
        let size_tenths: u16 = (phys_font_size.clamp(6.0, 256.0) * 10.0 + 0.5) as u16;
        let bold: bool = style.get_weight().is_bold();
        let family: FontFamily = style.get_family();
        let italic: bool = style.get_italic();
        let key_meta: (u16, bool, FontFamily, bool) = (size_tenths, bold, family, italic);
        let letter_sp: f32 = style.get_letter_spacing() * scale;
        let space_step: f32 = measure_effective_glyph_advance_phys(' ', style, scale);
        let tab_step: f32 = measure_effective_glyph_advance_phys('\t', style, scale);
        let (last_w_phys, line_idx, line_h_phys): (f32, usize, f32) = if let Some(layout) =
            layout_opt
        {
            let lh: f32 = layout.get_line_height_px() * scale;
            let idx: usize = layout.get_lines().len().saturating_sub(1);
            let w_phys: f32 = if let Some(line) = layout.get_lines().last() {
                let ascii_table_idx: usize =
                    glyph_atlas.ascii_table_index(size_tenths, bold, family, italic);
                let line_str: &str = line.get_text().as_str();
                let mut acc: f32 = if line_str.is_ascii() {
                    let mut sum_w: f32 = 0.0;
                    for &byte in line_str.as_bytes() {
                        if byte == b' ' {
                            sum_w += space_step;
                        } else if byte == b'\t' {
                            sum_w += tab_step;
                        } else {
                            let slot: u32 = glyph_atlas.get_or_rasterize_ascii_slot_with(
                                ascii_table_idx,
                                byte,
                                key_meta,
                                font_provider,
                            );
                            let adv: f32 = glyph_atlas.glyph_by_slot(slot).advance_px().max(1.0);
                            sum_w += adv + letter_sp;
                        }
                    }
                    sum_w
                } else {
                    line_scratch.clear();
                    Self::collect_non_ascii_line_clusters(
                        line_str,
                        (phys_font_size, scale, letter_sp, space_step, tab_step),
                        (ascii_table_idx, key_meta, style),
                        (glyph_atlas, font_provider),
                        line_scratch,
                        None,
                    )
                };
                let raw_tail: &str = raw_text.rsplit('\n').next().unwrap_or(raw_text);
                let is_trailing_ws: fn(&char) -> bool =
                    |ch: &char| matches!(*ch, ' ' | '\t' | '\u{3000}' | '\u{00A0}');
                let raw_ws_count: usize = raw_tail.chars().rev().take_while(is_trailing_ws).count();
                let line_ws_count: usize =
                    line_str.chars().rev().take_while(is_trailing_ws).count();
                let missing_ws: usize = raw_ws_count.saturating_sub(line_ws_count);
                for ws_ch in raw_tail.chars().rev().take(missing_ws) {
                    if ws_ch == ' ' {
                        acc += space_step;
                    } else if ws_ch == '\t' {
                        acc += tab_step;
                    } else {
                        acc +=
                            measure_effective_glyph_advance_phys(ws_ch, style, scale) + letter_sp;
                    }
                }
                acc
            } else {
                0.0
            };
            (w_phys, idx, lh)
        } else {
            (
                0.0,
                0,
                (style.get_font_size() * style.get_line_height()).max(1.0) * scale,
            )
        };
        let caret_h_phys: f32 = (caret_height * scale).max(2.0);
        let caret_w_phys: f32 = (1.5 * scale).round().max(1.0);
        let min_x: f32 = (content_rect.get_x() * scale).round();
        let max_x: f32 = (content_rect.right() * scale - caret_w_phys - 1.0).max(min_x);
        let base_x_phys: f32 = (text_rect.get_x() * scale).round();
        let box_w_phys: f32 = (text_rect.get_width() * scale).max(0.0);
        let align_x_phys: f32 = match style.get_align() {
            TextAlign::Left => 0.0,
            TextAlign::Center => ((box_w_phys - last_w_phys) * 0.5).max(0.0),
            TextAlign::Right => (box_w_phys - last_w_phys).max(0.0),
        };
        let caret_x_phys: f32 = (base_x_phys + align_x_phys.round() + last_w_phys)
            .min(max_x)
            .max(min_x);
        let caret_y_phys: f32 = if multiline {
            let raw_y: f32 = text_rect.get_y() * scale
                + (line_idx as f32) * line_h_phys
                + ((line_h_phys - caret_h_phys) * 0.5).max(0.0);
            raw_y
                .min(content_rect.bottom() * scale - caret_h_phys)
                .max(content_rect.get_y() * scale)
        } else {
            content_rect.get_y() * scale
                + ((content_rect.get_height() * scale - caret_h_phys) * 0.5).max(0.0)
        };
        Rect::new(
            caret_x_phys.round(),
            caret_y_phys.round(),
            caret_w_phys,
            caret_h_phys.round().max(2.0),
        )
    }

    /// Collects active rounded clip masks intersecting `vis` into `out` and returns their `(start, len)` span.
    ///
    /// # Arguments
    ///
    /// - `&[Option<RoundedClipMask>]` - Current rounded clip stack.
    /// - `&mut Vec<RoundedClipMask>` - Frame-wide rounded clip output buffer.
    /// - `Rect` - Visible clipped physical bounds of the command.
    ///
    /// # Returns
    ///
    /// - `(u32, u16)` - `(start_index, mask_count)` slice range inside `out`.
    #[must_use]
    fn collect_active_rounded(
        stack: &[Option<RoundedClipMask>],
        out: &mut Vec<RoundedClipMask>,
        vis: Rect,
    ) -> (u32, u16) {
        let start: u32 = out.len() as u32;
        for entry in stack.iter().copied().flatten() {
            if rect_intersects_rounded_corners(vis, entry.get_rect(), entry.get_radius()) {
                out.push(entry);
            }
        }
        let len: u16 = (out.len() as u32)
            .saturating_sub(start)
            .min(u16::MAX as u32) as u16;
        (start, len)
    }

    /// Computes two strictly-interior opaque cutout rectangles `(horizontal_bar, vertical_bar)` if the next command is an opaque `FillRoundedRect` with an opaque (or absent) border so `Clear` skips occluded interior spans bit-exactly.
    ///
    /// # Arguments
    ///
    /// - `Option<&DrawCommand>` - Immediately following command in the display list.
    /// - `f32` - Active DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `(Rect, Rect)` - Opaque inner rectangles safely skipped by `Clear` with zero visual change.
    #[must_use]
    fn resolve_opaque_clear_cutout(next_cmd: Option<&DrawCommand>, scale: f32) -> (Rect, Rect) {
        let Some(DrawCommand::FillRoundedRect {
            rect,
            color,
            radius,
            border,
        }) = next_cmd
        else {
            return (Rect::default(), Rect::default());
        };
        if color.get_alpha() != 255 {
            return (Rect::default(), Rect::default());
        }
        let border_width: f32 = if border.get_width() > 0.0 && border.get_color().get_alpha() < 255
        {
            (border.get_width() * scale).max(1.0)
        } else {
            0.0
        };
        let phys: Rect = snap_physical_rect(*rect, scale);
        let r_max: f32 = Self::scale_radius(*radius, scale)
            .max_radius()
            .min(phys.get_width() * 0.5)
            .min(phys.get_height() * 0.5);
        let pad: f32 = 1.5 + border_width;
        let h_w: f32 = (phys.get_width() - pad * 2.0).max(0.0);
        let h_h: f32 = (phys.get_height() - (r_max + pad) * 2.0).max(0.0);
        let cut_h: Rect = if h_w > 0.0 && h_h > 0.0 {
            Rect::new(phys.get_x() + pad, phys.get_y() + r_max + pad, h_w, h_h)
        } else {
            Rect::default()
        };
        let v_w: f32 = (phys.get_width() - (r_max + pad) * 2.0).max(0.0);
        let v_h: f32 = (phys.get_height() - pad * 2.0).max(0.0);
        let cut_v: Rect = if v_w > 0.0 && v_h > 0.0 {
            Rect::new(phys.get_x() + r_max + pad, phys.get_y() + pad, v_w, v_h)
        } else {
            Rect::default()
        };
        (cut_h, cut_v)
    }

    /// Computes two strictly-interior opaque cutout rectangles `(horizontal_bar, vertical_bar)` if the next command is an opaque `FillRoundedRect`.
    ///
    /// # Arguments
    ///
    /// - `Option<&DrawCommand>` - Immediately following command in the display list.
    /// - `f32` - Active DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `(Rect, Rect)` - Opaque inner rectangles safely skipped by `raster_shadow` with zero visual change.
    #[must_use]
    fn resolve_opaque_shadow_cutout(next_cmd: Option<&DrawCommand>, scale: f32) -> (Rect, Rect) {
        let Some(DrawCommand::FillRoundedRect {
            rect,
            color,
            radius,
            ..
        }) = next_cmd
        else {
            return (Rect::default(), Rect::default());
        };
        if color.get_alpha() != 255 {
            return (Rect::default(), Rect::default());
        }
        let phys: Rect = snap_physical_rect(*rect, scale);
        let r_max: f32 = Self::scale_radius(*radius, scale)
            .max_radius()
            .min(phys.get_width() * 0.5)
            .min(phys.get_height() * 0.5);
        let pad: f32 = 1.5;
        let h_w: f32 = (phys.get_width() - pad * 2.0).max(0.0);
        let h_h: f32 = (phys.get_height() - (r_max + pad) * 2.0).max(0.0);
        let cut_h: Rect = if h_w > 0.0 && h_h > 0.0 {
            Rect::new(phys.get_x() + pad, phys.get_y() + r_max + pad, h_w, h_h)
        } else {
            Rect::default()
        };
        let v_w: f32 = (phys.get_width() - (r_max + pad) * 2.0).max(0.0);
        let v_h: f32 = (phys.get_height() - pad * 2.0).max(0.0);
        let cut_v: Rect = if v_w > 0.0 && v_h > 0.0 {
            Rect::new(phys.get_x() + r_max + pad, phys.get_y() + pad, v_w, v_h)
        } else {
            Rect::default()
        };
        (cut_h, cut_v)
    }

    /// Saves only the non-interior (`cov < 16`) corner rows of a single cached `RoundedClipMask` via bulk row copies.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `RoundedClipMask` - Single active rounded clip mask.
    /// - `Rect` - Active band-clipped bounds.
    /// - `(u32, u32, u32)` - Tuple `(fb_w, band_y0, band_y1)`.
    /// - `&[CachedCornerMask]` - Read-only cached quadrant masks.
    /// - `&mut BandCornerScratch` - Reusable per-thread scratch storage.
    ///
    /// # Returns
    ///
    /// - `bool` - True when at least one dirty corner row was saved (or `false` if no dirty pixels intersect).
    fn save_single_cached_rounded_corners(
        band: &mut PixelBand<'_>,
        mask: RoundedClipMask,
        clip: Rect,
        band_bounds: (u32, u32, u32),
        corner_masks: &[CachedCornerMask],
        scratch: &mut BandCornerScratch,
    ) -> bool {
        let (fb_w, band_y0, band_y1): (u32, u32, u32) = band_bounds;
        let clip_x0: i32 = (clip.get_x().floor().max(0.0) as u32).min(fb_w) as i32;
        let clip_y0: i32 = (clip.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1) as i32;
        let clip_x1: i32 = (clip.right().ceil().max(0.0) as u32).min(fb_w) as i32;
        let clip_y1: i32 = (clip.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1) as i32;
        if clip_x0 >= clip_x1 || clip_y0 >= clip_y1 {
            return false;
        }
        let rect: Rect = mask.get_rect();
        let rx0_i: i32 = rect.get_x().round() as i32;
        let ry0_i: i32 = rect.get_y().round() as i32;
        let rx1_i: i32 = rect.right().round() as i32;
        let ry1_i: i32 = rect.bottom().round() as i32;
        let mask_ids: [u32; 4] = mask.get_corner_mask_ids();
        scratch.saved_bytes.clear();
        scratch.saved_rows.clear();
        for (query_val, &mask_id) in mask_ids.iter().enumerate() {
            if mask_id == u32::MAX {
                continue;
            }
            let Some(cm) = corner_masks.get(mask_id as usize) else {
                continue;
            };
            let dim_i: i32 = cm.dim as i32;
            let origin_x: i32 = if query_val == 0 || query_val == 3 {
                rx0_i
            } else {
                rx1_i - dim_i
            };
            let origin_y: i32 = if query_val == 0 || query_val == 1 {
                ry0_i
            } else {
                ry1_i - dim_i
            };
            let bx0: i32 = origin_x.max(clip_x0);
            let bx1: i32 = (origin_x + dim_i).min(clip_x1);
            let by0: i32 = origin_y.max(clip_y0);
            let by1: i32 = (origin_y + dim_i).min(clip_y1);
            if bx0 >= bx1 || by0 >= by1 {
                continue;
            }
            for y_i in by0..by1 {
                let my: usize = (y_i - origin_y) as usize;
                let span: CornerMaskRowSpan = cm.row_spans[my];
                if span.dirty_start >= span.dirty_end {
                    continue;
                }
                let sx0_i: i32 = (origin_x + (span.dirty_start as i32)).max(bx0);
                let sx1_i: i32 = (origin_x + (span.dirty_end as i32)).min(bx1);
                if sx0_i >= sx1_i {
                    continue;
                }
                let pos_y: u32 = y_i as u32;
                let sx0: u32 = sx0_i as u32;
                let sx1: u32 = sx1_i as u32;
                if let Some(row) = band.row_slice_mut(pos_y) {
                    let b0: usize = (sx0 as usize) * 4;
                    let b1: usize = (sx1 as usize) * 4;
                    let byte_off: usize = scratch.saved_bytes.len();
                    scratch.saved_bytes.extend_from_slice(&row[b0..b1]);
                    scratch.saved_rows.push(SavedCornerRow {
                        y: pos_y,
                        sx0,
                        sx1,
                        byte_off,
                        mask_id,
                        origin_x,
                        origin_y,
                    });
                }
            }
        }
        !scratch.saved_rows.is_empty()
    }

    /// Restores exterior corner runs via bulk `copy_from_slice` and blends only the 1-3px anti-aliased boundary pixels.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `&[CachedCornerMask]` - Read-only cached quadrant masks.
    /// - `&BandCornerScratch` - Saved corner bytes and row descriptors.
    fn restore_single_cached_rounded_corners(
        band: &mut PixelBand<'_>,
        corner_masks: &[CachedCornerMask],
        scratch: &BandCornerScratch,
    ) {
        let saved_bytes: &[u8] = scratch.saved_bytes.as_slice();
        for entry in scratch.saved_rows.iter() {
            let Some(row) = band.row_slice_mut(entry.y) else {
                continue;
            };
            let cm: &CachedCornerMask = &corner_masks[entry.mask_id as usize];
            let dim: usize = cm.dim as usize;
            let my: usize = ((entry.y as i32) - entry.origin_y) as usize;
            let span: CornerMaskRowSpan = cm.row_spans[my];
            let sx0_i: i32 = entry.sx0 as i32;
            let sx1_i: i32 = entry.sx1 as i32;
            if span.ext_start < span.ext_end {
                let ex0: i32 = (entry.origin_x + (span.ext_start as i32)).max(sx0_i);
                let ex1: i32 = (entry.origin_x + (span.ext_end as i32)).min(sx1_i);
                if ex0 < ex1 {
                    let dst_b0: usize = (ex0 as usize) * 4;
                    let dst_b1: usize = (ex1 as usize) * 4;
                    let src_b0: usize = entry.byte_off + ((ex0 - sx0_i) as usize) * 4;
                    let src_b1: usize = src_b0 + (dst_b1 - dst_b0);
                    row[dst_b0..dst_b1].copy_from_slice(&saved_bytes[src_b0..src_b1]);
                }
            }
            if span.aa_start < span.aa_end {
                let ax0: i32 = (entry.origin_x + (span.aa_start as i32)).max(sx0_i);
                let ax1: i32 = (entry.origin_x + (span.aa_end as i32)).min(sx1_i);
                if ax0 < ax1 {
                    let cov_row: &[u8] = &cm.cov[my * dim..(my + 1) * dim];
                    for x_i in ax0..ax1 {
                        let mx: usize = (x_i - entry.origin_x) as usize;
                        let cov_u8: u8 = cov_row[mx];
                        if cov_u8 >= 16 {
                            continue;
                        }
                        let dst_off: usize = (x_i as usize) * 4;
                        let src_off: usize = entry.byte_off + ((x_i - sx0_i) as usize) * 4;
                        let saved_rgba: [u8; 4] = [
                            saved_bytes[src_off],
                            saved_bytes[src_off + 1],
                            saved_bytes[src_off + 2],
                            saved_bytes[src_off + 3],
                        ];
                        if cov_u8 == 0 {
                            row[dst_off..dst_off + 4].copy_from_slice(&saved_rgba);
                        } else {
                            let cov: f32 = (cov_u8 as f32) * 0.0625;
                            lerp_pixel_slice_from_saved_linear(
                                &mut row[dst_off..dst_off + 4],
                                saved_rgba,
                                cov,
                            );
                        }
                    }
                }
            }
        }
    }

    /// Executes all prepped commands overlapping `band`'s vertical slice `[y_offset, y_end)` completely lock-free.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Disjoint mutable horizontal pixel band.
    /// - `&[DrawCommand]` - Full frame draw command slice.
    /// - `&[PreppedCommand]` - Pre-clipped command list.
    /// - `BandAuxSlices<'_>` - Pre-positioned glyphs, caret rectangles, active rounded clip masks, and cached corner masks.
    /// - `&GlyphAtlas` - Immutable pre-warmed glyph atlas.
    /// - `(f32, AntialiasingMode, u32, u32)` - Tuple `(scale, antialiasing, clip_x0, clip_x1)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixels in this band.
    pub(crate) fn render_band(
        band: &mut PixelBand<'_>,
        commands: &[DrawCommand],
        prepped: &[PreppedCommand],
        aux: BandAuxSlices<'_>,
        glyph_atlas: &GlyphAtlas,
        render_opts: (f32, AntialiasingMode, u32, u32),
    ) -> usize {
        let BandAuxSlices {
            positioned_glyphs,
            caret_rects,
            rounded_clips,
            corner_masks,
            band_indices,
        } = aux;
        let (scale, aa, clip_x0, clip_x1): (f32, AntialiasingMode, u32, u32) = render_opts;
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let fb_w: u32 = band.width();
        let bx0: u32 = clip_x0.min(fb_w);
        let bx1: u32 = clip_x1.clamp(bx0, fb_w);
        let band_rect: Rect = Rect::new(
            bx0 as f32,
            band_y0 as f32,
            (bx1 - bx0) as f32,
            (band_y1 - band_y0) as f32,
        );
        let has_any_rounded: bool = !rounded_clips.is_empty();
        let mut scratch: BandCornerScratch = if has_any_rounded {
            BAND_CORNER_SCRATCH
                .try_with(|cell: &RefCell<BandCornerScratch>| {
                    cell.try_borrow_mut()
                        .ok()
                        .map(|mut guard: RefMut<'_, BandCornerScratch>| take(&mut *guard))
                })
                .ok()
                .flatten()
                .unwrap_or_default()
        } else {
            BandCornerScratch::default()
        };
        let mut shaded: usize = 0;
        let prepped_len: usize = prepped.len();
        let total_iters: usize = band_indices.map_or(prepped_len, |idxs: &[u32]| idxs.len());
        let mut idx: usize = 0;
        while idx < total_iters {
            let item: &PreppedCommand = if let Some(idxs) = band_indices {
                let p_idx: usize = idxs[idx] as usize;
                idx += 1;
                &prepped[p_idx]
            } else {
                let cur_item: &PreppedCommand = &prepped[idx];
                if cur_item.get_cmd_index() == usize::MAX {
                    if cur_item.get_y1() <= band_y0 || cur_item.get_y0() >= band_y1 {
                        idx += (cur_item.get_skip_delta() as usize).max(1);
                    } else {
                        idx += 1;
                    }
                    continue;
                }
                idx += 1;
                if cur_item.get_y1() <= band_y0 || cur_item.get_y0() >= band_y1 {
                    continue;
                }
                cur_item
            };
            let Some(active_clip) = item.get_active_clip().intersect(band_rect) else {
                continue;
            };
            let cmd: &DrawCommand = &commands[item.get_cmd_index()];
            let rc_len: usize = item.get_rounded_clip_len() as usize;
            let item_masks: &[RoundedClipMask] = if rc_len > 0 {
                let start: usize = item.get_rounded_clip_start() as usize;
                let end: usize = start.saturating_add(rc_len).min(rounded_clips.len());
                &rounded_clips[start..end]
            } else {
                &[]
            };
            let mut corner_mode: u8 = 0;
            if !item_masks.is_empty() {
                let corner_clip: Rect = Self::command_cull_bounds(cmd, active_clip, scale)
                    .and_then(|vis: Rect| {
                        active_clip.intersect(Rect::new(
                            vis.get_x() - 1.0,
                            vis.get_y() - 1.0,
                            vis.get_width() + 2.0,
                            vis.get_height() + 2.0,
                        ))
                    })
                    .unwrap_or(active_clip);
                if item_masks.len() == 1 {
                    let mask: RoundedClipMask = item_masks[0];
                    let rect: Rect = mask.get_rect();
                    let max_r: f32 = (rect.get_width() * 0.5)
                        .min(rect.get_height() * 0.5)
                        .max(0.0);
                    let radius: CornerRadius = mask.get_radius();
                    let r_max: f32 = radius
                        .get_top_left()
                        .max(radius.get_top_right())
                        .max(radius.get_bottom_right())
                        .max(radius.get_bottom_left())
                        .min(max_r)
                        + 2.0;
                    let inside_cross: bool = (corner_clip.get_x() >= rect.get_x() + r_max
                        && corner_clip.right() <= rect.right() - r_max)
                        || (corner_clip.get_y() >= rect.get_y() + r_max
                            && corner_clip.bottom() <= rect.bottom() - r_max);
                    if !inside_cross {
                        let radii: [f32; 4] = [
                            radius.get_top_left().min(max_r),
                            radius.get_top_right().min(max_r),
                            radius.get_bottom_right().min(max_r),
                            radius.get_bottom_left().min(max_r),
                        ];
                        let ids: [u32; 4] = mask.get_corner_mask_ids();
                        let all_cached: bool =
                            radii
                                .iter()
                                .zip(ids.iter())
                                .all(|(&red_val, &id): (&f32, &u32)| {
                                    red_val <= 0.25 || (id as usize) < corner_masks.len()
                                });
                        if all_cached {
                            if Self::save_single_cached_rounded_corners(
                                band,
                                mask,
                                corner_clip,
                                (fb_w, band_y0, band_y1),
                                corner_masks,
                                &mut scratch,
                            ) {
                                corner_mode = 1;
                            }
                        } else {
                            scratch.corner_boxes.clear();
                            scratch.saved_bytes.clear();
                            collect_rounded_clip_boxes(
                                mask,
                                corner_clip,
                                (fb_w, band_y0, band_y1),
                                &mut scratch.corner_boxes,
                            );
                            if !scratch.corner_boxes.is_empty() {
                                for &(bx0, by0, bx1, by1) in scratch.corner_boxes.iter() {
                                    let b0: usize = (bx0 as usize) * 4;
                                    let b1: usize = (bx1 as usize) * 4;
                                    for pos_y in by0..by1 {
                                        if let Some(row) = band.row_slice_mut(pos_y) {
                                            scratch.saved_bytes.extend_from_slice(&row[b0..b1]);
                                        }
                                    }
                                }
                                corner_mode = 2;
                            }
                        }
                    }
                } else {
                    scratch.corner_boxes.clear();
                    scratch.saved_bytes.clear();
                    for mask in item_masks.iter().copied() {
                        collect_rounded_clip_boxes(
                            mask,
                            corner_clip,
                            (fb_w, band_y0, band_y1),
                            &mut scratch.corner_boxes,
                        );
                    }
                    if !scratch.corner_boxes.is_empty() {
                        for &(bx0, by0, bx1, by1) in scratch.corner_boxes.iter() {
                            let b0: usize = (bx0 as usize) * 4;
                            let b1: usize = (bx1 as usize) * 4;
                            for coord_y in by0..by1 {
                                if let Some(row) = band.row_slice_mut(coord_y) {
                                    scratch.saved_bytes.extend_from_slice(&row[b0..b1]);
                                }
                            }
                        }
                        corner_mode = 2;
                    }
                }
            }
            shaded += match cmd {
                DrawCommand::Clear(color) => {
                    let cutouts: (Rect, Rect) =
                        (item.get_opaque_cutout_h(), item.get_opaque_cutout_v());
                    if cutouts.0.get_width() > 0.0 || cutouts.1.get_width() > 0.0 {
                        let cx0: u32 = (active_clip.get_x().floor().max(0.0) as u32).min(fb_w);
                        let cx1: u32 = (active_clip.right().ceil().max(0.0) as u32).min(fb_w);
                        let cy0: u32 = (active_clip.get_y().floor().max(0.0) as u32)
                            .max(band_y0)
                            .min(band_y1);
                        let cy1: u32 = (active_clip.bottom().ceil().max(0.0) as u32)
                            .max(band_y0)
                            .min(band_y1);
                        let rgba: [u8; 4] = [
                            color.get_red(),
                            color.get_green(),
                            color.get_blue(),
                            color.get_alpha(),
                        ];
                        let mut count: usize = 0;
                        if cx0 < cx1 && cy0 < cy1 {
                            for sample_y in cy0..cy1 {
                                let (cut0, cut1): (u32, u32) =
                                    Self::shadow_row_cutout(sample_y, cutouts, cx0, cx1);
                                if cut0 <= cx0 && cut1 >= cx1 {
                                    continue;
                                }
                                if let Some(row) = band.row_slice_mut(sample_y) {
                                    if cut0 < cut1 {
                                        if cx0 < cut0 {
                                            fill_rgba_span_32(
                                                &mut row[(cx0 as usize) * 4..(cut0 as usize) * 4],
                                                rgba,
                                            );
                                            count += (cut0 - cx0) as usize;
                                        }
                                        if cut1 < cx1 {
                                            fill_rgba_span_32(
                                                &mut row[(cut1 as usize) * 4..(cx1 as usize) * 4],
                                                rgba,
                                            );
                                            count += (cx1 - cut1) as usize;
                                        }
                                    } else {
                                        fill_rgba_span_32(
                                            &mut row[(cx0 as usize) * 4..(cx1 as usize) * 4],
                                            rgba,
                                        );
                                        count += (cx1 - cx0) as usize;
                                    }
                                }
                            }
                        }
                        count
                    } else if active_clip.get_x() <= 0.0
                        && active_clip.get_width() >= (band.width() as f32)
                        && active_clip.get_y() <= (band_y0 as f32)
                        && active_clip.bottom() >= (band_y1 as f32)
                    {
                        band.clear(*color);
                        (band.width() as usize) * ((band_y1 - band_y0) as usize)
                    } else {
                        Self::fill_rect_clipped(band, active_clip, *color, active_clip)
                    }
                }
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    radius,
                    border,
                } => {
                    let phys_rect: Rect = snap_physical_rect(*rect, scale);
                    let phys_radius: CornerRadius = Self::scale_radius(*radius, scale);
                    let border_width: f32 = if border.get_width() > 0.0 {
                        (border.get_width() * scale).max(1.0)
                    } else {
                        0.0
                    };
                    let phys_border: Border = Border::new(border_width, border.get_color());
                    Self::raster_rounded_rect(
                        band,
                        phys_rect,
                        *color,
                        phys_radius,
                        phys_border,
                        active_clip,
                        aa,
                    )
                }
                DrawCommand::LinearGradientRect {
                    rect,
                    gradient,
                    radius,
                } => {
                    let phys_rect: Rect = snap_physical_rect(*rect, scale);
                    let phys_radius: CornerRadius = Self::scale_radius(*radius, scale);
                    Self::raster_gradient_rect(
                        band,
                        phys_rect,
                        *gradient,
                        phys_radius,
                        active_clip,
                        aa,
                    )
                }
                DrawCommand::RadialGradientRect {
                    rect,
                    gradient,
                    radius,
                } => {
                    let phys_rect: Rect = snap_physical_rect(*rect, scale);
                    let phys_radius: CornerRadius = Self::scale_radius(*radius, scale);
                    Self::raster_radial_gradient_rect(
                        band,
                        phys_rect,
                        *gradient,
                        phys_radius,
                        active_clip,
                        aa,
                    )
                }
                DrawCommand::ConicGradientRect {
                    rect,
                    gradient,
                    radius,
                } => {
                    let phys_rect: Rect = snap_physical_rect(*rect, scale);
                    let phys_radius: CornerRadius = Self::scale_radius(*radius, scale);
                    Self::raster_conic_gradient_rect(
                        band,
                        phys_rect,
                        *gradient,
                        phys_radius,
                        active_clip,
                        aa,
                    )
                }
                DrawCommand::BoxShadow {
                    rect,
                    radius,
                    shadow,
                } => {
                    let spread: f32 = shadow.get_spread_radius() * scale;
                    let blur: f32 = (shadow.get_blur_radius().max(0.5) * scale).min(96.0);
                    let sigma: f32 = (blur * 0.5).max(0.75);
                    let pad: f32 = (sigma * 3.0).ceil();
                    let base_rect: Rect = snap_physical_rect(*rect, scale);
                    let caster_rect: Rect = Rect::new(
                        base_rect.get_x() + (shadow.get_offset_x() * scale).round() - spread,
                        base_rect.get_y() + (shadow.get_offset_y() * scale).round() - spread,
                        (base_rect.get_width() + spread * 2.0).max(1.0),
                        (base_rect.get_height() + spread * 2.0).max(1.0),
                    );
                    let shadow_rect: Rect = Rect::new(
                        caster_rect.get_x() - pad,
                        caster_rect.get_y() - pad,
                        caster_rect.get_width() + pad * 2.0,
                        caster_rect.get_height() + pad * 2.0,
                    );
                    let raw_r: CornerRadius = Self::scale_radius(*radius, scale);
                    let phys_radius: CornerRadius = CornerRadius::new(
                        (raw_r.get_top_left() + spread).max(0.0),
                        (raw_r.get_top_right() + spread).max(0.0),
                        (raw_r.get_bottom_right() + spread).max(0.0),
                        (raw_r.get_bottom_left() + spread).max(0.0),
                    );
                    Self::raster_shadow(
                        band,
                        (shadow_rect, caster_rect, active_clip),
                        phys_radius,
                        sigma,
                        shadow.get_color(),
                        (item.get_opaque_cutout_h(), item.get_opaque_cutout_v()),
                    )
                }
                DrawCommand::BackdropBlur {
                    rect,
                    radius,
                    blur_radius,
                } => {
                    let phys_rect: Rect = snap_physical_rect(*rect, scale);
                    let phys_radius: CornerRadius = Self::scale_radius(*radius, scale);
                    let phys_blur: f32 = (*blur_radius * scale).clamp(0.5, BLUR_MAX_PHYS_RADIUS);
                    Self::raster_backdrop_blur(band, phys_rect, phys_radius, phys_blur, active_clip)
                }
                DrawCommand::TextRun { style, .. } => {
                    let g_start: usize = item.get_glyph_run_start() as usize;
                    let g_len: usize = item.get_glyph_run_len() as usize;
                    if let Some(run_slice) = positioned_glyphs.get(g_start..g_start + g_len) {
                        Self::raster_text_run_band(
                            band,
                            run_slice,
                            style.get_color(),
                            active_clip,
                            glyph_atlas,
                        )
                    } else {
                        0
                    }
                }
                DrawCommand::TextCaret { color, .. } => {
                    let cidx: usize = item.get_caret_rect_idx() as usize;
                    if let Some(&caret_rect) = caret_rects.get(cidx) {
                        Self::raster_rounded_rect(
                            band,
                            caret_rect,
                            *color,
                            CornerRadius::all(0.5 * scale),
                            Border::default(),
                            active_clip,
                            aa,
                        )
                    } else {
                        0
                    }
                }
                DrawCommand::Image {
                    rect,
                    buffer,
                    radius,
                    opacity,
                } => {
                    let eff_op: f32 = opacity.clamp(0.0, 1.0);
                    if eff_op <= 0.001 {
                        0
                    } else {
                        let phys_rect: Rect = snap_physical_rect(*rect, scale);
                        let phys_radius: CornerRadius = Self::scale_radius(*radius, scale);
                        Self::raster_rgba_bytes_with_opacity(
                            band,
                            phys_rect,
                            (buffer.get_width(), buffer.get_height(), buffer.get_pixels()),
                            phys_radius,
                            active_clip,
                            aa,
                            eff_op,
                        )
                    }
                }
                DrawCommand::SharedImage {
                    rect,
                    width,
                    height,
                    pixels,
                    radius,
                    opacity,
                } => {
                    let eff_op: f32 = opacity.clamp(0.0, 1.0);
                    if eff_op <= 0.001 {
                        0
                    } else {
                        let phys_rect: Rect = snap_physical_rect(*rect, scale);
                        let phys_radius: CornerRadius = Self::scale_radius(*radius, scale);
                        Self::raster_rgba_bytes_with_opacity(
                            band,
                            phys_rect,
                            (*width, *height, pixels.as_slice()),
                            phys_radius,
                            active_clip,
                            aa,
                            eff_op,
                        )
                    }
                }
                DrawCommand::Line {
                    from,
                    to,
                    color,
                    width,
                } => {
                    let p0: Point = Point::new(from.get_x() * scale, from.get_y() * scale);
                    let p1: Point = Point::new(to.get_x() * scale, to.get_y() * scale);
                    Self::raster_line(
                        band,
                        p0,
                        p1,
                        *color,
                        (width * scale).max(1.0),
                        active_clip,
                        aa,
                    )
                }
                DrawCommand::DashedLine {
                    from,
                    to,
                    color,
                    width,
                    dash,
                } => {
                    let p0: Point = Point::new(from.get_x() * scale, from.get_y() * scale);
                    let p1: Point = Point::new(to.get_x() * scale, to.get_y() * scale);
                    let phys_dash: StrokeDash = StrokeDash::new(
                        dash.get_dash_len() * scale,
                        dash.get_gap_len() * scale,
                        dash.get_phase() * scale,
                    );
                    Self::raster_dashed_line(
                        band,
                        (p0, p1),
                        *color,
                        (width * scale).max(1.0),
                        phys_dash,
                        active_clip,
                        aa,
                    )
                }
                DrawCommand::Circle {
                    center,
                    radius,
                    color,
                } => {
                    let point_coords: Point =
                        Point::new(center.get_x() * scale, center.get_y() * scale);
                    Self::raster_circle(band, point_coords, radius * scale, *color, active_clip, aa)
                }
                DrawCommand::Triangle { p0, p1, p2, color } => {
                    let v0: Point = Point::new(p0.get_x() * scale, p0.get_y() * scale);
                    let v1: Point = Point::new(p1.get_x() * scale, p1.get_y() * scale);
                    let v2: Point = Point::new(p2.get_x() * scale, p2.get_y() * scale);
                    Self::raster_triangle(band, v0, v1, v2, *color, active_clip, aa)
                }
                DrawCommand::SpriteRegion {
                    rect,
                    buffer,
                    src_rect,
                    tint,
                } => {
                    let phys_rect: Rect = snap_physical_rect(*rect, scale);
                    Self::raster_sprite_region(
                        band,
                        phys_rect,
                        buffer,
                        *src_rect,
                        *tint,
                        active_clip,
                        aa,
                    )
                }
                DrawCommand::ExternalSurface { .. }
                | DrawCommand::PushClip(_)
                | DrawCommand::PushRoundedClip { .. }
                | DrawCommand::PopClip => 0,
            };
            if corner_mode == 1 {
                Self::restore_single_cached_rounded_corners(band, corner_masks, &scratch);
            } else if corner_mode == 2 {
                let multi_mask: bool = item_masks.len() > 1;
                let saved_bytes: &[u8] = scratch.saved_bytes.as_slice();
                let mut byte_cursor: usize = 0;
                for (box_idx, &(bx0, by0, bx1, by1)) in scratch.corner_boxes.iter().enumerate() {
                    for value_y in by0..by1 {
                        let Some(row) = band.row_slice_mut(value_y) else {
                            byte_cursor += ((bx1 - bx0) as usize) * 4;
                            continue;
                        };
                        for pos_x in bx0..bx1 {
                            let saved_rgba: [u8; 4] = [
                                saved_bytes[byte_cursor],
                                saved_bytes[byte_cursor + 1],
                                saved_bytes[byte_cursor + 2],
                                saved_bytes[byte_cursor + 3],
                            ];
                            byte_cursor += 4;
                            if multi_mask
                                && scratch.corner_boxes[..box_idx].iter().any(
                                    |&(px0, py0, px1, py1): &(u32, u32, u32, u32)| {
                                        pos_x >= px0
                                            && pos_x < px1
                                            && value_y >= py0
                                            && value_y < py1
                                    },
                                )
                            {
                                continue;
                            }
                            let mut cov: f32 = 1.0;
                            for mask in item_masks.iter().copied() {
                                cov *= rounded_clip_coverage_cached(
                                    pos_x,
                                    value_y,
                                    mask,
                                    corner_masks,
                                    aa,
                                );
                                if cov <= 0.0005 {
                                    break;
                                }
                            }
                            let dst_off: usize = (pos_x as usize) * 4;
                            if cov <= 0.0005 {
                                row[dst_off..dst_off + 4].copy_from_slice(&saved_rgba);
                            } else if cov < 0.9995 {
                                lerp_pixel_slice_from_saved_linear(
                                    &mut row[dst_off..dst_off + 4],
                                    saved_rgba,
                                    cov,
                                );
                            }
                        }
                    }
                }
            }
        }
        if has_any_rounded {
            let _: bool = BAND_CORNER_SCRATCH
                .try_with(|cell: &RefCell<BandCornerScratch>| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        *guard = scratch;
                    }
                })
                .is_ok();
        }
        shaded
    }

    /// Scales a logical rectangle into physical pixels.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical rectangle.
    /// - `f32` - Scale factor.
    ///
    /// # Returns
    ///
    /// - `Rect` - Physical pixel rectangle.
    fn scale_rect(rect: Rect, scale: f32) -> Rect {
        Rect::new(
            rect.get_x() * scale,
            rect.get_y() * scale,
            rect.get_width() * scale,
            rect.get_height() * scale,
        )
    }

    /// Scales logical corner radii into physical pixel radii.
    ///
    /// # Arguments
    ///
    /// - `CornerRadius` - Logical corner radii.
    /// - `f32` - Scale factor.
    ///
    /// # Returns
    ///
    /// - `CornerRadius` - Physical corner radii.
    fn scale_radius(radius: CornerRadius, scale: f32) -> CornerRadius {
        CornerRadius::new(
            radius.get_top_left() * scale,
            radius.get_top_right() * scale,
            radius.get_bottom_right() * scale,
            radius.get_bottom_left() * scale,
        )
    }

    /// Fast axis-aligned solid rectangle fill clipped against `clip`.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical rectangle.
    /// - `Color` - Fill color.
    /// - `Rect` - Active clip rectangle.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of pixels shaded.
    fn fill_rect_clipped(band: &mut PixelBand<'_>, rect: Rect, color: Color, clip: Rect) -> usize {
        if color.get_alpha() == 0 {
            return 0;
        }
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let span_len: usize = (x1 - x0) as usize;
        let rows: usize = (y1 - y0) as usize;
        let sa: u8 = color.get_alpha();
        if sa == 255 {
            band.fill_rect_opaque_preclipped(
                x0,
                x1,
                y0,
                y1,
                [color.get_red(), color.get_green(), color.get_blue(), 255],
            );
        } else if let Some((rows_buf, row_stride)) = band.rows_slice_mut(y0, y1) {
            let bx0: usize = (x0 as usize) * 4;
            let bx1: usize = (x1 as usize) * 4;
            if span_len.saturating_mul(rows) >= 512 {
                let luts: [[u8; 256]; 4] = build_linear_blend_luts(color);
                for row in rows_buf.chunks_exact_mut(row_stride) {
                    fill_span_linear_luts_slice(&mut row[bx0..bx1], &luts);
                }
            } else {
                for row in rows_buf.chunks_exact_mut(row_stride) {
                    fill_span_linear_slice(&mut row[bx0..bx1], color);
                }
            }
        }
        span_len * rows
    }

    /// Precomputes 1D horizontal edge samples for vertical side strip `x_start..x_end` into stack buffer `out`.
    ///
    /// # Arguments
    ///
    /// - `(u32, u32)` - Inclusive/exclusive horizontal span `(x_start, x_end)`.
    /// - `(f32, f32, f32, f32)` - Box geometry `(center_x, half_w, half_h, border_w)`.
    /// - `(Color, Border)` - Fill color and border specification.
    /// - `([f32; 4], [f32; 4])` - Precomputed linear fill and border tuples `(lin_r, lin_g, lin_b, alpha_norm)`.
    /// - `AntialiasingMode` - Active anti-aliasing policy.
    /// - `&mut [EdgeBlendSample; ROUNDED_EDGE_STRIP_CAP]` - Stack-allocated sample destination.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Tuple `(sample_count, shaded_count)` written to `out`.
    #[must_use]
    fn build_vertical_edge_strip(
        x_span: (u32, u32),
        geom: (f32, f32, f32, f32),
        colors: (Color, Border),
        lin_colors: ([f32; 4], [f32; 4]),
        aa: AntialiasingMode,
        out: &mut [EdgeBlendSample; ROUNDED_EDGE_STRIP_CAP],
    ) -> (usize, usize) {
        let (x_start, x_end): (u32, u32) = x_span;
        let (cx, half_w, half_h, border_width): (f32, f32, f32, f32) = geom;
        let (color, border): (Color, Border) = colors;
        let (fill_lin, border_lin): ([f32; 4], [f32; 4]) = lin_colors;
        let has_border: bool = border_width > 0.0 && border.get_color().get_alpha() > 0;
        let inner_hw: f32 = (half_w - border_width).max(0.0);
        let inner_hh: f32 = (half_h - border_width).max(0.0);
        let mut len: usize = 0;
        let mut shaded: usize = 0;
        for pos_x in x_start..x_end {
            let px: f32 = (pos_x as f32) + 0.5 - cx;
            let dist: f32 = px.abs() - half_w;
            if dist > 0.85 {
                continue;
            }
            if !has_border {
                if dist < -0.85 {
                    let sa: u8 = color.get_alpha();
                    if sa > 0 {
                        let alpha_val: f32 = (sa as f32) * (1.0 / 255.0);
                        out[len] = EdgeBlendSample {
                            x: pos_x,
                            rgba: [color.get_red(), color.get_green(), color.get_blue(), 255],
                            sr_a: fill_lin[0] * alpha_val,
                            sg_a: fill_lin[1] * alpha_val,
                            sb_a: fill_lin[2] * alpha_val,
                            inv_a: 1.0 - alpha_val,
                            sa_u32: sa as u32,
                            is_opaque: sa == 255,
                        };
                        len += 1;
                        shaded += 1;
                    }
                    continue;
                }
                let outer_cov: f32 = sdf_coverage(dist, aa);
                if outer_cov > 0.0 && color.get_alpha() > 0 {
                    let alpha_f: f32 = ((color.get_alpha() as f32) * (1.0 / 255.0)) * outer_cov;
                    shaded += 1;
                    if alpha_f > 0.0002 {
                        let first_val: f32 = alpha_f.clamp(0.0, 1.0);
                        out[len] = EdgeBlendSample {
                            x: pos_x,
                            rgba: [color.get_red(), color.get_green(), color.get_blue(), 255],
                            sr_a: fill_lin[0] * first_val,
                            sg_a: fill_lin[1] * first_val,
                            sb_a: fill_lin[2] * first_val,
                            inv_a: 1.0 - first_val,
                            sa_u32: (first_val * 255.0) as u32,
                            is_opaque: first_val >= 0.9995,
                        };
                        len += 1;
                    }
                }
                continue;
            }
            if dist < -(border_width + 0.85) {
                let sa: u8 = color.get_alpha();
                if sa > 0 {
                    let area_val: f32 = (sa as f32) * (1.0 / 255.0);
                    out[len] = EdgeBlendSample {
                        x: pos_x,
                        rgba: [color.get_red(), color.get_green(), color.get_blue(), 255],
                        sr_a: fill_lin[0] * area_val,
                        sg_a: fill_lin[1] * area_val,
                        sb_a: fill_lin[2] * area_val,
                        inv_a: 1.0 - area_val,
                        sa_u32: sa as u32,
                        is_opaque: sa == 255,
                    };
                    len += 1;
                    shaded += 1;
                }
                continue;
            }
            let inner_dist: f32 = if inner_hw > 0.0 && inner_hh > 0.0 {
                px.abs() - inner_hw
            } else {
                2.0
            };
            if dist < -0.85 && inner_dist > 0.85 {
                let bc: Color = border.get_color();
                let sa: u8 = bc.get_alpha();
                let alpha_val_primary: f32 = (sa as f32) * (1.0 / 255.0);
                out[len] = EdgeBlendSample {
                    x: pos_x,
                    rgba: [bc.get_red(), bc.get_green(), bc.get_blue(), 255],
                    sr_a: border_lin[0] * alpha_val_primary,
                    sg_a: border_lin[1] * alpha_val_primary,
                    sb_a: border_lin[2] * alpha_val_primary,
                    inv_a: 1.0 - alpha_val_primary,
                    sa_u32: sa as u32,
                    is_opaque: sa == 255,
                };
                len += 1;
                shaded += 1;
                continue;
            }
            let outer_cov: f32 = sdf_coverage(dist, aa);
            if outer_cov <= 0.0 {
                continue;
            }
            let inner_cov: f32 = if inner_hw > 0.0 && inner_hh > 0.0 {
                sdf_coverage(inner_dist, aa)
            } else {
                0.0
            };
            let mixed: Color =
                composite_fill_and_border_precomputed(fill_lin, border_lin, outer_cov, inner_cov);
            let sa: u8 = mixed.get_alpha();
            if sa > 0 {
                let alpha_val_secondary: f32 = (sa as f32) * (1.0 / 255.0);
                out[len] = EdgeBlendSample {
                    x: pos_x,
                    rgba: [mixed.get_red(), mixed.get_green(), mixed.get_blue(), 255],
                    sr_a: SRGB_TO_LIN_LUT[mixed.get_red() as usize] * alpha_val_secondary,
                    sg_a: SRGB_TO_LIN_LUT[mixed.get_green() as usize] * alpha_val_secondary,
                    sb_a: SRGB_TO_LIN_LUT[mixed.get_blue() as usize] * alpha_val_secondary,
                    inv_a: 1.0 - alpha_val_secondary,
                    sa_u32: sa as u32,
                    is_opaque: sa == 255,
                };
                len += 1;
                shaded += 1;
            }
        }
        (len, shaded)
    }

    /// Rasterizes a rounded rectangle with optional border using edge-bounded 4x4 RGSS supersampling, precomputed 1D vertical edge strips, and linear-light spans.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical rectangle bounds.
    /// - `Color` - Fill color.
    /// - `CornerRadius` - Physical corner radii.
    /// - `Border` - Physical border specification.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of pixels shaded.
    fn raster_rounded_rect(
        band: &mut PixelBand<'_>,
        rect: Rect,
        color: Color,
        radius: CornerRadius,
        border: Border,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        if !rect.get_x().is_finite()
            || !rect.get_y().is_finite()
            || !rect.get_width().is_finite()
            || !rect.get_height().is_finite()
        {
            return 0;
        }
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let has_border: bool = border.get_width() > 0.0 && border.get_color().get_alpha() > 0;
        if radius.max_radius() <= 0.0 && !has_border {
            return Self::fill_rect_clipped(band, rect, color, clip);
        }
        if radius.max_radius() <= 0.0 && has_border && aa != AntialiasingMode::Msaa4x {
            let border_width: f32 = border.get_width();
            let bw_r: f32 = border_width.round();
            let rx: f32 = rect.get_x();
            let ry: f32 = rect.get_y();
            let rw: f32 = rect.get_width();
            let rh: f32 = rect.get_height();
            let int_aligned: bool = bw_r >= 1.0
                && (border_width - bw_r).abs() < 1e-4
                && (rx - rx.round()).abs() < 1e-4
                && (ry - ry.round()).abs() < 1e-4
                && (rw - rw.round()).abs() < 1e-4
                && (rh - rh.round()).abs() < 1e-4
                && rw >= bw_r * 2.0
                && rh >= bw_r * 2.0;
            if int_aligned {
                let bc: Color = border.get_color();
                let exact_border: Color = if bw_r < 2.0 {
                    let b_lin: [f32; 4] = [
                        SRGB_TO_LIN_LUT[bc.get_red() as usize],
                        SRGB_TO_LIN_LUT[bc.get_green() as usize],
                        SRGB_TO_LIN_LUT[bc.get_blue() as usize],
                        (bc.get_alpha() as f32) / 255.0,
                    ];
                    composite_fill_and_border_precomputed([0.0; 4], b_lin, 1.0, 0.0)
                } else {
                    bc
                };
                let mut shaded_fast: usize = 0;
                shaded_fast +=
                    Self::fill_rect_clipped(band, Rect::new(rx, ry, rw, bw_r), exact_border, clip);
                shaded_fast += Self::fill_rect_clipped(
                    band,
                    Rect::new(rx, ry + rh - bw_r, rw, bw_r),
                    exact_border,
                    clip,
                );
                let mid_h: f32 = rh - bw_r * 2.0;
                if mid_h > 0.0 {
                    shaded_fast += Self::fill_rect_clipped(
                        band,
                        Rect::new(rx, ry + bw_r, bw_r, mid_h),
                        exact_border,
                        clip,
                    );
                    shaded_fast += Self::fill_rect_clipped(
                        band,
                        Rect::new(rx + rw - bw_r, ry + bw_r, bw_r, mid_h),
                        exact_border,
                        clip,
                    );
                    let mid_w: f32 = rw - bw_r * 2.0;
                    if mid_w > 0.0 && color.get_alpha() > 0 {
                        shaded_fast += Self::fill_rect_clipped(
                            band,
                            Rect::new(rx + bw_r, ry + bw_r, mid_w, mid_h),
                            color,
                            clip,
                        );
                    }
                }
                return shaded_fast;
            }
        }
        let half_w: f32 = rect.get_width() * 0.5;
        let half_h: f32 = rect.get_height() * 0.5;
        let cx: f32 = rect.get_x() + half_w;
        let cy: f32 = rect.get_y() + half_h;
        let border_w: f32 = if has_border { border.get_width() } else { 0.0 };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let effective_r: f32 = radius.max_radius().min(half_w).min(half_h);
        let safe_inset: f32 = effective_r.max(border_w) + 1.5;
        let edge_inset: f32 = border_w + 1.5;
        let iy0: u32 = ((rect.get_y() + safe_inset).ceil().max(0.0) as u32).clamp(y0, y1);
        let iy1: u32 = ((rect.bottom() - safe_inset).floor().max(0.0) as u32).clamp(y0, y1);
        let ix0: u32 = ((rect.get_x() + edge_inset).ceil().max(0.0) as u32).clamp(x0, x1);
        let ix1: u32 = ((rect.right() - edge_inset).floor().max(0.0) as u32).clamp(x0, x1);
        let cx0: u32 = ((rect.get_x() + safe_inset).ceil().max(0.0) as u32).clamp(x0, x1);
        let cx1: u32 = ((rect.right() - safe_inset).floor().max(0.0) as u32).clamp(x0, x1);
        let has_interior: bool = iy0 < iy1 && ix0 < ix1;
        let has_center_band: bool = cx0 < cx1;
        let fill_lin: [f32; 4] = [
            SRGB_TO_LIN_LUT[color.get_red() as usize],
            SRGB_TO_LIN_LUT[color.get_green() as usize],
            SRGB_TO_LIN_LUT[color.get_blue() as usize],
            (color.get_alpha() as f32) / 255.0,
        ];
        let bc: Color = border.get_color();
        let border_lin: [f32; 4] = [
            SRGB_TO_LIN_LUT[bc.get_red() as usize],
            SRGB_TO_LIN_LUT[bc.get_green() as usize],
            SRGB_TO_LIN_LUT[bc.get_blue() as usize],
            (bc.get_alpha() as f32) / 255.0,
        ];
        let interior_luts: Option<[[u8; 256]; 4]> = if has_interior
            && color.get_alpha() > 0
            && color.get_alpha() < 255
            && ((ix1 - ix0) as usize).saturating_mul((iy1 - iy0) as usize) >= 512
        {
            Some(build_linear_blend_luts(color))
        } else {
            None
        };
        let mut shaded: usize = 0;
        if has_interior {
            for pos_y in y0..iy0 {
                let py: f32 = (pos_y as f32) + 0.5 - cy;
                let box_geom: (f32, f32, f32, f32) = (cx, py, half_w, half_h);
                if has_center_band {
                    shaded += Self::raster_rounded_corner_band_row(
                        band,
                        pos_y,
                        (x0, cx0, cx1, x1),
                        box_geom,
                        radius,
                        (color, border, fill_lin, border_lin),
                        (interior_luts.as_ref(), aa),
                    );
                } else if let Some(row) = band.row_slice_mut(pos_y) {
                    for pos_x in x0..x1 {
                        shaded += Self::shade_rounded_pixel_row(
                            row,
                            pos_x,
                            box_geom,
                            radius,
                            (color, border, fill_lin, border_lin),
                            aa,
                        );
                    }
                }
            }
            let use_1d_strip: bool = ((ix0 - x0) as usize) <= ROUNDED_EDGE_STRIP_CAP
                && ((x1 - ix1) as usize) <= ROUNDED_EDGE_STRIP_CAP;
            if use_1d_strip {
                let mut left_strip: [EdgeBlendSample; ROUNDED_EDGE_STRIP_CAP] =
                    [EdgeBlendSample::default(); ROUNDED_EDGE_STRIP_CAP];
                let mut right_strip: [EdgeBlendSample; ROUNDED_EDGE_STRIP_CAP] =
                    [EdgeBlendSample::default(); ROUNDED_EDGE_STRIP_CAP];
                let (left_len, left_shaded): (usize, usize) = if x0 < ix0 {
                    Self::build_vertical_edge_strip(
                        (x0, ix0),
                        (cx, half_w, half_h, border_w),
                        (color, border),
                        (fill_lin, border_lin),
                        aa,
                        &mut left_strip,
                    )
                } else {
                    (0, 0)
                };
                let (right_len, right_shaded): (usize, usize) = if ix1 < x1 {
                    Self::build_vertical_edge_strip(
                        (ix1, x1),
                        (cx, half_w, half_h, border_w),
                        (color, border),
                        (fill_lin, border_lin),
                        aa,
                        &mut right_strip,
                    )
                } else {
                    (0, 0)
                };
                let left_slice: &[EdgeBlendSample] = &left_strip[..left_len];
                let right_slice: &[EdgeBlendSample] = &right_strip[..right_len];
                let edge_shaded: usize = left_shaded + right_shaded;
                let has_edges: bool = left_len > 0 || right_len > 0;
                let fill_visible: bool = color.get_alpha() > 0;
                let fill_opaque: bool = color.get_alpha() == 255;
                let fill_rgba: [u8; 4] =
                    [color.get_red(), color.get_green(), color.get_blue(), 255];
                let interior_span: usize = (ix1 - ix0) as usize;
                let ix0_b: usize = (ix0 as usize) * 4;
                let ix1_b: usize = (ix1 as usize) * 4;
                if let Some((rows_buf, row_stride)) = band.rows_slice_mut(iy0, iy1) {
                    for row in rows_buf.chunks_exact_mut(row_stride) {
                        if fill_visible {
                            if fill_opaque {
                                fill_rgba_span_32(&mut row[ix0_b..ix1_b], fill_rgba);
                            } else if let Some(ref luts) = interior_luts {
                                fill_span_linear_luts_slice(&mut row[ix0_b..ix1_b], luts);
                            } else {
                                fill_span_linear_slice(&mut row[ix0_b..ix1_b], color);
                            }
                            shaded += interior_span;
                        }
                        if has_edges {
                            if left_len > 0 {
                                apply_edge_strip_row(row, left_slice);
                            }
                            if right_len > 0 {
                                apply_edge_strip_row(row, right_slice);
                            }
                            shaded += edge_shaded;
                        }
                    }
                }
            } else {
                let fill_visible: bool = color.get_alpha() > 0;
                let fill_opaque: bool = color.get_alpha() == 255;
                let fill_rgba: [u8; 4] =
                    [color.get_red(), color.get_green(), color.get_blue(), 255];
                let interior_span: usize = (ix1 - ix0) as usize;
                let ix0_b: usize = (ix0 as usize) * 4;
                let ix1_b: usize = (ix1 as usize) * 4;
                if let Some((rows_buf, row_stride)) = band.rows_slice_mut(iy0, iy1) {
                    for (coord_y, row) in (iy0..iy1).zip(rows_buf.chunks_exact_mut(row_stride)) {
                        let py: f32 = (coord_y as f32) + 0.5 - cy;
                        let box_geom: (f32, f32, f32, f32) = (cx, py, half_w, half_h);
                        if fill_visible {
                            if fill_opaque {
                                fill_rgba_span_32(&mut row[ix0_b..ix1_b], fill_rgba);
                            } else if let Some(ref luts) = interior_luts {
                                fill_span_linear_luts_slice(&mut row[ix0_b..ix1_b], luts);
                            } else {
                                fill_span_linear_slice(&mut row[ix0_b..ix1_b], color);
                            }
                            shaded += interior_span;
                        }
                        for coord_x in x0..ix0 {
                            shaded += Self::shade_rounded_pixel_row(
                                row,
                                coord_x,
                                box_geom,
                                radius,
                                (color, border, fill_lin, border_lin),
                                aa,
                            );
                        }
                        for sample_x in ix1..x1 {
                            shaded += Self::shade_rounded_pixel_row(
                                row,
                                sample_x,
                                box_geom,
                                radius,
                                (color, border, fill_lin, border_lin),
                                aa,
                            );
                        }
                    }
                }
            }
            for sample_y in iy1..y1 {
                let py: f32 = (sample_y as f32) + 0.5 - cy;
                let box_geom: (f32, f32, f32, f32) = (cx, py, half_w, half_h);
                if has_center_band {
                    shaded += Self::raster_rounded_corner_band_row(
                        band,
                        sample_y,
                        (x0, cx0, cx1, x1),
                        box_geom,
                        radius,
                        (color, border, fill_lin, border_lin),
                        (interior_luts.as_ref(), aa),
                    );
                } else if let Some(row) = band.row_slice_mut(sample_y) {
                    for value_x in x0..x1 {
                        shaded += Self::shade_rounded_pixel_row(
                            row,
                            value_x,
                            box_geom,
                            radius,
                            (color, border, fill_lin, border_lin),
                            aa,
                        );
                    }
                }
            }
            return shaded;
        }
        for value_y in y0..y1 {
            let py: f32 = (value_y as f32) + 0.5 - cy;
            let box_geom: (f32, f32, f32, f32) = (cx, py, half_w, half_h);
            if has_center_band {
                shaded += Self::raster_rounded_corner_band_row(
                    band,
                    value_y,
                    (x0, cx0, cx1, x1),
                    box_geom,
                    radius,
                    (color, border, fill_lin, border_lin),
                    (interior_luts.as_ref(), aa),
                );
            } else if let Some(row) = band.row_slice_mut(value_y) {
                for pos_x_primary in x0..x1 {
                    shaded += Self::shade_rounded_pixel_row(
                        row,
                        pos_x_primary,
                        box_geom,
                        radius,
                        (color, border, fill_lin, border_lin),
                        aa,
                    );
                }
            }
        }
        shaded
    }

    /// Rasterizes one corner-band row `[x0, cx0)`, `[cx0, cx1)`, and `[cx1, x1)` using analytical exterior rejection and bulk interior span fills.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `u32` - Global physical Y row coordinate.
    /// - `(u32, u32, u32, u32)` - Clamped horizontal bounds `(x0, cx0, cx1, x1)`.
    /// - `(f32, f32, f32, f32)` - Box geometry `(cx, py, half_w, half_h)`.
    /// - `CornerRadius` - Physical corner radii.
    /// - `(Color, Border, [f32; 4], [f32; 4])` - Fill color, border spec, and precomputed linear fill/border tuples.
    /// - `(Option<&[[u8; 256]; 4]>, AntialiasingMode)` - Optional prebuilt linear-light LUT and active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Exact shaded pixel count matching per-pixel evaluation.
    #[inline]
    fn raster_rounded_corner_band_row(
        band: &mut PixelBand<'_>,
        pos_y: u32,
        x_bounds: (u32, u32, u32, u32),
        geom: (f32, f32, f32, f32),
        radius: CornerRadius,
        style_colors: (Color, Border, [f32; 4], [f32; 4]),
        opts: (Option<&[[u8; 256]; 4]>, AntialiasingMode),
    ) -> usize {
        let (interior_luts, aa): (Option<&[[u8; 256]; 4]>, AntialiasingMode) = opts;
        let Some(row) = band.row_slice_mut(pos_y) else {
            return 0;
        };
        let (x0, cx0, cx1, x1): (u32, u32, u32, u32) = x_bounds;
        let (cx, py, half_w, half_h): (f32, f32, f32, f32) = geom;
        let (color, border, fill_lin, border_lin): (Color, Border, [f32; 4], [f32; 4]) =
            style_colors;
        let has_border: bool = border.get_width() > 0.0 && border.get_color().get_alpha() > 0;
        let border_w: f32 = if has_border { border.get_width() } else { 0.0 };
        let inner_thresh: f32 = if has_border {
            -(border_w + 0.85)
        } else {
            -0.85
        };
        let py_abs: f32 = py.abs();
        let fill_visible: bool = color.get_alpha() > 0;
        let fill_opaque: bool = color.get_alpha() == 255;
        let fill_rgba: [u8; 4] = [color.get_red(), color.get_green(), color.get_blue(), 255];
        let mut shaded: usize = 0;
        if x0 < cx0 {
            let pure_left: bool = ((cx0 - 1) as f32) + 0.5 < cx;
            if pure_left {
                let r_l: f32 = (if py < 0.0 {
                    radius.get_top_left()
                } else {
                    radius.get_bottom_left()
                })
                .min(half_w)
                .min(half_h)
                .max(0.0);
                let qy: f32 = py_abs - half_h + r_l;
                let r_out: f32 = r_l + 0.85;
                if qy <= r_out + 0.05 {
                    let vis_l0: u32 = if qy > 0.0 {
                        let max_vis_abs: f32 =
                            (half_w - r_l) + (r_out * r_out - qy * qy).max(0.0).sqrt() + 1.0;
                        ((cx - max_vis_abs - 0.5).floor().max(0.0) as u32).clamp(x0, cx0)
                    } else {
                        x0
                    };
                    let r_in: f32 = r_l + inner_thresh;
                    let max_in_abs: f32 = if qy <= 0.0 {
                        if qy < r_in - 0.05 {
                            half_w + inner_thresh - 1.0
                        } else {
                            -1.0
                        }
                    } else if r_in > 0.0 && qy < r_in - 0.05 {
                        (half_w - r_l) + (r_in * r_in - qy * qy).max(0.0).sqrt() - 1.0
                    } else {
                        -1.0
                    };
                    let in_l0: u32 = if max_in_abs > 0.0 {
                        ((cx - max_in_abs - 0.5).ceil().max(0.0) as u32).clamp(vis_l0, cx0)
                    } else {
                        cx0
                    };
                    for pos_x in vis_l0..in_l0 {
                        shaded += Self::shade_rounded_pixel_row(
                            row,
                            pos_x,
                            geom,
                            radius,
                            style_colors,
                            aa,
                        );
                    }
                    if in_l0 < cx0 && fill_visible {
                        let b0: usize = (in_l0 as usize) * 4;
                        let b1: usize = (cx0 as usize) * 4;
                        if fill_opaque {
                            fill_rgba_span_32(&mut row[b0..b1], fill_rgba);
                        } else if let Some(luts) = interior_luts {
                            fill_span_linear_luts_slice(&mut row[b0..b1], luts);
                        } else {
                            fill_span_linear_slice(&mut row[b0..b1], color);
                        }
                        shaded += (cx0 - in_l0) as usize;
                    }
                }
            } else {
                for coord_x in x0..cx0 {
                    shaded +=
                        Self::shade_rounded_pixel_row(row, coord_x, geom, radius, style_colors, aa);
                }
            }
        }
        if cx1 < x1 {
            let pure_right: bool = (cx1 as f32) + 0.5 >= cx;
            if pure_right {
                let r_r: f32 = (if py < 0.0 {
                    radius.get_top_right()
                } else {
                    radius.get_bottom_right()
                })
                .min(half_w)
                .min(half_h)
                .max(0.0);
                let qy: f32 = py_abs - half_h + r_r;
                let r_out: f32 = r_r + 0.85;
                if qy <= r_out + 0.05 {
                    let vis_r1: u32 = if qy > 0.0 {
                        let max_vis_abs: f32 =
                            (half_w - r_r) + (r_out * r_out - qy * qy).max(0.0).sqrt() + 1.0;
                        ((cx + max_vis_abs + 0.5).ceil().max(0.0) as u32).clamp(cx1, x1)
                    } else {
                        x1
                    };
                    let r_in: f32 = r_r + inner_thresh;
                    let max_in_abs: f32 = if qy <= 0.0 {
                        if qy < r_in - 0.05 {
                            half_w + inner_thresh - 1.0
                        } else {
                            -1.0
                        }
                    } else if r_in > 0.0 && qy < r_in - 0.05 {
                        (half_w - r_r) + (r_in * r_in - qy * qy).max(0.0).sqrt() - 1.0
                    } else {
                        -1.0
                    };
                    let in_r1: u32 = if max_in_abs > 0.0 {
                        ((cx + max_in_abs - 0.5).floor().max(0.0) as u32).clamp(cx1, vis_r1)
                    } else {
                        cx1
                    };
                    if cx1 < in_r1 && fill_visible {
                        let b0: usize = (cx1 as usize) * 4;
                        let b1: usize = (in_r1 as usize) * 4;
                        if fill_opaque {
                            fill_rgba_span_32(&mut row[b0..b1], fill_rgba);
                        } else if let Some(luts) = interior_luts {
                            fill_span_linear_luts_slice(&mut row[b0..b1], luts);
                        } else {
                            fill_span_linear_slice(&mut row[b0..b1], color);
                        }
                        shaded += (in_r1 - cx1) as usize;
                    }
                    for sample_x in in_r1..vis_r1 {
                        shaded += Self::shade_rounded_pixel_row(
                            row,
                            sample_x,
                            geom,
                            radius,
                            style_colors,
                            aa,
                        );
                    }
                }
            } else {
                for value_x in cx1..x1 {
                    shaded +=
                        Self::shade_rounded_pixel_row(row, value_x, geom, radius, style_colors, aa);
                }
            }
        }
        let dist_y: f32 = py_abs - half_h;
        let outer_cov: f32 = sdf_coverage(dist_y, aa);
        if outer_cov > 0.0 {
            let b0: usize = (cx0 as usize) * 4;
            let b1: usize = (cx1 as usize) * 4;
            if has_border {
                let inner_hh: f32 = (half_h - border_w).max(0.0);
                let inner_cov: f32 = if inner_hh > 0.0 && half_w > border_w {
                    sdf_coverage(py_abs - inner_hh, aa)
                } else {
                    0.0
                };
                let mixed: Color = composite_fill_and_border_precomputed(
                    fill_lin, border_lin, outer_cov, inner_cov,
                );
                if mixed.get_alpha() > 0 {
                    fill_span_linear_slice(&mut row[b0..b1], mixed);
                }
                shaded += (cx1 - cx0) as usize;
            } else if fill_visible {
                let row_color: Color = color.multiply_alpha(outer_cov);
                if row_color == color
                    && let Some(luts) = interior_luts
                {
                    fill_span_linear_luts_slice(&mut row[b0..b1], luts);
                } else {
                    fill_span_linear_slice(&mut row[b0..b1], row_color);
                }
                shaded += (cx1 - cx0) as usize;
            }
        }
        shaded
    }

    /// Evaluates fast early-rejected analytical SDF and edge-only 4x4 RGSS coverage directly onto a mutable scanline slice.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Target scanline RGBA8 slice.
    /// - `u32` - Global pixel X coordinate.
    /// - `(f32, f32, f32, f32)` - Box geometry `(center_x, rel_py, half_w, half_h)`.
    /// - `CornerRadius` - Physical corner radii.
    /// - `(Color, Border, [f32; 4], [f32; 4])` - Fill color, border spec, and precomputed linear fill/border tuples.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - `1` if the pixel was shaded, `0` otherwise.
    #[inline(always)]
    fn shade_rounded_pixel_row(
        row: &mut [u8],
        pos_x: u32,
        geom: (f32, f32, f32, f32),
        radius: CornerRadius,
        style_colors: (Color, Border, [f32; 4], [f32; 4]),
        aa: AntialiasingMode,
    ) -> usize {
        let (cx, py, half_w, half_h): (f32, f32, f32, f32) = geom;
        let (color, border, fill_lin, border_lin): (Color, Border, [f32; 4], [f32; 4]) =
            style_colors;
        let fill_rgb: [f32; 3] = [fill_lin[0], fill_lin[1], fill_lin[2]];
        let px: f32 = (pos_x as f32) + 0.5 - cx;
        let corner_r: f32 = quadrant_corner_radius(radius, px, py)
            .min(half_w)
            .min(half_h);
        let dist: f32 = rounded_box_sdf(px, py, half_w, half_h, corner_r);
        if dist > 0.85 {
            return 0;
        }
        let has_border: bool = border.get_width() > 0.0 && border.get_color().get_alpha() > 0;
        let border_width: f32 = if has_border { border.get_width() } else { 0.0 };
        if !has_border {
            if dist < -0.85 {
                if color.get_alpha() > 0 {
                    blend_row_pixel_linear_precomputed(row, pos_x, color, fill_rgb);
                    return 1;
                }
                return 0;
            }
            let in_corner_edge: bool = aa != AntialiasingMode::None
                && corner_r > 0.5
                && px.abs() > (half_w - corner_r - 1.5)
                && py.abs() > (half_h - corner_r - 1.5);
            let outer_cov: f32 = if in_corner_edge {
                rounded_box_supersampled_coverage(px, py, half_w, half_h, corner_r, 0.0).0
            } else {
                sdf_coverage(dist, aa)
            };
            if outer_cov > 0.0 && color.get_alpha() > 0 {
                let alpha_f: f32 = ((color.get_alpha() as f32) * (1.0 / 255.0)) * outer_cov;
                blend_row_pixel_f32_precomputed(row, pos_x, color, fill_rgb, alpha_f);
                return 1;
            }
            return 0;
        }
        if dist < -(border_width + 0.85) {
            if color.get_alpha() > 0 {
                blend_row_pixel_linear_precomputed(row, pos_x, color, fill_rgb);
                return 1;
            }
            return 0;
        }
        let inner_hw: f32 = (half_w - border_width).max(0.0);
        let inner_hh: f32 = (half_h - border_width).max(0.0);
        let inner_r: f32 = (corner_r - border_width).max(0.0);
        let inner_dist: f32 = if inner_hw > 0.0 && inner_hh > 0.0 {
            rounded_box_sdf(px, py, inner_hw, inner_hh, inner_r)
        } else {
            2.0
        };
        if dist < -0.85 && inner_dist > 0.85 {
            let border_rgb: [f32; 3] = [border_lin[0], border_lin[1], border_lin[2]];
            blend_row_pixel_linear_precomputed(row, pos_x, border.get_color(), border_rgb);
            return 1;
        }
        let in_corner_zone: bool = aa != AntialiasingMode::None
            && corner_r > 0.5
            && px.abs() > (half_w - corner_r - 1.5)
            && py.abs() > (half_h - corner_r - 1.5);
        let (outer_cov, inner_cov): (f32, f32) = if in_corner_zone {
            rounded_box_supersampled_coverage(px, py, half_w, half_h, corner_r, border_width)
        } else {
            let oc: f32 = sdf_coverage(dist, aa);
            if oc <= 0.0 {
                return 0;
            }
            let ic: f32 = if inner_hw > 0.0 && inner_hh > 0.0 {
                sdf_coverage(inner_dist, aa)
            } else {
                0.0
            };
            (oc, ic)
        };
        if outer_cov <= 0.0 {
            return 0;
        }
        let mixed: Color =
            composite_fill_and_border_precomputed(fill_lin, border_lin, outer_cov, inner_cov);
        if mixed.get_alpha() > 0 {
            let mixed_rgb: [f32; 3] = [
                SRGB_TO_LIN_LUT[mixed.get_red() as usize],
                SRGB_TO_LIN_LUT[mixed.get_green() as usize],
                SRGB_TO_LIN_LUT[mixed.get_blue() as usize],
            ];
            blend_row_pixel_linear_precomputed(row, pos_x, mixed, mixed_rgb);
            return 1;
        }
        0
    }

    /// Fills a constant-coverage horizontal span `[sx0, sx1)` on row `y` for a pure vertical gradient.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `(u32, u32, u32)` - Tuple `(sx0, sx1, y)` defining the horizontal span.
    /// - `Color` - Row-constant interpolated gradient color.
    /// - `f32` - Row-constant coverage in `(0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of pixels shaded across `[sx0, sx1)`.
    #[inline(always)]
    fn fill_vertical_gradient_span(
        band: &mut PixelBand<'_>,
        coords: (u32, u32, u32),
        sample: Color,
        cov: f32,
    ) -> usize {
        let (sx0, sx1, pos_y): (u32, u32, u32) = coords;
        if sx0 >= sx1 || cov <= 0.0 {
            return 0;
        }
        let alpha_f: f32 = ((sample.get_alpha() as f32) * (1.0 / 255.0)) * cov;
        if alpha_f >= 0.9995 {
            band.fill_span(
                sx0,
                sx1,
                pos_y,
                Color::new(sample.get_red(), sample.get_green(), sample.get_blue(), 255),
            );
        } else if alpha_f > 0.0005 {
            band.blend_shadow_span_const_alpha(sx0, sx1, pos_y, sample, alpha_f);
        } else if alpha_f > 0.0002
            && let Some(row) = band.row_slice_mut(pos_y)
        {
            let y_term: f32 = ((pos_y as f32) + 0.5) * 0.005_837_15;
            for pos_x in sx0..sx1 {
                blend_gradient_row_pixel(row, pos_x, y_term, sample, cov);
            }
        }
        (sx1 - sx0) as usize
    }

    /// Fills a full-coverage or constant-coverage horizontal span `[sx0, sx1)` for a horizontal or diagonal gradient.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Mutable target framebuffer scanline slice.
    /// - `(u32, u32, f32)` - Tuple `(sx0, sx1, y_term)` for span bounds and IGN phase.
    /// - `(f32, f32, f32)` - Tuple `(t_start, dt_dx, cov)` for incremental gradient stepping.
    /// - `(Color, Color)` - Gradient endpoints `(start_color, end_color)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of pixels shaded across `[sx0, sx1)`.
    #[inline(always)]
    fn fill_angled_gradient_span(
        row: &mut [u8],
        coords: (u32, u32, f32),
        step: (f32, f32, f32),
        stops: (Color, Color),
    ) -> usize {
        let (sx0, sx1, y_term): (u32, u32, f32) = coords;
        let (t_start, dt_dx, cov): (f32, f32, f32) = step;
        let (start_c, end_c): (Color, Color) = stops;
        if sx0 >= sx1 || cov <= 0.0 {
            return 0;
        }
        let byte_start: usize = (sx0 as usize) * 4;
        let byte_end: usize = (sx1 as usize) * 4;
        if byte_end > row.len() {
            return 0;
        }
        let sr_f: f32 = start_c.get_red() as f32;
        let sg_f: f32 = start_c.get_green() as f32;
        let sb_f: f32 = start_c.get_blue() as f32;
        let er_f: f32 = end_c.get_red() as f32;
        let eg_f: f32 = end_c.get_green() as f32;
        let eb_f: f32 = end_c.get_blue() as f32;
        let both_opaque: bool = start_c.get_alpha() == 255 && end_c.get_alpha() == 255;
        let dr_f: f32 = er_f - sr_f;
        let dg_f: f32 = eg_f - sg_f;
        let db_f: f32 = eb_f - sb_f;
        let mut t_cur: f32 = t_start;
        if both_opaque && cov >= 0.9995 {
            let chunks: &mut [[u8; 4]] = row[byte_start..byte_end].as_chunks_mut::<4>().0;
            let (blocks4, tail): (&mut [[[u8; 4]; 4]], &mut [[u8; 4]]) =
                chunks.as_chunks_mut::<4>();
            let mut x_cur: f32 = (sx0 as f32) + 0.5;
            let dt4: f32 = dt_dx * 4.0;
            #[cfg(target_arch = "aarch64")]
            {
                let dt_offsets: [f32; 4] = [0.0, dt_dx, dt_dx * 2.0, dt_dx * 3.0];
                let x_offsets: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
                // SAFETY: NEON is baseline on `aarch64` and all local arrays span 4 `f32` lanes.
                unsafe {
                    let v_zero: float32x4_t = vdupq_n_f32(0.0);
                    let v_one: float32x4_t = vdupq_n_f32(1.0);
                    let v_255: float32x4_t = vdupq_n_f32(255.0);
                    let v_sr: float32x4_t = vdupq_n_f32(sr_f);
                    let v_sg: float32x4_t = vdupq_n_f32(sg_f);
                    let v_sb: float32x4_t = vdupq_n_f32(sb_f);
                    let v_dr: float32x4_t = vdupq_n_f32(dr_f);
                    let v_dg: float32x4_t = vdupq_n_f32(dg_f);
                    let v_db: float32x4_t = vdupq_n_f32(db_f);
                    let v_ign_k: float32x4_t = vdupq_n_f32(0.067_110_56);
                    let v_ign_m: float32x4_t = vdupq_n_f32(52.982_918);
                    let v_yterm: float32x4_t = vdupq_n_f32(y_term);
                    let v_dt_off: float32x4_t = vld1q_f32(dt_offsets.as_ptr());
                    let v_x_off: float32x4_t = vld1q_f32(x_offsets.as_ptr());
                    for blk in blocks4.iter_mut() {
                        let vt: float32x4_t = vminq_f32(
                            vmaxq_f32(vaddq_f32(vdupq_n_f32(t_cur), v_dt_off), v_zero),
                            v_one,
                        );
                        let vx: float32x4_t = vaddq_f32(vdupq_n_f32(x_cur), v_x_off);
                        let u0: float32x4_t = vmlaq_f32(v_yterm, vx, v_ign_k);
                        let f0: float32x4_t = vsubq_f32(u0, vrndmq_f32(u0));
                        let u1: float32x4_t = vmulq_f32(v_ign_m, f0);
                        let vd: float32x4_t = vsubq_f32(u1, vrndmq_f32(u1));
                        let vr: uint32x4_t = vcvtq_u32_f32(vminq_f32(
                            vmaxq_f32(vaddq_f32(vmlaq_f32(v_sr, vt, v_dr), vd), v_zero),
                            v_255,
                        ));
                        let vg: uint32x4_t = vcvtq_u32_f32(vminq_f32(
                            vmaxq_f32(vaddq_f32(vmlaq_f32(v_sg, vt, v_dg), vd), v_zero),
                            v_255,
                        ));
                        let vb: uint32x4_t = vcvtq_u32_f32(vminq_f32(
                            vmaxq_f32(vaddq_f32(vmlaq_f32(v_sb, vt, v_db), vd), v_zero),
                            v_255,
                        ));
                        let packed: uint32x4_t = vorrq_u32(
                            vorrq_u32(vr, vshlq_n_u32::<8>(vg)),
                            vorrq_u32(vshlq_n_u32::<16>(vb), vdupq_n_u32(0xFF00_0000)),
                        );
                        vst1q_u8(blk.as_mut_ptr().cast::<u8>(), vreinterpretq_u8_u32(packed));
                        t_cur += dt4;
                        x_cur += 4.0;
                    }
                }
            }
            #[cfg(not(target_arch = "aarch64"))]
            for blk in blocks4.iter_mut() {
                let t0: f32 = t_cur.clamp(0.0, 1.0);
                let t1: f32 = (t_cur + dt_dx).clamp(0.0, 1.0);
                let t2: f32 = (t_cur + dt_dx * 2.0).clamp(0.0, 1.0);
                let t3: f32 = (t_cur + dt_dx * 3.0).clamp(0.0, 1.0);
                let d0: f32 = (52.982_918 * (x_cur * 0.067_110_56 + y_term).fract()).fract();
                let d1: f32 =
                    (52.982_918 * ((x_cur + 1.0) * 0.067_110_56 + y_term).fract()).fract();
                let d2: f32 =
                    (52.982_918 * ((x_cur + 2.0) * 0.067_110_56 + y_term).fract()).fract();
                let d3: f32 =
                    (52.982_918 * ((x_cur + 3.0) * 0.067_110_56 + y_term).fract()).fract();
                let t_arr: [f32; 4] = [t0, t1, t2, t3];
                let d_arr: [f32; 4] = [d0, d1, d2, d3];
                let mut r_out: [f32; 4] = [0.0; 4];
                let mut g_out: [f32; 4] = [0.0; 4];
                let mut b_out: [f32; 4] = [0.0; 4];
                #[cfg(target_arch = "x86_64")]
                {
                    // SAFETY: SSE2 is baseline on `x86_64` and all local arrays span 4 `f32` lanes.
                    unsafe {
                        let vt: __m128 = _mm_loadu_ps(t_arr.as_ptr());
                        let vd: __m128 = _mm_loadu_ps(d_arr.as_ptr());
                        let vr: __m128 = _mm_add_ps(
                            _mm_add_ps(_mm_set1_ps(sr_f), _mm_mul_ps(vt, _mm_set1_ps(dr_f))),
                            vd,
                        );
                        let vg: __m128 = _mm_add_ps(
                            _mm_add_ps(_mm_set1_ps(sg_f), _mm_mul_ps(vt, _mm_set1_ps(dg_f))),
                            vd,
                        );
                        let vb: __m128 = _mm_add_ps(
                            _mm_add_ps(_mm_set1_ps(sb_f), _mm_mul_ps(vt, _mm_set1_ps(db_f))),
                            vd,
                        );
                        _mm_storeu_ps(r_out.as_mut_ptr(), vr);
                        _mm_storeu_ps(g_out.as_mut_ptr(), vg);
                        _mm_storeu_ps(b_out.as_mut_ptr(), vb);
                    }
                }
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                {
                    // SAFETY: SIMD128 is enabled under this cfg and all local arrays span 16 bytes.
                    unsafe {
                        let vt: v128 = v128_load(t_arr.as_ptr().cast::<v128>());
                        let vd: v128 = v128_load(d_arr.as_ptr().cast::<v128>());
                        let vr: v128 = f32x4_add(
                            f32x4_add(f32x4_splat(sr_f), f32x4_mul(vt, f32x4_splat(dr_f))),
                            vd,
                        );
                        let vg: v128 = f32x4_add(
                            f32x4_add(f32x4_splat(sg_f), f32x4_mul(vt, f32x4_splat(dg_f))),
                            vd,
                        );
                        let vb: v128 = f32x4_add(
                            f32x4_add(f32x4_splat(sb_f), f32x4_mul(vt, f32x4_splat(db_f))),
                            vd,
                        );
                        v128_store(r_out.as_mut_ptr().cast::<v128>(), vr);
                        v128_store(g_out.as_mut_ptr().cast::<v128>(), vg);
                        v128_store(b_out.as_mut_ptr().cast::<v128>(), vb);
                    }
                }
                #[cfg(not(target_arch = "x86_64"))]
                #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                {
                    for lane in 0..4usize {
                        r_out[lane] = sr_f + dr_f * t_arr[lane] + d_arr[lane];
                        g_out[lane] = sg_f + dg_f * t_arr[lane] + d_arr[lane];
                        b_out[lane] = sb_f + db_f * t_arr[lane] + d_arr[lane];
                    }
                }
                blk[0] = [
                    r_out[0].clamp(0.0, 255.0) as u8,
                    g_out[0].clamp(0.0, 255.0) as u8,
                    b_out[0].clamp(0.0, 255.0) as u8,
                    255,
                ];
                blk[1] = [
                    r_out[1].clamp(0.0, 255.0) as u8,
                    g_out[1].clamp(0.0, 255.0) as u8,
                    b_out[1].clamp(0.0, 255.0) as u8,
                    255,
                ];
                blk[2] = [
                    r_out[2].clamp(0.0, 255.0) as u8,
                    g_out[2].clamp(0.0, 255.0) as u8,
                    b_out[2].clamp(0.0, 255.0) as u8,
                    255,
                ];
                blk[3] = [
                    r_out[3].clamp(0.0, 255.0) as u8,
                    g_out[3].clamp(0.0, 255.0) as u8,
                    b_out[3].clamp(0.0, 255.0) as u8,
                    255,
                ];
                t_cur += dt4;
                x_cur += 4.0;
            }
            for px in tail.iter_mut() {
                let factor_val: f32 = t_cur.clamp(0.0, 1.0);
                let ign: f32 = (52.982_918 * (x_cur * 0.067_110_56 + y_term).fract()).fract();
                px[0] = (sr_f + dr_f * factor_val + ign).clamp(0.0, 255.0) as u8;
                px[1] = (sg_f + dg_f * factor_val + ign).clamp(0.0, 255.0) as u8;
                px[2] = (sb_f + db_f * factor_val + ign).clamp(0.0, 255.0) as u8;
                px[3] = 255;
                t_cur += dt_dx;
                x_cur += 1.0;
            }
            return (sx1 - sx0) as usize;
        }
        let sa_f: f32 = start_c.get_alpha() as f32;
        let ea_f: f32 = end_c.get_alpha() as f32;
        for pos_x in sx0..sx1 {
            let callback_ref: f32 = t_cur.clamp(0.0, 1.0);
            let inv: f32 = 1.0 - callback_ref;
            let sample: Color = Color::new(
                (sr_f * inv + er_f * callback_ref + 0.5) as u8,
                (sg_f * inv + eg_f * callback_ref + 0.5) as u8,
                (sb_f * inv + eb_f * callback_ref + 0.5) as u8,
                (sa_f * inv + ea_f * callback_ref + 0.5) as u8,
            );
            blend_gradient_row_pixel(row, pos_x, y_term, sample, cov);
            t_cur += dt_dx;
        }
        (sx1 - sx0) as usize
    }

    /// Rasterizes a two-stop linear gradient inside an SDF rounded rectangle with vertical/interior fast paths and corner AA.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical bounds.
    /// - `LinearGradient` - Gradient angle and stops.
    /// - `CornerRadius` - Physical corner radii.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_gradient_rect(
        band: &mut PixelBand<'_>,
        rect: Rect,
        gradient: LinearGradient,
        radius: CornerRadius,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let rad: f32 = gradient.get_angle_deg().to_radians();
        let dir_x: f32 = rad.sin();
        let dir_y: f32 = rad.cos();
        let start_c: Color = gradient.get_start_color();
        let end_c: Color = gradient.get_end_color();
        let half_w: f32 = rect.get_width() * 0.5;
        let half_h: f32 = rect.get_height() * 0.5;
        let cx: f32 = rect.get_x() + half_w;
        let cy: f32 = rect.get_y() + half_h;
        let inv_w: f32 = if rect.get_width() > 0.0 {
            1.0 / rect.get_width()
        } else {
            0.0
        };
        let inv_h: f32 = if rect.get_height() > 0.0 {
            1.0 / rect.get_height()
        } else {
            0.0
        };
        let r_max: f32 = radius.max_radius().min(half_w).min(half_h).max(0.0);
        let ix0: u32 = ((rect.get_x() + 1.0).ceil().max(0.0) as u32).clamp(x0, x1);
        let ix1: u32 = ((rect.right() - 1.0).floor().max(0.0) as u32).clamp(ix0, x1);
        let iy0: u32 = ((rect.get_y() + r_max + 1.0).ceil().max(0.0) as u32).clamp(y0, y1);
        let iy1: u32 = ((rect.bottom() - r_max - 1.0).floor().max(0.0) as u32).clamp(iy0, y1);
        let cx0: u32 = ((rect.get_x() + r_max + 1.0).ceil().max(0.0) as u32).clamp(x0, x1);
        let cx1: u32 = ((rect.right() - r_max - 1.0).floor().max(0.0) as u32).clamp(cx0, x1);
        let is_vertical: bool = dir_x.abs() < 1e-5;
        let dt_dx: f32 = inv_w * dir_x;
        let rect_x: f32 = rect.get_x();
        let rect_y: f32 = rect.get_y();
        let mut shaded: usize = 0;
        if is_vertical {
            for pos_y in y0..iy0 {
                let py: f32 = (pos_y as f32) + 0.5 - cy;
                let ny: f32 = ((pos_y as f32) + 0.5 - rect_y) * inv_h;
                let blend_factor: f32 = ((ny - 0.5) * dir_y + 0.5).clamp(0.0, 1.0);
                let sample: Color = start_c.lerp(end_c, blend_factor);
                let dist_y: f32 = py.abs() - half_h;
                let mid_cov: f32 = if dist_y > 0.85 {
                    0.0
                } else if dist_y < -0.85 {
                    1.0
                } else {
                    sdf_coverage(dist_y, aa)
                };
                if cx0 < cx1 && mid_cov > 0.0 {
                    shaded +=
                        Self::fill_vertical_gradient_span(band, (cx0, cx1, pos_y), sample, mid_cov);
                }
                if (x0 < cx0 || cx1 < x1)
                    && let Some(row) = band.row_slice_mut(pos_y)
                {
                    let y_term: f32 = ((pos_y as f32) + 0.5) * 0.005_837_15;
                    for pos_x in x0..cx0 {
                        let px: f32 = (pos_x as f32) + 0.5 - cx;
                        let cov: f32 =
                            gradient_rounded_pixel_coverage((px, py, half_w, half_h), radius, aa);
                        if cov > 0.0 {
                            blend_gradient_row_pixel(row, pos_x, y_term, sample, cov);
                            shaded += 1;
                        }
                    }
                    for coord_x in cx1..x1 {
                        let px: f32 = (coord_x as f32) + 0.5 - cx;
                        let cov: f32 =
                            gradient_rounded_pixel_coverage((px, py, half_w, half_h), radius, aa);
                        if cov > 0.0 {
                            blend_gradient_row_pixel(row, coord_x, y_term, sample, cov);
                            shaded += 1;
                        }
                    }
                }
            }
            for coord_y in iy0..iy1 {
                let ny: f32 = ((coord_y as f32) + 0.5 - rect_y) * inv_h;
                let time_step: f32 = ((ny - 0.5) * dir_y + 0.5).clamp(0.0, 1.0);
                let sample: Color = start_c.lerp(end_c, time_step);
                if ix0 < ix1 {
                    shaded +=
                        Self::fill_vertical_gradient_span(band, (ix0, ix1, coord_y), sample, 1.0);
                }
                if (x0 < ix0 || ix1 < x1)
                    && let Some(row) = band.row_slice_mut(coord_y)
                {
                    let y_term: f32 = ((coord_y as f32) + 0.5) * 0.005_837_15;
                    for sample_x in x0..ix0 {
                        let dist: f32 = ((sample_x as f32) + 0.5 - cx).abs() - half_w;
                        if dist <= 0.85 {
                            let cov: f32 = if dist < -0.85 {
                                1.0
                            } else {
                                sdf_coverage(dist, aa)
                            };
                            if cov > 0.0 {
                                blend_gradient_row_pixel(row, sample_x, y_term, sample, cov);
                                shaded += 1;
                            }
                        }
                    }
                    for value_x in ix1..x1 {
                        let dist: f32 = ((value_x as f32) + 0.5 - cx).abs() - half_w;
                        if dist <= 0.85 {
                            let cov: f32 = if dist < -0.85 {
                                1.0
                            } else {
                                sdf_coverage(dist, aa)
                            };
                            if cov > 0.0 {
                                blend_gradient_row_pixel(row, value_x, y_term, sample, cov);
                                shaded += 1;
                            }
                        }
                    }
                }
            }
            for sample_y in iy1..y1 {
                let py: f32 = (sample_y as f32) + 0.5 - cy;
                let ny: f32 = ((sample_y as f32) + 0.5 - rect_y) * inv_h;
                let token_val: f32 = ((ny - 0.5) * dir_y + 0.5).clamp(0.0, 1.0);
                let sample: Color = start_c.lerp(end_c, token_val);
                let dist_y: f32 = py.abs() - half_h;
                let mid_cov: f32 = if dist_y > 0.85 {
                    0.0
                } else if dist_y < -0.85 {
                    1.0
                } else {
                    sdf_coverage(dist_y, aa)
                };
                if cx0 < cx1 && mid_cov > 0.0 {
                    shaded += Self::fill_vertical_gradient_span(
                        band,
                        (cx0, cx1, sample_y),
                        sample,
                        mid_cov,
                    );
                }
                if (x0 < cx0 || cx1 < x1)
                    && let Some(row) = band.row_slice_mut(sample_y)
                {
                    let y_term: f32 = ((sample_y as f32) + 0.5) * 0.005_837_15;
                    for pos_x_primary in x0..cx0 {
                        let px: f32 = (pos_x_primary as f32) + 0.5 - cx;
                        let cov: f32 =
                            gradient_rounded_pixel_coverage((px, py, half_w, half_h), radius, aa);
                        if cov > 0.0 {
                            blend_gradient_row_pixel(row, pos_x_primary, y_term, sample, cov);
                            shaded += 1;
                        }
                    }
                    for pos_x_secondary in cx1..x1 {
                        let px: f32 = (pos_x_secondary as f32) + 0.5 - cx;
                        let cov: f32 =
                            gradient_rounded_pixel_coverage((px, py, half_w, half_h), radius, aa);
                        if cov > 0.0 {
                            blend_gradient_row_pixel(row, pos_x_secondary, y_term, sample, cov);
                            shaded += 1;
                        }
                    }
                }
            }
            return shaded;
        }
        for value_y in y0..iy0 {
            let Some(row) = band.row_slice_mut(value_y) else {
                continue;
            };
            let py: f32 = (value_y as f32) + 0.5 - cy;
            let ny: f32 = ((value_y as f32) + 0.5 - rect_y) * inv_h;
            let y_bias: f32 = (ny - 0.5) * dir_y + 0.5;
            let y_term: f32 = ((value_y as f32) + 0.5) * 0.005_837_15;
            let dist_y: f32 = py.abs() - half_h;
            let mid_cov: f32 = if dist_y > 0.85 {
                0.0
            } else if dist_y < -0.85 {
                1.0
            } else {
                sdf_coverage(dist_y, aa)
            };
            if cx0 < cx1 && mid_cov > 0.0 {
                let t_start: f32 = (((cx0 as f32) + 0.5 - rect_x) * inv_w - 0.5) * dir_x + y_bias;
                shaded += Self::fill_angled_gradient_span(
                    row,
                    (cx0, cx1, y_term),
                    (t_start, dt_dx, mid_cov),
                    (start_c, end_c),
                );
            }
            for pos_x_next in x0..cx0 {
                let px: f32 = (pos_x_next as f32) + 0.5 - cx;
                let cov: f32 =
                    gradient_rounded_pixel_coverage((px, py, half_w, half_h), radius, aa);
                if cov > 0.0 {
                    let nx: f32 = ((pos_x_next as f32) + 0.5 - rect_x) * inv_w;
                    let target_val: f32 = ((nx - 0.5) * dir_x + y_bias).clamp(0.0, 1.0);
                    blend_gradient_row_pixel(
                        row,
                        pos_x_next,
                        y_term,
                        start_c.lerp(end_c, target_val),
                        cov,
                    );
                    shaded += 1;
                }
            }
            for pos_x_alt in cx1..x1 {
                let px: f32 = (pos_x_alt as f32) + 0.5 - cx;
                let cov: f32 =
                    gradient_rounded_pixel_coverage((px, py, half_w, half_h), radius, aa);
                if cov > 0.0 {
                    let nx: f32 = ((pos_x_alt as f32) + 0.5 - rect_x) * inv_w;
                    let blend_factor_primary: f32 = ((nx - 0.5) * dir_x + y_bias).clamp(0.0, 1.0);
                    blend_gradient_row_pixel(
                        row,
                        pos_x_alt,
                        y_term,
                        start_c.lerp(end_c, blend_factor_primary),
                        cov,
                    );
                    shaded += 1;
                }
            }
        }
        for pos_y_primary in iy0..iy1 {
            let Some(row) = band.row_slice_mut(pos_y_primary) else {
                continue;
            };
            let ny: f32 = ((pos_y_primary as f32) + 0.5 - rect_y) * inv_h;
            let y_bias: f32 = (ny - 0.5) * dir_y + 0.5;
            let y_term: f32 = ((pos_y_primary as f32) + 0.5) * 0.005_837_15;
            if ix0 < ix1 {
                let t_start: f32 = (((ix0 as f32) + 0.5 - rect_x) * inv_w - 0.5) * dir_x + y_bias;
                shaded += Self::fill_angled_gradient_span(
                    row,
                    (ix0, ix1, y_term),
                    (t_start, dt_dx, 1.0),
                    (start_c, end_c),
                );
            }
            for pos_x_inner in x0..ix0 {
                let dist: f32 = ((pos_x_inner as f32) + 0.5 - cx).abs() - half_w;
                if dist <= 0.85 {
                    let cov: f32 = if dist < -0.85 {
                        1.0
                    } else {
                        sdf_coverage(dist, aa)
                    };
                    if cov > 0.0 {
                        let nx: f32 = ((pos_x_inner as f32) + 0.5 - rect_x) * inv_w;
                        let blend_factor_secondary: f32 =
                            ((nx - 0.5) * dir_x + y_bias).clamp(0.0, 1.0);
                        blend_gradient_row_pixel(
                            row,
                            pos_x_inner,
                            y_term,
                            start_c.lerp(end_c, blend_factor_secondary),
                            cov,
                        );
                        shaded += 1;
                    }
                }
            }
            for pos_x_local in ix1..x1 {
                let dist: f32 = ((pos_x_local as f32) + 0.5 - cx).abs() - half_w;
                if dist <= 0.85 {
                    let cov: f32 = if dist < -0.85 {
                        1.0
                    } else {
                        sdf_coverage(dist, aa)
                    };
                    if cov > 0.0 {
                        let nx: f32 = ((pos_x_local as f32) + 0.5 - rect_x) * inv_w;
                        let blend_factor_next: f32 = ((nx - 0.5) * dir_x + y_bias).clamp(0.0, 1.0);
                        blend_gradient_row_pixel(
                            row,
                            pos_x_local,
                            y_term,
                            start_c.lerp(end_c, blend_factor_next),
                            cov,
                        );
                        shaded += 1;
                    }
                }
            }
        }
        for pos_y_secondary in iy1..y1 {
            let Some(row) = band.row_slice_mut(pos_y_secondary) else {
                continue;
            };
            let py: f32 = (pos_y_secondary as f32) + 0.5 - cy;
            let ny: f32 = ((pos_y_secondary as f32) + 0.5 - rect_y) * inv_h;
            let y_bias: f32 = (ny - 0.5) * dir_y + 0.5;
            let y_term: f32 = ((pos_y_secondary as f32) + 0.5) * 0.005_837_15;
            let dist_y: f32 = py.abs() - half_h;
            let mid_cov: f32 = if dist_y > 0.85 {
                0.0
            } else if dist_y < -0.85 {
                1.0
            } else {
                sdf_coverage(dist_y, aa)
            };
            if cx0 < cx1 && mid_cov > 0.0 {
                let t_start: f32 = (((cx0 as f32) + 0.5 - rect_x) * inv_w - 0.5) * dir_x + y_bias;
                shaded += Self::fill_angled_gradient_span(
                    row,
                    (cx0, cx1, y_term),
                    (t_start, dt_dx, mid_cov),
                    (start_c, end_c),
                );
            }
            for pos_x_cur in x0..cx0 {
                let px: f32 = (pos_x_cur as f32) + 0.5 - cx;
                let cov: f32 =
                    gradient_rounded_pixel_coverage((px, py, half_w, half_h), radius, aa);
                if cov > 0.0 {
                    let nx: f32 = ((pos_x_cur as f32) + 0.5 - rect_x) * inv_w;
                    let blend_factor_alt: f32 = ((nx - 0.5) * dir_x + y_bias).clamp(0.0, 1.0);
                    blend_gradient_row_pixel(
                        row,
                        pos_x_cur,
                        y_term,
                        start_c.lerp(end_c, blend_factor_alt),
                        cov,
                    );
                    shaded += 1;
                }
            }
            for pos_x_slot in cx1..x1 {
                let px: f32 = (pos_x_slot as f32) + 0.5 - cx;
                let cov: f32 =
                    gradient_rounded_pixel_coverage((px, py, half_w, half_h), radius, aa);
                if cov > 0.0 {
                    let nx: f32 = ((pos_x_slot as f32) + 0.5 - rect_x) * inv_w;
                    let blend_factor_inner: f32 = ((nx - 0.5) * dir_x + y_bias).clamp(0.0, 1.0);
                    blend_gradient_row_pixel(
                        row,
                        pos_x_slot,
                        y_term,
                        start_c.lerp(end_c, blend_factor_inner),
                        cov,
                    );
                    shaded += 1;
                }
            }
        }
        shaded
    }

    /// Computes the horizontal opaque-interior skip interval `[cut_x0, cut_x1)` for shadow row `y`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Global physical Y row.
    /// - `(Rect, Rect)` - Opaque cutout cross `(horizontal_bar, vertical_bar)`.
    /// - `u32` - Clamped row start X.
    /// - `u32` - Clamped row end X.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Opaque X span safely skippable on row `y`.
    #[must_use]
    fn shadow_row_cutout(pos_y: u32, cutouts: (Rect, Rect), x0: u32, x1: u32) -> (u32, u32) {
        let (cut_h, cut_v): (Rect, Rect) = cutouts;
        let yf: f32 = (pos_y as f32) + 0.5;
        if cut_h.get_width() > 0.0
            && cut_h.get_height() > 0.0
            && yf >= cut_h.get_y()
            && yf < cut_h.bottom()
        {
            let cx0: u32 = (cut_h.get_x().ceil().max(0.0) as u32).clamp(x0, x1);
            let cx1: u32 = (cut_h.right().floor().max(0.0) as u32).clamp(cx0, x1);
            return (cx0, cx1);
        }
        if cut_v.get_width() > 0.0
            && cut_v.get_height() > 0.0
            && yf >= cut_v.get_y()
            && yf < cut_v.bottom()
        {
            let cx0: u32 = (cut_v.get_x().ceil().max(0.0) as u32).clamp(x0, x1);
            let cx1: u32 = (cut_v.right().floor().max(0.0) as u32).clamp(cx0, x1);
            return (cx0, cx1);
        }
        (x1, x1)
    }

    /// Blends the constant-alpha horizontal middle span `[sx0, sx1)` on row `y` while skipping cutout `[cut0, cut1)`.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `&ShadowRenderContext` - Shared shadow geometry and color context.
    /// - `u32` - Global physical Y row coordinate.
    /// - `(u32, u32)` - Opaque cutout interval `(cut0, cut1)` on row `y`.
    /// - `f32` - Constant middle-span shadow opacity `mid_alpha`.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count across the middle span.
    #[inline(always)]
    fn raster_shadow_middle_span(
        band: &mut PixelBand<'_>,
        ctx: &ShadowRenderContext,
        pos_y: u32,
        cutout: (u32, u32),
        mid_alpha: f32,
    ) -> usize {
        if !ctx.has_mid_x || mid_alpha <= 0.0005 {
            return 0;
        }
        let (cut0, cut1): (u32, u32) = cutout;
        let sx0: u32 = ctx.lx1;
        let sx1: u32 = ctx.rx0;
        let mut shaded: usize = 0;
        if cut0 < cut1 {
            let m0_end: u32 = cut0.min(sx1);
            if sx0 < m0_end {
                band.blend_shadow_span_const_alpha(sx0, m0_end, pos_y, ctx.color, mid_alpha);
                shaded += (m0_end - sx0) as usize;
            }
            let m1_start: u32 = cut1.max(sx0);
            if m1_start < sx1 {
                band.blend_shadow_span_const_alpha(m1_start, sx1, pos_y, ctx.color, mid_alpha);
                shaded += (sx1 - m1_start) as usize;
            }
        } else {
            band.blend_shadow_span_const_alpha(sx0, sx1, pos_y, ctx.color, mid_alpha);
            shaded += (sx1 - sx0) as usize;
        }
        shaded
    }

    /// Rasterizes a single uniform-radius shadow corner row using 2x horizontal left/right symmetry.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `&ShadowRenderContext` - Shared shadow geometry and color context.
    /// - `u32` - Global physical Y row coordinate.
    /// - `(Rect, Rect)` - Opaque cutout rectangles `(cut_h, cut_v)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count on row `y`.
    fn raster_shadow_corner_row_symmetric(
        band: &mut PixelBand<'_>,
        ctx: &ShadowRenderContext,
        pos_y: u32,
        cutouts: (Rect, Rect),
    ) -> usize {
        let py: f32 = (pos_y as f32) + 0.5 - ctx.cy;
        let py_abs: f32 = py.abs();
        let (cut0, cut1): (u32, u32) = Self::shadow_row_cutout(pos_y, cutouts, ctx.x0, ctx.x1);
        let mut shaded: usize = 0;
        if ctx.has_mid_x {
            let dist_y: f32 = py_abs - ctx.half_h;
            let mid_alpha: f32 = if dist_y < ctx.cutoff {
                ctx.base_alpha * fast_gaussian_shadow_falloff(dist_y, ctx.inv_sigma)
            } else {
                0.0
            };
            shaded += Self::raster_shadow_middle_span(band, ctx, pos_y, (cut0, cut1), mid_alpha);
        }
        let (la0, la1): (u32, u32) = active_span_bounds(ctx.x0, ctx.lx1, cut0, cut1);
        let (ra0, ra1): (u32, u32) = active_span_bounds(ctx.rx0, ctx.x1, cut0, cut1);
        let mut u0: i32 = i32::MAX;
        let mut u1: i32 = i32::MIN;
        if la0 < la1 {
            u0 = u0.min(la0 as i32);
            u1 = u1.max(la1 as i32);
        }
        if ra0 < ra1 {
            u0 = u0.min(ctx.mirror_x_sum - (ra1 as i32) + 1);
            u1 = u1.max(ctx.mirror_x_sum - (ra0 as i32) + 1);
        }
        if u0 >= u1 {
            return shaded;
        }
        let qy: f32 = py_abs - ctx.half_h + ctx.uniform_r;
        let qy_pos: f32 = qy.max(0.0);
        let qy_pos_sq: f32 = qy_pos * qy_pos;
        if qy > 0.0 {
            if qy_pos_sq >= ctx.cutoff_r_safe_sq {
                return shaded;
            }
            let max_qx: f32 = (ctx.cutoff_r_safe_sq - qy_pos_sq).sqrt();
            let max_px_abs: f32 = ctx.half_w - ctx.uniform_r + max_qx + 0.5;
            let tight_u0: i32 = (ctx.cx - max_px_abs - 0.5).floor() as i32;
            u0 = u0.max(tight_u0);
            if u0 >= u1 {
                return shaded;
            }
        }
        let Some(row) = band.row_slice_mut(pos_y) else {
            return shaded;
        };
        let sdf_geom: (f32, f32, f32, f32) =
            (ctx.half_w, ctx.uniform_r, ctx.cutoff, ctx.cutoff_r_safe_sq);
        let y_term: f32 = (pos_y as f32) * 0.005_837_15;
        let x0_i: i32 = ctx.x0 as i32;
        let lx1_i: i32 = ctx.lx1 as i32;
        let rx0_i: i32 = ctx.rx0 as i32;
        let x1_i: i32 = ctx.x1 as i32;
        let cut0_i: i32 = cut0 as i32;
        let cut1_i: i32 = cut1 as i32;
        for xl_i in u0..u1 {
            let xr_i: i32 = ctx.mirror_x_sum - xl_i;
            let do_l: bool = xl_i >= x0_i && xl_i < lx1_i && (xl_i < cut0_i || xl_i >= cut1_i);
            let do_r: bool = xr_i >= rx0_i && xr_i < x1_i && (xr_i < cut0_i || xr_i >= cut1_i);
            if !do_l && !do_r {
                continue;
            }
            let px_abs: f32 = ((xl_i as f32) + 0.5 - ctx.cx).abs();
            let dist: f32 = shadow_corner_dist_fast(px_abs, qy, qy_pos_sq, sdf_geom);
            if dist >= ctx.cutoff {
                continue;
            }
            let alpha_f: f32 = ctx.base_alpha * fast_gaussian_shadow_falloff(dist, ctx.inv_sigma);
            if alpha_f <= 0.0005 {
                continue;
            }
            let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
            if alpha_val >= 0.9995 {
                if do_l {
                    let off: usize = (xl_i as usize) * 4;
                    row[off] = ctx.color_rgb[0];
                    row[off + 1] = ctx.color_rgb[1];
                    row[off + 2] = ctx.color_rgb[2];
                    row[off + 3] = 255;
                    shaded += 1;
                }
                if do_r {
                    let off: usize = (xr_i as usize) * 4;
                    row[off] = ctx.color_rgb[0];
                    row[off + 1] = ctx.color_rgb[1];
                    row[off + 2] = ctx.color_rgb[2];
                    row[off + 3] = 255;
                    shaded += 1;
                }
            } else {
                let inv_a: f32 = 1.0 - alpha_val;
                let sa_u32: u32 = (alpha_val * 255.0) as u32;
                let params: ShadowStripParams = ShadowStripParams {
                    sr_a: ctx.lin_rgb[0] * alpha_val,
                    sg_a: ctx.lin_rgb[1] * alpha_val,
                    sb_a: ctx.lin_rgb[2] * alpha_val,
                    inv_a,
                    sa_u32,
                    inv_a_u32: 255 - sa_u32,
                };
                let mut cache: ShadowPixelCache = ShadowPixelCache::default();
                if do_l {
                    blend_shadow_mirrored_pixel(row, xl_i as u32, y_term, params, &mut cache);
                    shaded += 1;
                }
                if do_r {
                    blend_shadow_mirrored_pixel(row, xr_i as u32, y_term, params, &mut cache);
                    shaded += 1;
                }
            }
        }
        shaded
    }

    /// Rasterizes a vertically mirrored pair of uniform-radius shadow corner rows (`y_t < y_b`) with 4-quadrant SDF and LUT reuse.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `&ShadowRenderContext` - Shared shadow geometry and color context.
    /// - `u32` - Upper global physical Y row coordinate (`y_t < y_b`).
    /// - `u32` - Lower mirrored global physical Y row coordinate (`y_b > y_t`).
    /// - `(Rect, Rect)` - Opaque cutout rectangles `(cut_h, cut_v)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixel count across both rows `y_t` and `y_b`.
    fn raster_shadow_corner_pair_symmetric(
        band: &mut PixelBand<'_>,
        ctx: &ShadowRenderContext,
        y_t: u32,
        y_b: u32,
        cutouts: (Rect, Rect),
    ) -> usize {
        let py: f32 = (y_t as f32) + 0.5 - ctx.cy;
        let py_abs: f32 = py.abs();
        let (cut0_t, cut1_t): (u32, u32) = Self::shadow_row_cutout(y_t, cutouts, ctx.x0, ctx.x1);
        let (cut0_b, cut1_b): (u32, u32) = Self::shadow_row_cutout(y_b, cutouts, ctx.x0, ctx.x1);
        let mut shaded: usize = 0;
        if ctx.has_mid_x {
            let dist_y: f32 = py_abs - ctx.half_h;
            let mid_alpha: f32 = if dist_y < ctx.cutoff {
                ctx.base_alpha * fast_gaussian_shadow_falloff(dist_y, ctx.inv_sigma)
            } else {
                0.0
            };
            if mid_alpha > 0.0005 {
                shaded +=
                    Self::raster_shadow_middle_span(band, ctx, y_t, (cut0_t, cut1_t), mid_alpha);
                shaded +=
                    Self::raster_shadow_middle_span(band, ctx, y_b, (cut0_b, cut1_b), mid_alpha);
            }
        }
        let (lat0, lat1): (u32, u32) = active_span_bounds(ctx.x0, ctx.lx1, cut0_t, cut1_t);
        let (rat0, rat1): (u32, u32) = active_span_bounds(ctx.rx0, ctx.x1, cut0_t, cut1_t);
        let (lab0, lab1): (u32, u32) = active_span_bounds(ctx.x0, ctx.lx1, cut0_b, cut1_b);
        let (rab0, rab1): (u32, u32) = active_span_bounds(ctx.rx0, ctx.x1, cut0_b, cut1_b);
        let mut u0: i32 = i32::MAX;
        let mut u1: i32 = i32::MIN;
        if lat0 < lat1 {
            u0 = u0.min(lat0 as i32);
            u1 = u1.max(lat1 as i32);
        }
        if rat0 < rat1 {
            u0 = u0.min(ctx.mirror_x_sum - (rat1 as i32) + 1);
            u1 = u1.max(ctx.mirror_x_sum - (rat0 as i32) + 1);
        }
        if lab0 < lab1 {
            u0 = u0.min(lab0 as i32);
            u1 = u1.max(lab1 as i32);
        }
        if rab0 < rab1 {
            u0 = u0.min(ctx.mirror_x_sum - (rab1 as i32) + 1);
            u1 = u1.max(ctx.mirror_x_sum - (rab0 as i32) + 1);
        }
        if u0 >= u1 {
            return shaded;
        }
        let qy: f32 = py_abs - ctx.half_h + ctx.uniform_r;
        let qy_pos: f32 = qy.max(0.0);
        let qy_pos_sq: f32 = qy_pos * qy_pos;
        if qy > 0.0 {
            if qy_pos_sq >= ctx.cutoff_r_safe_sq {
                return shaded;
            }
            let max_qx: f32 = (ctx.cutoff_r_safe_sq - qy_pos_sq).sqrt();
            let max_px_abs: f32 = ctx.half_w - ctx.uniform_r + max_qx + 0.5;
            let tight_u0: i32 = (ctx.cx - max_px_abs - 0.5).floor() as i32;
            u0 = u0.max(tight_u0);
            if u0 >= u1 {
                return shaded;
            }
        }
        let Some((row_t, row_b)) = band.two_row_slices_mut(y_t, y_b) else {
            return shaded;
        };
        let sdf_geom: (f32, f32, f32, f32) =
            (ctx.half_w, ctx.uniform_r, ctx.cutoff, ctx.cutoff_r_safe_sq);
        let y_term_t: f32 = (y_t as f32) * 0.005_837_15;
        let y_term_b: f32 = (y_b as f32) * 0.005_837_15;
        let x0_i: i32 = ctx.x0 as i32;
        let lx1_i: i32 = ctx.lx1 as i32;
        let rx0_i: i32 = ctx.rx0 as i32;
        let x1_i: i32 = ctx.x1 as i32;
        let cut0_ti: i32 = cut0_t as i32;
        let cut1_ti: i32 = cut1_t as i32;
        let cut0_bi: i32 = cut0_b as i32;
        let cut1_bi: i32 = cut1_b as i32;
        for xl_i in u0..u1 {
            let xr_i: i32 = ctx.mirror_x_sum - xl_i;
            let in_l: bool = xl_i >= x0_i && xl_i < lx1_i;
            let in_r: bool = xr_i >= rx0_i && xr_i < x1_i;
            let do_lt: bool = in_l && (xl_i < cut0_ti || xl_i >= cut1_ti);
            let do_rt: bool = in_r && (xr_i < cut0_ti || xr_i >= cut1_ti);
            let do_lb: bool = in_l && (xl_i < cut0_bi || xl_i >= cut1_bi);
            let do_rb: bool = in_r && (xr_i < cut0_bi || xr_i >= cut1_bi);
            if !do_lt && !do_rt && !do_lb && !do_rb {
                continue;
            }
            let px_abs: f32 = ((xl_i as f32) + 0.5 - ctx.cx).abs();
            let dist: f32 = shadow_corner_dist_fast(px_abs, qy, qy_pos_sq, sdf_geom);
            if dist >= ctx.cutoff {
                continue;
            }
            let alpha_f: f32 = ctx.base_alpha * fast_gaussian_shadow_falloff(dist, ctx.inv_sigma);
            if alpha_f <= 0.0005 {
                continue;
            }
            let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
            if alpha_val >= 0.9995 {
                if do_lt {
                    let off: usize = (xl_i as usize) * 4;
                    row_t[off] = ctx.color_rgb[0];
                    row_t[off + 1] = ctx.color_rgb[1];
                    row_t[off + 2] = ctx.color_rgb[2];
                    row_t[off + 3] = 255;
                    shaded += 1;
                }
                if do_rt {
                    let off: usize = (xr_i as usize) * 4;
                    row_t[off] = ctx.color_rgb[0];
                    row_t[off + 1] = ctx.color_rgb[1];
                    row_t[off + 2] = ctx.color_rgb[2];
                    row_t[off + 3] = 255;
                    shaded += 1;
                }
                if do_lb {
                    let off: usize = (xl_i as usize) * 4;
                    row_b[off] = ctx.color_rgb[0];
                    row_b[off + 1] = ctx.color_rgb[1];
                    row_b[off + 2] = ctx.color_rgb[2];
                    row_b[off + 3] = 255;
                    shaded += 1;
                }
                if do_rb {
                    let off: usize = (xr_i as usize) * 4;
                    row_b[off] = ctx.color_rgb[0];
                    row_b[off + 1] = ctx.color_rgb[1];
                    row_b[off + 2] = ctx.color_rgb[2];
                    row_b[off + 3] = 255;
                    shaded += 1;
                }
            } else {
                let inv_a: f32 = 1.0 - alpha_val;
                let sa_u32: u32 = (alpha_val * 255.0) as u32;
                let params: ShadowStripParams = ShadowStripParams {
                    sr_a: ctx.lin_rgb[0] * alpha_val,
                    sg_a: ctx.lin_rgb[1] * alpha_val,
                    sb_a: ctx.lin_rgb[2] * alpha_val,
                    inv_a,
                    sa_u32,
                    inv_a_u32: 255 - sa_u32,
                };
                let mut cache: ShadowPixelCache = ShadowPixelCache::default();
                if do_lt {
                    blend_shadow_mirrored_pixel(row_t, xl_i as u32, y_term_t, params, &mut cache);
                    shaded += 1;
                }
                if do_rt {
                    blend_shadow_mirrored_pixel(row_t, xr_i as u32, y_term_t, params, &mut cache);
                    shaded += 1;
                }
                if do_lb {
                    blend_shadow_mirrored_pixel(row_b, xl_i as u32, y_term_b, params, &mut cache);
                    shaded += 1;
                }
                if do_rb {
                    blend_shadow_mirrored_pixel(row_b, xr_i as u32, y_term_b, params, &mut cache);
                    shaded += 1;
                }
            }
        }
        shaded
    }

    /// Rasterizes a general (asymmetric-radius or unaligned-center) shadow corner row directly into `row_slice_mut`.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `&ShadowRenderContext` - Shared shadow geometry and color context.
    /// - `CornerRadius` - Per-quadrant physical corner radii.
    /// - `u32` - Global physical Y row coordinate.
    /// - `(Rect, Rect)` - Opaque cutout rectangles `(cut_h, cut_v)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count on row `y`.
    fn raster_shadow_corner_row_general(
        band: &mut PixelBand<'_>,
        ctx: &ShadowRenderContext,
        radius: CornerRadius,
        pos_y: u32,
        cutouts: (Rect, Rect),
    ) -> usize {
        let py: f32 = (pos_y as f32) + 0.5 - ctx.cy;
        let py_abs: f32 = py.abs();
        let (cut0, cut1): (u32, u32) = Self::shadow_row_cutout(pos_y, cutouts, ctx.x0, ctx.x1);
        let spans: [(u32, u32); 2] = if cut0 < cut1 {
            [(ctx.x0, cut0), (cut1, ctx.x1)]
        } else {
            [(ctx.x0, ctx.x1), (ctx.x1, ctx.x1)]
        };
        let mut shaded: usize = 0;
        if ctx.has_mid_x {
            let dist_y: f32 = py_abs - ctx.half_h;
            let mid_alpha: f32 = if dist_y < ctx.cutoff {
                ctx.base_alpha * fast_gaussian_shadow_falloff(dist_y, ctx.inv_sigma)
            } else {
                0.0
            };
            shaded += Self::raster_shadow_middle_span(band, ctx, pos_y, (cut0, cut1), mid_alpha);
        }
        let Some(row) = band.row_slice_mut(pos_y) else {
            return shaded;
        };
        let y_term: f32 = (pos_y as f32) * 0.005_837_15;
        let r_l: f32 = (if py < 0.0 {
            radius.get_top_left()
        } else {
            radius.get_bottom_left()
        })
        .min(ctx.half_w)
        .min(ctx.half_h)
        .max(0.0);
        let r_r: f32 = (if py < 0.0 {
            radius.get_top_right()
        } else {
            radius.get_bottom_right()
        })
        .min(ctx.half_w)
        .min(ctx.half_h)
        .max(0.0);
        let qy_l: f32 = py_abs - ctx.half_h + r_l;
        let qy_l_pos: f32 = qy_l.max(0.0);
        let qy_l_sq: f32 = qy_l_pos * qy_l_pos;
        let cut_l_r: f32 = ctx.cutoff + r_l + 1e-3;
        let geom_l: (f32, f32, f32, f32) = (ctx.half_w, r_l, ctx.cutoff, cut_l_r * cut_l_r);
        let qy_r: f32 = py_abs - ctx.half_h + r_r;
        let qy_r_pos: f32 = qy_r.max(0.0);
        let qy_r_sq: f32 = qy_r_pos * qy_r_pos;
        let cut_r_r: f32 = ctx.cutoff + r_r + 1e-3;
        let geom_r: (f32, f32, f32, f32) = (ctx.half_w, r_r, ctx.cutoff, cut_r_r * cut_r_r);
        for (rx0, rx1) in spans.into_iter() {
            if rx0 >= rx1 {
                continue;
            }
            if ctx.has_mid_x {
                let l_end: u32 = rx1.min(ctx.lx1);
                for pos_x in rx0..l_end {
                    let px: f32 = (pos_x as f32) + 0.5 - ctx.cx;
                    let dist: f32 = if px < 0.0 {
                        shadow_corner_dist_fast(px.abs(), qy_l, qy_l_sq, geom_l)
                    } else {
                        shadow_corner_dist_fast(px.abs(), qy_r, qy_r_sq, geom_r)
                    };
                    if dist < ctx.cutoff {
                        let alpha_f: f32 =
                            ctx.base_alpha * fast_gaussian_shadow_falloff(dist, ctx.inv_sigma);
                        if alpha_f > 0.0005 {
                            blend_shadow_row_pixel(
                                row,
                                pos_x,
                                y_term,
                                ctx.color_rgb,
                                ctx.lin_rgb,
                                alpha_f,
                            );
                            shaded += 1;
                        }
                    }
                }
                let r_start: u32 = rx0.max(ctx.rx0);
                for coord_x in r_start..rx1 {
                    let px: f32 = (coord_x as f32) + 0.5 - ctx.cx;
                    let dist: f32 = if px < 0.0 {
                        shadow_corner_dist_fast(px.abs(), qy_l, qy_l_sq, geom_l)
                    } else {
                        shadow_corner_dist_fast(px.abs(), qy_r, qy_r_sq, geom_r)
                    };
                    if dist < ctx.cutoff {
                        let alpha_f: f32 =
                            ctx.base_alpha * fast_gaussian_shadow_falloff(dist, ctx.inv_sigma);
                        if alpha_f > 0.0005 {
                            blend_shadow_row_pixel(
                                row,
                                coord_x,
                                y_term,
                                ctx.color_rgb,
                                ctx.lin_rgb,
                                alpha_f,
                            );
                            shaded += 1;
                        }
                    }
                }
            } else {
                for sample_x in rx0..rx1 {
                    let px: f32 = (sample_x as f32) + 0.5 - ctx.cx;
                    let dist: f32 = if px < 0.0 {
                        shadow_corner_dist_fast(px.abs(), qy_l, qy_l_sq, geom_l)
                    } else {
                        shadow_corner_dist_fast(px.abs(), qy_r, qy_r_sq, geom_r)
                    };
                    if dist >= ctx.cutoff {
                        continue;
                    }
                    let alpha_f: f32 =
                        ctx.base_alpha * fast_gaussian_shadow_falloff(dist, ctx.inv_sigma);
                    if alpha_f > 0.0005 {
                        blend_shadow_row_pixel(
                            row,
                            sample_x,
                            y_term,
                            ctx.color_rgb,
                            ctx.lin_rgb,
                            alpha_f,
                        );
                        shaded += 1;
                    }
                }
            }
        }
        shaded
    }

    /// Rasterizes the vertical left/right shadow side strips across `sy0..sy1` using a precomputed 1D falloff LUT.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `&ShadowRenderContext` - Shared shadow geometry and color context.
    /// - `(u32, u32)` - Vertical interior row interval `(sy0, sy1)`.
    /// - `(Rect, Rect)` - Opaque cutout rectangles `(cut_h, cut_v)`.
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixel count across `sy0..sy1`.
    fn raster_shadow_vertical_strips(
        band: &mut PixelBand<'_>,
        ctx: &ShadowRenderContext,
        y_span: (u32, u32),
        cutouts: (Rect, Rect),
    ) -> usize {
        let (sy0, sy1): (u32, u32) = y_span;
        if sy0 >= sy1 {
            return 0;
        }
        let (cut_h, _): (Rect, Rect) = cutouts;
        let sy0_f: f32 = (sy0 as f32) + 0.5;
        let sy1_last_f: f32 = ((sy1 - 1) as f32) + 0.5;
        let const_cut: Option<(u32, u32)> = if cut_h.get_width() > 0.0
            && cut_h.get_height() > 0.0
            && sy0_f >= cut_h.get_y()
            && sy1_last_f < cut_h.bottom()
        {
            let cx0: u32 = (cut_h.get_x().ceil().max(0.0) as u32).clamp(ctx.x0, ctx.x1);
            let cx1: u32 = (cut_h.right().floor().max(0.0) as u32).clamp(cx0, ctx.x1);
            Some((cx0, cx1))
        } else {
            None
        };
        let (l_build0, l_build1): (u32, u32) = if let Some((c0, c1)) = const_cut {
            active_span_bounds(ctx.x0, ctx.lx1, c0, c1)
        } else {
            (ctx.x0, ctx.lx1)
        };
        let (r_build0, r_build1): (u32, u32) = if let Some((c0, c1)) = const_cut {
            active_span_bounds(ctx.rx0, ctx.x1, c0, c1)
        } else {
            (ctx.rx0, ctx.x1)
        };
        let mut shaded: usize = 0;
        let ran_tls: bool = BAND_SHADOW_SCRATCH
            .try_with(|cell: &RefCell<BandShadowScratch>| {
                if let Ok(mut scratch) = cell.try_borrow_mut() {
                    let BandShadowScratch {
                        left_hot,
                        left_params,
                        right_hot,
                        right_params,
                    } = &mut *scratch;
                    let (l_act0, l_act1): (u32, u32) = build_shadow_vertical_strip(
                        (l_build0, l_build1),
                        ctx,
                        left_hot,
                        left_params,
                    );
                    let (r_act0, r_act1): (u32, u32) = build_shadow_vertical_strip(
                        (r_build0, r_build1),
                        ctx,
                        right_hot,
                        right_params,
                    );
                    if l_act0 >= l_act1 && r_act0 >= r_act1 {
                        return;
                    }
                    let l_hot_s: &mut [ShadowStripHot] = left_hot.as_mut_slice();
                    let l_par_s: &[ShadowStripParams] = left_params.as_slice();
                    let r_hot_s: &mut [ShadowStripHot] = right_hot.as_mut_slice();
                    let r_par_s: &[ShadowStripParams] = right_params.as_slice();
                    for pos_y in sy0..sy1 {
                        let Some(row) = band.row_slice_mut(pos_y) else {
                            continue;
                        };
                        let y_term: f32 = ((pos_y as f32) + 0.5) * 0.005_837_15;
                        let (cut0, cut1): (u32, u32) = const_cut.unwrap_or_else(|| {
                            Self::shadow_row_cutout(pos_y, cutouts, ctx.x0, ctx.x1)
                        });
                        if l_act0 < l_act1 {
                            if cut0 < cut1 {
                                let a_end: u32 = cut0.min(l_act1);
                                if l_act0 < a_end {
                                    shaded += apply_shadow_strip_span(
                                        row,
                                        (l_act0, a_end, l_act0),
                                        y_term,
                                        ctx.color_rgb,
                                        l_hot_s,
                                        l_par_s,
                                    );
                                }
                                let b_start: u32 = cut1.max(l_act0);
                                if b_start < l_act1 {
                                    shaded += apply_shadow_strip_span(
                                        row,
                                        (b_start, l_act1, l_act0),
                                        y_term,
                                        ctx.color_rgb,
                                        l_hot_s,
                                        l_par_s,
                                    );
                                }
                            } else {
                                shaded += apply_shadow_strip_span(
                                    row,
                                    (l_act0, l_act1, l_act0),
                                    y_term,
                                    ctx.color_rgb,
                                    l_hot_s,
                                    l_par_s,
                                );
                            }
                        }
                        if r_act0 < r_act1 {
                            if cut0 < cut1 {
                                let a_end: u32 = cut0.min(r_act1);
                                if r_act0 < a_end {
                                    shaded += apply_shadow_strip_span(
                                        row,
                                        (r_act0, a_end, r_act0),
                                        y_term,
                                        ctx.color_rgb,
                                        r_hot_s,
                                        r_par_s,
                                    );
                                }
                                let b_start: u32 = cut1.max(r_act0);
                                if b_start < r_act1 {
                                    shaded += apply_shadow_strip_span(
                                        row,
                                        (b_start, r_act1, r_act0),
                                        y_term,
                                        ctx.color_rgb,
                                        r_hot_s,
                                        r_par_s,
                                    );
                                }
                            } else {
                                shaded += apply_shadow_strip_span(
                                    row,
                                    (r_act0, r_act1, r_act0),
                                    y_term,
                                    ctx.color_rgb,
                                    r_hot_s,
                                    r_par_s,
                                );
                            }
                        }
                    }
                }
            })
            .is_ok();
        if !ran_tls {
            for coord_y in sy0..sy1 {
                let Some(row) = band.row_slice_mut(coord_y) else {
                    continue;
                };
                let y_term: f32 = (coord_y as f32) * 0.005_837_15;
                let (cut0, cut1): (u32, u32) = const_cut
                    .unwrap_or_else(|| Self::shadow_row_cutout(coord_y, cutouts, ctx.x0, ctx.x1));
                let spans: [(u32, u32); 2] = if cut0 < cut1 {
                    [(ctx.x0, cut0), (cut1, ctx.x1)]
                } else {
                    [(ctx.x0, ctx.x1), (ctx.x1, ctx.x1)]
                };
                for (rx0, rx1) in spans.into_iter() {
                    let left_end: u32 = rx1.min(ctx.lx1);
                    for pos_x in rx0..left_end {
                        let dist: f32 = ((pos_x as f32) + 0.5 - ctx.cx).abs() - ctx.half_w;
                        if dist < ctx.cutoff {
                            let alpha_f: f32 =
                                ctx.base_alpha * fast_gaussian_shadow_falloff(dist, ctx.inv_sigma);
                            if alpha_f > 0.0005 {
                                blend_shadow_row_pixel(
                                    row,
                                    pos_x,
                                    y_term,
                                    ctx.color_rgb,
                                    ctx.lin_rgb,
                                    alpha_f,
                                );
                                shaded += 1;
                            }
                        }
                    }
                    let right_start: u32 = rx0.max(ctx.rx0);
                    for coord_x in right_start..rx1 {
                        let dist: f32 = ((coord_x as f32) + 0.5 - ctx.cx).abs() - ctx.half_w;
                        if dist < ctx.cutoff {
                            let alpha_f: f32 =
                                ctx.base_alpha * fast_gaussian_shadow_falloff(dist, ctx.inv_sigma);
                            if alpha_f > 0.0005 {
                                blend_shadow_row_pixel(
                                    row,
                                    coord_x,
                                    y_term,
                                    ctx.color_rgb,
                                    ctx.lin_rgb,
                                    alpha_f,
                                );
                                shaded += 1;
                            }
                        }
                    }
                }
            }
        }
        shaded
    }

    /// Rasterizes a lossless 2D analytical Gaussian `erfc` LUT drop shadow skipping strictly-opaque card interiors.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `(Rect, Rect, Rect)` - Tuple `(shadow_rect, caster_rect, clip)` in physical pixels.
    /// - `CornerRadius` - Per-quadrant physical corner radii.
    /// - `f32` - Gaussian standard deviation `sigma` in physical pixels.
    /// - `Color` - Shadow tint color.
    /// - `(Rect, Rect)` - Strictly-opaque interior cutout rectangles from immediately following opaque card.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_shadow(
        band: &mut PixelBand<'_>,
        rects: (Rect, Rect, Rect),
        radius: CornerRadius,
        sigma: f32,
        color: Color,
        cutouts: (Rect, Rect),
    ) -> usize {
        let (shadow_rect, caster_rect, clip): (Rect, Rect, Rect) = rects;
        if color.get_alpha() == 0 {
            return 0;
        }
        let base_alpha: f32 = (color.get_alpha() as f32) * (1.0 / 255.0);
        if base_alpha <= 0.0005 {
            return 0;
        }
        let Some(vis) = shadow_rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let half_w: f32 = (caster_rect.get_width() * 0.5).max(0.5);
        let half_h: f32 = (caster_rect.get_height() * 0.5).max(0.5);
        let cx: f32 = caster_rect.get_x() + half_w;
        let cy: f32 = caster_rect.get_y() + half_h;
        let inv_sigma: f32 = 1.0 / sigma.max(0.5);
        let cutoff: f32 = sigma * 3.0;
        let r_max: f32 = radius.max_radius();
        let inner_inset: f32 = cutoff + r_max;
        let sy0: u32 = ((caster_rect.get_y() + inner_inset).ceil().max(0.0) as u32).clamp(y0, y1);
        let sy1: u32 = ((caster_rect.bottom() - inner_inset).floor().max(0.0) as u32).clamp(y0, y1);
        let sx0: u32 = ((caster_rect.get_x() + inner_inset).ceil().max(0.0) as u32).clamp(x0, x1);
        let sx1: u32 = ((caster_rect.right() - inner_inset).floor().max(0.0) as u32).clamp(x0, x1);
        let has_mid_x: bool = sx0 < sx1;
        let has_mid_y: bool = sy0 < sy1;
        let r_tl: f32 = radius.get_top_left();
        let uniform_radius: bool = r_tl == radius.get_top_right()
            && r_tl == radius.get_bottom_right()
            && r_tl == radius.get_bottom_left();
        let two_cx_f: f32 = 2.0 * cx;
        let two_cx_i: i32 = two_cx_f.round() as i32;
        let x_symmetric: bool =
            uniform_radius && (two_cx_i as f32) == two_cx_f && two_cx_f.abs() < 16_777_216.0;
        let two_cy_f: f32 = 2.0 * cy;
        let two_cy_i: i32 = two_cy_f.round() as i32;
        let y_symmetric: bool =
            x_symmetric && (two_cy_i as f32) == two_cy_f && two_cy_f.abs() < 16_777_216.0;
        let uniform_r: f32 = r_tl.min(half_w).min(half_h).max(0.0);
        let cutoff_r_safe: f32 = cutoff + uniform_r + 1e-3;
        let (lx1, rx0): (u32, u32) = if has_mid_x {
            (sx0, sx1)
        } else if x_symmetric {
            let split_x: u32 = ((two_cx_i + 1).div_euclid(2).max(0) as u32).clamp(x0, x1);
            (split_x, split_x)
        } else {
            (x1, x1)
        };
        let color_rgb: [u8; 3] = [color.get_red(), color.get_green(), color.get_blue()];
        let lin_rgb: [f32; 3] = [
            SRGB_TO_LIN_LUT[color_rgb[0] as usize],
            SRGB_TO_LIN_LUT[color_rgb[1] as usize],
            SRGB_TO_LIN_LUT[color_rgb[2] as usize],
        ];
        let ctx: ShadowRenderContext = ShadowRenderContext {
            color,
            color_rgb,
            lin_rgb,
            cx,
            cy,
            half_w,
            half_h,
            base_alpha,
            inv_sigma,
            cutoff,
            uniform_r,
            cutoff_r_safe_sq: cutoff_r_safe * cutoff_r_safe,
            x0,
            x1,
            lx1,
            rx0,
            mirror_x_sum: two_cx_i - 1,
            has_mid_x,
        };
        let mut shaded: usize = 0;
        if x_symmetric {
            let (top_end, bot_start): (u32, u32) = if has_mid_x && has_mid_y {
                (sy0, sy1)
            } else if y_symmetric {
                let split_y: u32 = ((two_cy_i + 1).div_euclid(2).max(0) as u32).clamp(y0, y1);
                (split_y, split_y)
            } else {
                (y1, y1)
            };
            let mirror_y_sum: i32 = two_cy_i - 1;
            let mut mirrored_b0: u32 = y1;
            let mut mirrored_b1: u32 = bot_start;
            for y_t in y0..top_end {
                let y_b_i: i32 = if y_symmetric {
                    mirror_y_sum - (y_t as i32)
                } else {
                    -1
                };
                if y_b_i >= (bot_start as i32) && y_b_i < (y1 as i32) {
                    let y_b: u32 = y_b_i as u32;
                    mirrored_b0 = mirrored_b0.min(y_b);
                    mirrored_b1 = mirrored_b1.max(y_b + 1);
                    shaded +=
                        Self::raster_shadow_corner_pair_symmetric(band, &ctx, y_t, y_b, cutouts);
                } else {
                    shaded += Self::raster_shadow_corner_row_symmetric(band, &ctx, y_t, cutouts);
                }
            }
            if has_mid_x && has_mid_y {
                shaded += Self::raster_shadow_vertical_strips(band, &ctx, (sy0, sy1), cutouts);
            }
            if mirrored_b0 < mirrored_b1 {
                for y_b in bot_start..mirrored_b0 {
                    shaded += Self::raster_shadow_corner_row_symmetric(band, &ctx, y_b, cutouts);
                }
                for y_b in mirrored_b1..y1 {
                    shaded += Self::raster_shadow_corner_row_symmetric(band, &ctx, y_b, cutouts);
                }
            } else {
                for y_b in bot_start..y1 {
                    shaded += Self::raster_shadow_corner_row_symmetric(band, &ctx, y_b, cutouts);
                }
            }
        } else if has_mid_x && has_mid_y {
            for pos_y in y0..sy0 {
                shaded +=
                    Self::raster_shadow_corner_row_general(band, &ctx, radius, pos_y, cutouts);
            }
            shaded += Self::raster_shadow_vertical_strips(band, &ctx, (sy0, sy1), cutouts);
            for coord_y in sy1..y1 {
                shaded +=
                    Self::raster_shadow_corner_row_general(band, &ctx, radius, coord_y, cutouts);
            }
        } else {
            for sample_y in y0..y1 {
                shaded +=
                    Self::raster_shadow_corner_row_general(band, &ctx, radius, sample_y, cutouts);
            }
        }
        shaded
    }

    /// Rasterizes a pre-positioned glyph slice into `band` using direct slot indexing with zero HashMap lookups.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `&[PositionedGlyph]` - Pre-positioned glyph instances for this text run.
    /// - `Color` - Foreground text color.
    /// - `Rect` - Active physical clip bounds.
    /// - `&GlyphAtlas` - Read-only pre-warmed glyph atlas.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_text_run_band(
        band: &mut PixelBand<'_>,
        positioned_glyphs: &[PositionedGlyph],
        color: Color,
        clip: Rect,
        glyph_atlas: &GlyphAtlas,
    ) -> usize {
        let fb_w: i32 = band.width() as i32;
        let band_y0: i32 = band.y_offset() as i32;
        let band_y1: i32 = band.y_end() as i32;
        let clip_x0: i32 = clip.get_x().ceil().max(0.0) as i32;
        let clip_y0: i32 = (clip.get_y().ceil().max(0.0) as i32).clamp(band_y0, band_y1);
        let clip_x1: i32 = (clip.right().floor().max(0.0) as i32).min(fb_w);
        let clip_y1: i32 = (clip.bottom().floor().max(0.0) as i32).clamp(band_y0, band_y1);
        if color.get_alpha() == 0 || clip_x0 >= clip_x1 || clip_y0 >= clip_y1 {
            return 0;
        }
        let mut shaded: usize = 0;
        for pg in positioned_glyphs.iter() {
            let gy0: i32 = pg.get_y();
            let gh: i32 = pg.get_height() as i32;
            if gy0 >= clip_y1 || gy0 + gh <= clip_y0 {
                continue;
            }
            let gx0: i32 = pg.get_x();
            let gw: i32 = pg.get_width() as i32;
            if gx0 >= clip_x1 || gx0 + gw <= clip_x0 {
                continue;
            }
            let glyph: &RasterizedGlyph = glyph_atlas.glyph_by_slot(pg.get_glyph_idx());
            let py_start: i32 = (clip_y0 - gy0).max(0);
            let py_end: i32 = (clip_y1 - gy0).min(gh);
            let px_start: i32 = (clip_x0 - gx0).max(0);
            let px_end: i32 = (clip_x1 - gx0).min(gw);
            if py_start < py_end && px_start < px_end {
                let dy0: u32 = (gy0 + py_start) as u32;
                let dy1: u32 = (gy0 + py_end) as u32;
                if let Some((rows_buf, row_stride)) = band.rows_slice_mut(dy0, dy1) {
                    let cov_bytes: &[u8] = glyph.get_coverage().as_slice();
                    let gw_usize: usize = gw as usize;
                    let bx0: usize = ((gx0 + px_start) as usize) * 4;
                    let bx1: usize = ((gx0 + px_end) as usize) * 4;
                    let start_u: usize = px_start as usize;
                    let end_u: usize = px_end as usize;
                    if glyph.is_color_rgba() {
                        let row_bytes: usize = gw_usize * 4;
                        let s_bytes: usize = start_u * 4;
                        let e_bytes: usize = end_u * 4;
                        let mut cov_off: usize = (py_start as usize) * row_bytes;
                        let text_alpha: u8 = color.get_alpha();
                        for row in rows_buf.chunks_exact_mut(row_stride) {
                            let row_slice: &[u8] = &cov_bytes[cov_off + s_bytes..cov_off + e_bytes];
                            shaded += blend_color_glyph_row_span(
                                &mut row[bx0..bx1],
                                row_slice,
                                text_alpha,
                            );
                            cov_off += row_bytes;
                        }
                    } else {
                        let mut cov_off: usize = (py_start as usize) * gw_usize;
                        for row in rows_buf.chunks_exact_mut(row_stride) {
                            let row_slice: &[u8] = &cov_bytes[cov_off + start_u..cov_off + end_u];
                            shaded += blend_glyph_row_span(&mut row[bx0..bx1], row_slice, color);
                            cov_off += gw_usize;
                        }
                    }
                }
            }
        }
        shaded
    }

    /// Blits a fully opaque horizontal RGBA8 span using 4-byte packed L1-hot LUT `(sx0 << 9) | wx`, 1-pixel padded `vrow`, and 2x-unrolled SWAR interpolation.
    ///
    /// # Arguments
    ///
    /// - `&[u32]` - Pre-blended opaque source scanline of packed little-endian RGBA8 pixels with 1 duplicate sentinel pixel at `src_w`.
    /// - `usize` - Starting destination X pixel coordinate within `dst_row`.
    /// - `&[u32]` - Packed horizontal LUT `(sx0 << 9) | wx` validated against `vrow.len() - 1`.
    /// - `&mut [u8]` - Destination framebuffer row slice.
    #[inline(always)]
    fn blit_opaque_horiz_packed_u32(
        vrow: &[u32],
        dst_x0: usize,
        x_packed: &[u32],
        dst_row: &mut [u8],
    ) {
        let len: usize = x_packed.len();
        let span_bytes_start: usize = dst_x0 * 4;
        let span_bytes_end: usize = (dst_x0 + len) * 4;
        if span_bytes_end > dst_row.len() || vrow.len() < 2 {
            return;
        }
        let dst_chunks: &mut [[u8; 4]] = dst_row[span_bytes_start..span_bytes_end]
            .as_chunks_mut::<4>()
            .0;
        let vptr: *const u32 = vrow.as_ptr();
        let dptr: *mut [u8; 4] = dst_chunks.as_mut_ptr();
        let lptr: *const u32 = x_packed.as_ptr();
        let mut item_index: usize = 0;
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            let v256: core::arch::wasm32::v128 = core::arch::wasm32::u16x8_splat(256);
            let v128_round: core::arch::wasm32::v128 = core::arch::wasm32::u16x8_splat(128);
            let alpha_mask: core::arch::wasm32::v128 = core::arch::wasm32::u32x4_splat(0xFF00_0000);
            while item_index + 2 <= len {
                // SAFETY: `i + 1 < len == dst_chunks.len()`, and caller validated `sx0 + 1 < vrow.len()` for every entry.
                unsafe {
                    let e0: u32 = *lptr.add(item_index);
                    let e1: u32 = *lptr.add(item_index + 1);
                    let sx_a: usize = (e0 >> 9) as usize;
                    let wx_a: u16 = (e0 & 0x1FF) as u16;
                    let sx_b: usize = (e1 >> 9) as usize;
                    let wx_b: u16 = (e1 & 0x1FF) as u16;
                    let pair_a: u64 = vptr.add(sx_a).cast::<u64>().read_unaligned();
                    let pair_b: u64 = vptr.add(sx_b).cast::<u64>().read_unaligned();
                    let p0_u32: core::arch::wasm32::v128 =
                        core::arch::wasm32::u32x4(pair_a as u32, pair_b as u32, 0, 0);
                    let p1_u32: core::arch::wasm32::v128 = core::arch::wasm32::u32x4(
                        (pair_a >> 32) as u32,
                        (pair_b >> 32) as u32,
                        0,
                        0,
                    );
                    let p0_16: core::arch::wasm32::v128 =
                        core::arch::wasm32::u16x8_extend_low_u8x16(p0_u32);
                    let p1_16: core::arch::wasm32::v128 =
                        core::arch::wasm32::u16x8_extend_low_u8x16(p1_u32);
                    let wx_v: core::arch::wasm32::v128 =
                        core::arch::wasm32::u16x8(wx_a, wx_a, wx_a, wx_a, wx_b, wx_b, wx_b, wx_b);
                    let iwx_v: core::arch::wasm32::v128 = core::arch::wasm32::i16x8_sub(v256, wx_v);
                    let sum: core::arch::wasm32::v128 = core::arch::wasm32::i16x8_add(
                        core::arch::wasm32::i16x8_add(
                            core::arch::wasm32::i16x8_mul(p0_16, iwx_v),
                            core::arch::wasm32::i16x8_mul(p1_16, wx_v),
                        ),
                        v128_round,
                    );
                    let shr: core::arch::wasm32::v128 = core::arch::wasm32::u16x8_shr(sum, 8);
                    let packed: core::arch::wasm32::v128 = core::arch::wasm32::v128_or(
                        core::arch::wasm32::u8x16_narrow_i16x8(shr, shr),
                        alpha_mask,
                    );
                    core::arch::wasm32::v128_store64_lane::<0>(
                        packed,
                        dptr.add(item_index).cast::<u64>(),
                    );
                }
                item_index += 2;
            }
        }
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        while item_index + 2 <= len {
            // SAFETY: `i + 1 < len == dst_chunks.len()`, and caller validated `sx0 + 1 < vrow.len()` for every entry.
            unsafe {
                let e0: u32 = *lptr.add(item_index);
                let e1: u32 = *lptr.add(item_index + 1);
                let sx_a: usize = (e0 >> 9) as usize;
                let wx_a: u32 = e0 & 0x1FF;
                let iwx_a: u32 = 256 - wx_a;
                let pair_a: u64 = vptr.add(sx_a).cast::<u64>().read_unaligned();
                let p0_a: u32 = pair_a as u32;
                let p1_a: u32 = (pair_a >> 32) as u32;
                let rb_a: u32 =
                    (((p0_a & 0x00FF_00FF) * iwx_a + (p1_a & 0x00FF_00FF) * wx_a + 0x0080_0080)
                        >> 8)
                        & 0x00FF_00FF;
                let g_a: u32 =
                    ((((p0_a >> 8) & 0x00FF) * iwx_a + ((p1_a >> 8) & 0x00FF) * wx_a + 128) >> 8)
                        << 8;
                *dptr.add(item_index) = (rb_a | g_a | 0xFF00_0000).to_le_bytes();
                let sx_b: usize = (e1 >> 9) as usize;
                let wx_b: u32 = e1 & 0x1FF;
                let iwx_b: u32 = 256 - wx_b;
                let pair_b: u64 = vptr.add(sx_b).cast::<u64>().read_unaligned();
                let p0_b: u32 = pair_b as u32;
                let p1_b: u32 = (pair_b >> 32) as u32;
                let rb_b: u32 =
                    (((p0_b & 0x00FF_00FF) * iwx_b + (p1_b & 0x00FF_00FF) * wx_b + 0x0080_0080)
                        >> 8)
                        & 0x00FF_00FF;
                let g_b: u32 =
                    ((((p0_b >> 8) & 0x00FF) * iwx_b + ((p1_b >> 8) & 0x00FF) * wx_b + 128) >> 8)
                        << 8;
                *dptr.add(item_index + 1) = (rb_b | g_b | 0xFF00_0000).to_le_bytes();
            }
            item_index += 2;
        }
        if item_index < len {
            // SAFETY: `i < len == dst_chunks.len()`, and caller validated `sx0 + 1 < vrow.len()`.
            unsafe {
                let e0: u32 = *lptr.add(item_index);
                let sx_a: usize = (e0 >> 9) as usize;
                let wx_a: u32 = e0 & 0x1FF;
                let iwx_a: u32 = 256 - wx_a;
                let pair_a: u64 = vptr.add(sx_a).cast::<u64>().read_unaligned();
                let p0_a: u32 = pair_a as u32;
                let p1_a: u32 = (pair_a >> 32) as u32;
                let rb_a: u32 =
                    (((p0_a & 0x00FF_00FF) * iwx_a + (p1_a & 0x00FF_00FF) * wx_a + 0x0080_0080)
                        >> 8)
                        & 0x00FF_00FF;
                let g_a: u32 =
                    ((((p0_a >> 8) & 0x00FF) * iwx_a + ((p1_a >> 8) & 0x00FF) * wx_a + 128) >> 8)
                        << 8;
                *dptr.add(item_index) = (rb_a | g_a | 0xFF00_0000).to_le_bytes();
            }
        }
    }

    /// Copies one opaque RGBA8 source row slice `sx_min..=sx_max` into packed `u32` `vrow` plus duplicate sentinel pixel at `sx_max + 1`.
    ///
    /// # Arguments
    ///
    /// - `&[[u8; 4]]` - Source opaque RGBA8 scanline.
    /// - `(usize, usize)` - Inclusive source X column range `(sx_min, sx_max)`.
    /// - `&mut [u32]` - Reusable destination buffer (`len > sx_max + 1`).
    #[inline(always)]
    fn copy_opaque_row_to_vrow(src0: &[[u8; 4]], sx_range: (usize, usize), vrow: &mut [u32]) {
        let (sx_min, sx_max): (usize, usize) = sx_range;
        for (&px, out) in src0[sx_min..=sx_max]
            .iter()
            .zip(vrow[sx_min..=sx_max].iter_mut())
        {
            *out = u32::from_le_bytes(px);
        }
        vrow[sx_max + 1] = vrow[sx_max];
    }

    /// Vertically interpolates two opaque RGBA8 source rows across `sx_range` into packed `u32` buffer `vrow` (plus duplicate sentinel at `sx_max + 1`) using SIMD/SWAR arithmetic.
    ///
    /// # Arguments
    ///
    /// - `&[[u8; 4]]` - Top opaque source scanline (`sy0`).
    /// - `&[[u8; 4]]` - Bottom opaque source scanline (`sy1`).
    /// - `(usize, usize)` - Inclusive source X column range `(sx_min, sx_max)`.
    /// - `(u32, u32)` - Vertical 8.8 weights `(wy, iwy)`.
    /// - `&mut [u32]` - Reusable destination buffer (`len > sx_max + 1`).
    #[inline(always)]
    fn blend_opaque_rows_vert_swar(
        src0: &[[u8; 4]],
        src1: &[[u8; 4]],
        sx_range: (usize, usize),
        weights: (u32, u32),
        vrow: &mut [u32],
    ) {
        let (sx_min, sx_max): (usize, usize) = sx_range;
        let (wy, iwy): (u32, u32) = weights;
        let s0_slice: &[[u8; 4]] = &src0[sx_min..=sx_max];
        let s1_slice: &[[u8; 4]] = &src1[sx_min..=sx_max];
        let dst_slice: &mut [u32] = &mut vrow[sx_min..=sx_max];
        let mut idx: usize = 0;
        let count: usize = dst_slice.len();
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        if count >= 4 {
            // SAFETY: `s0_slice`, `s1_slice`, and `dst_slice` share length `count`, and `idx + 4 <= count` on every iteration; `simd128` is enabled on `wasm32`.
            unsafe {
                let s0_ptr: *const u8 = s0_slice.as_ptr().cast();
                let s1_ptr: *const u8 = s1_slice.as_ptr().cast();
                let d_ptr: *mut u8 = dst_slice.as_mut_ptr().cast();
                let v_wy: core::arch::wasm32::v128 = core::arch::wasm32::u16x8_splat(wy as u16);
                let v_iwy: core::arch::wasm32::v128 = core::arch::wasm32::u16x8_splat(iwy as u16);
                let v_round: core::arch::wasm32::v128 = core::arch::wasm32::u16x8_splat(128);
                let v_alpha: core::arch::wasm32::v128 =
                    core::arch::wasm32::u32x4_splat(0xFF00_0000);
                while idx + 4 <= count {
                    let b_off: usize = idx * 4;
                    let a16: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_load(s0_ptr.add(b_off).cast());
                    let b16: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_load(s1_ptr.add(b_off).cast());
                    let a_lo: core::arch::wasm32::v128 =
                        core::arch::wasm32::u16x8_extend_low_u8x16(a16);
                    let b_lo: core::arch::wasm32::v128 =
                        core::arch::wasm32::u16x8_extend_low_u8x16(b16);
                    let a_hi: core::arch::wasm32::v128 =
                        core::arch::wasm32::u16x8_extend_high_u8x16(a16);
                    let b_hi: core::arch::wasm32::v128 =
                        core::arch::wasm32::u16x8_extend_high_u8x16(b16);
                    let lo: core::arch::wasm32::v128 = core::arch::wasm32::u16x8_shr(
                        core::arch::wasm32::i16x8_add(
                            core::arch::wasm32::i16x8_add(
                                core::arch::wasm32::i16x8_mul(a_lo, v_iwy),
                                core::arch::wasm32::i16x8_mul(b_lo, v_wy),
                            ),
                            v_round,
                        ),
                        8,
                    );
                    let hi: core::arch::wasm32::v128 = core::arch::wasm32::u16x8_shr(
                        core::arch::wasm32::i16x8_add(
                            core::arch::wasm32::i16x8_add(
                                core::arch::wasm32::i16x8_mul(a_hi, v_iwy),
                                core::arch::wasm32::i16x8_mul(b_hi, v_wy),
                            ),
                            v_round,
                        ),
                        8,
                    );
                    let packed: core::arch::wasm32::v128 = core::arch::wasm32::v128_or(
                        core::arch::wasm32::u8x16_narrow_i16x8(lo, hi),
                        v_alpha,
                    );
                    core::arch::wasm32::v128_store(d_ptr.add(b_off).cast(), packed);
                    idx += 4;
                }
            }
        }
        while idx < count {
            let p0: u32 = u32::from_le_bytes(s0_slice[idx]);
            let p1: u32 = u32::from_le_bytes(s1_slice[idx]);
            let rb: u32 = (((p0 & 0x00FF_00FF) * iwy + (p1 & 0x00FF_00FF) * wy + 0x0080_0080) >> 8)
                & 0x00FF_00FF;
            let green_val: u32 =
                ((((p0 >> 8) & 0x00FF) * iwy + ((p1 >> 8) & 0x00FF) * wy + 128) >> 8) << 8;
            dst_slice[idx] = (rb | green_val) | 0xFF00_0000;
            idx += 1;
        }
        vrow[sx_max + 1] = vrow[sx_max];
    }

    /// Blits a full-coverage bilinear RGBA8 horizontal sub-span using precomputed 8.8 vertical and horizontal LUT entries.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize, u32, u32)` - Vertical row parameters `(row0_px, row1_px, wy_256, iwy_256)`.
    /// - `usize` - Starting destination X pixel coordinate within `dst_row`.
    /// - `&[(usize, usize, u32)]` - Horizontal sample LUT slice `(sx0, sx1, wx_256)` for this span.
    /// - `&[u8]` - Source RGBA8 pixel slice.
    /// - `&mut [u8]` - Destination framebuffer row slice.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of non-transparent destination pixels shaded.
    #[inline(always)]
    fn blit_bilinear_span_precomputed(
        y_params: (usize, usize, u32, u32),
        dst_x0: usize,
        x_lut: &[(usize, usize, u32)],
        src_bytes: &[u8],
        dst_row: &mut [u8],
    ) -> usize {
        let (row0, row1, wy, iwy): (usize, usize, u32, u32) = y_params;
        let span_bytes_start: usize = dst_x0 * 4;
        let span_bytes_end: usize = (dst_x0 + x_lut.len()) * 4;
        if span_bytes_end > dst_row.len() {
            return 0;
        }
        let dst_chunks: &mut [[u8; 4]] = dst_row[span_bytes_start..span_bytes_end]
            .as_chunks_mut::<4>()
            .0;
        let src_len: usize = src_bytes.len();
        let mut shaded: usize = 0;
        if wy == 0 {
            for (dp, &(sx0, sx1, wx)) in dst_chunks.iter_mut().zip(x_lut.iter()) {
                let i0: usize = (row0 + sx0) * 4;
                let i1: usize = (row0 + sx1) * 4;
                if i1 + 4 > src_len {
                    continue;
                }
                let iwx: u32 = 256 - wx;
                let a0: u32 = src_bytes[i0 + 3] as u32;
                let a1: u32 = src_bytes[i1 + 3] as u32;
                if (a0 & a1) == 255 {
                    dp[0] = (((src_bytes[i0] as u32) * iwx + (src_bytes[i1] as u32) * wx + 128)
                        >> 8) as u8;
                    dp[1] =
                        (((src_bytes[i0 + 1] as u32) * iwx + (src_bytes[i1 + 1] as u32) * wx + 128)
                            >> 8) as u8;
                    dp[2] =
                        (((src_bytes[i0 + 2] as u32) * iwx + (src_bytes[i1 + 2] as u32) * wx + 128)
                            >> 8) as u8;
                    dp[3] = 255;
                    shaded += 1;
                    continue;
                }
                let aw0: u32 = a0 * iwx;
                let aw1: u32 = a1 * wx;
                let a_val: u32 = (aw0 + aw1 + 128) >> 8;
                if a_val == 0 {
                    continue;
                }
                let pr: u32 =
                    ((src_bytes[i0] as u32) * aw0 + (src_bytes[i1] as u32) * aw1 + 128) >> 8;
                let pg: u32 =
                    ((src_bytes[i0 + 1] as u32) * aw0 + (src_bytes[i1 + 1] as u32) * aw1 + 128)
                        >> 8;
                let pb: u32 =
                    ((src_bytes[i0 + 2] as u32) * aw0 + (src_bytes[i1 + 2] as u32) * aw1 + 128)
                        >> 8;
                let inv_a: u32 = 255 - a_val;
                let vr: u32 = pr + (dp[0] as u32) * inv_a + 128;
                let vg: u32 = pg + (dp[1] as u32) * inv_a + 128;
                let vb: u32 = pb + (dp[2] as u32) * inv_a + 128;
                dp[0] = ((vr + (vr >> 8)) >> 8) as u8;
                dp[1] = ((vg + (vg >> 8)) >> 8) as u8;
                dp[2] = ((vb + (vb >> 8)) >> 8) as u8;
                dp[3] = 255;
                shaded += 1;
            }
            return shaded;
        }
        if let (Some(&(sx_min, _, _)), Some(&(_, sx_max, _))) = (x_lut.first(), x_lut.last())
            && sx_min <= sx_max
            && (row0 + sx_max + 1) * 4 <= src_len
            && (row1 + sx_max + 1) * 4 <= src_len
            && is_rgba_slice_opaque(&src_bytes[(row0 + sx_min) * 4..(row0 + sx_max + 1) * 4])
            && is_rgba_slice_opaque(&src_bytes[(row1 + sx_min) * 4..(row1 + sx_max + 1) * 4])
        {
            let row0_px: &[[u8; 4]] = src_bytes[row0 * 4..(row0 + sx_max + 1) * 4]
                .as_chunks::<4>()
                .0;
            let row1_px: &[[u8; 4]] = src_bytes[row1 * 4..(row1 + sx_max + 1) * 4]
                .as_chunks::<4>()
                .0;
            let wy64: u64 = wy as u64;
            let iwy64: u64 = iwy as u64;
            for (dp, &(sx0, sx1, wx)) in dst_chunks.iter_mut().zip(x_lut.iter()) {
                let wx64: u64 = wx as u64;
                let iwx64: u64 = (256 - wx) as u64;
                let w00: u64 = iwx64 * iwy64;
                let w10: u64 = wx64 * iwy64;
                let w01: u64 = iwx64 * wy64;
                let w11: u64 = wx64 * wy64;
                let p00: u32 = u32::from_le_bytes(row0_px[sx0]);
                let p10: u32 = u32::from_le_bytes(row0_px[sx1]);
                let p01: u32 = u32::from_le_bytes(row1_px[sx0]);
                let p11: u32 = u32::from_le_bytes(row1_px[sx1]);
                let rb00: u64 = ((p00 & 0xFF) as u64) | ((((p00 >> 16) & 0xFF) as u64) << 32);
                let rb10: u64 = ((p10 & 0xFF) as u64) | ((((p10 >> 16) & 0xFF) as u64) << 32);
                let rb01: u64 = ((p01 & 0xFF) as u64) | ((((p01 >> 16) & 0xFF) as u64) << 32);
                let rb11: u64 = ((p11 & 0xFF) as u64) | ((((p11 >> 16) & 0xFF) as u64) << 32);
                let rb: u64 =
                    rb00 * w00 + rb10 * w10 + rb01 * w01 + rb11 * w11 + 0x0000_8000_0000_8000;
                let g: u32 = (((p00 >> 8) & 0xFF) * (w00 as u32)
                    + ((p10 >> 8) & 0xFF) * (w10 as u32)
                    + ((p01 >> 8) & 0xFF) * (w01 as u32)
                    + ((p11 >> 8) & 0xFF) * (w11 as u32)
                    + 32768)
                    >> 16;
                let r: u32 = ((rb >> 16) & 0xFF) as u32;
                let b: u32 = ((rb >> 48) & 0xFF) as u32;
                *dp = (r | (g << 8) | (b << 16) | 0xFF00_0000).to_le_bytes();
            }
            return x_lut.len();
        }
        for (dp, &(sx0, sx1, wx)) in dst_chunks.iter_mut().zip(x_lut.iter()) {
            let i00: usize = (row0 + sx0) * 4;
            let i10: usize = (row0 + sx1) * 4;
            let i01: usize = (row1 + sx0) * 4;
            let i11: usize = (row1 + sx1) * 4;
            if i11 + 4 > src_len {
                continue;
            }
            let iwx: u32 = 256 - wx;
            let w00: u32 = iwx * iwy;
            let w10: u32 = wx * iwy;
            let w01: u32 = iwx * wy;
            let w11: u32 = wx * wy;
            let a00: u32 = src_bytes[i00 + 3] as u32;
            let a10: u32 = src_bytes[i10 + 3] as u32;
            let a01: u32 = src_bytes[i01 + 3] as u32;
            let a11: u32 = src_bytes[i11 + 3] as u32;
            if (a00 & a10 & a01 & a11) == 255 {
                dp[0] = (((src_bytes[i00] as u32) * w00
                    + (src_bytes[i10] as u32) * w10
                    + (src_bytes[i01] as u32) * w01
                    + (src_bytes[i11] as u32) * w11
                    + 32768)
                    >> 16) as u8;
                dp[1] = (((src_bytes[i00 + 1] as u32) * w00
                    + (src_bytes[i10 + 1] as u32) * w10
                    + (src_bytes[i01 + 1] as u32) * w01
                    + (src_bytes[i11 + 1] as u32) * w11
                    + 32768)
                    >> 16) as u8;
                dp[2] = (((src_bytes[i00 + 2] as u32) * w00
                    + (src_bytes[i10 + 2] as u32) * w10
                    + (src_bytes[i01 + 2] as u32) * w01
                    + (src_bytes[i11 + 2] as u32) * w11
                    + 32768)
                    >> 16) as u8;
                dp[3] = 255;
                shaded += 1;
                continue;
            }
            let aw00: u64 = (a00 as u64) * (w00 as u64);
            let aw10: u64 = (a10 as u64) * (w10 as u64);
            let aw01: u64 = (a01 as u64) * (w01 as u64);
            let aw11: u64 = (a11 as u64) * (w11 as u64);
            let a_val: u32 = ((aw00 + aw10 + aw01 + aw11 + 32768) >> 16) as u32;
            if a_val == 0 {
                continue;
            }
            let pr: u32 = (((src_bytes[i00] as u64) * aw00
                + (src_bytes[i10] as u64) * aw10
                + (src_bytes[i01] as u64) * aw01
                + (src_bytes[i11] as u64) * aw11
                + 32768)
                >> 16) as u32;
            let pg: u32 = (((src_bytes[i00 + 1] as u64) * aw00
                + (src_bytes[i10 + 1] as u64) * aw10
                + (src_bytes[i01 + 1] as u64) * aw01
                + (src_bytes[i11 + 1] as u64) * aw11
                + 32768)
                >> 16) as u32;
            let pb: u32 = (((src_bytes[i00 + 2] as u64) * aw00
                + (src_bytes[i10 + 2] as u64) * aw10
                + (src_bytes[i01 + 2] as u64) * aw01
                + (src_bytes[i11 + 2] as u64) * aw11
                + 32768)
                >> 16) as u32;
            let inv_a: u32 = 255 - a_val;
            let vr: u32 = pr + (dp[0] as u32) * inv_a + 128;
            let vg: u32 = pg + (dp[1] as u32) * inv_a + 128;
            let vb: u32 = pb + (dp[2] as u32) * inv_a + 128;
            dp[0] = ((vr + (vr >> 8)) >> 8) as u8;
            dp[1] = ((vg + (vg >> 8)) >> 8) as u8;
            dp[2] = ((vb + (vb >> 8)) >> 8) as u8;
            dp[3] = 255;
            shaded += 1;
        }
        shaded
    }

    /// Executes bilinear image rasterization using reusable horizontal LUT buffer `x_lut`.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical destination bounds.
    /// - `(u32, u32, &[u8])` - Source dimensions and RGBA8 slice `(src_w, src_h, src_bytes)`.
    /// - `(u32, u32, u32, u32)` - Clipped visible pixel bounds `(x0, y0, x1, y1)`.
    /// - `CornerRadius` - Physical corner radii.
    /// - `AntialiasingMode` - Active AA policy.
    /// - `&mut Vec<(usize, usize, u32)>` - Reusable horizontal sample LUT buffer.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_image_bilinear_with_lut(
        band: &mut PixelBand<'_>,
        rect: Rect,
        src_info: (u32, u32, &[u8]),
        bounds: (u32, u32, u32, u32),
        radius: CornerRadius,
        aa: AntialiasingMode,
        x_lut: &mut Vec<(usize, usize, u32)>,
    ) -> usize {
        let (src_w, src_h, src_bytes): (u32, u32, &[u8]) = src_info;
        let (x0, y0, x1, y1): (u32, u32, u32, u32) = bounds;
        let rect_x: f32 = rect.get_x();
        let rect_y: f32 = rect.get_y();
        let half_w: f32 = rect.get_width() * 0.5;
        let half_h: f32 = rect.get_height() * 0.5;
        let cx: f32 = rect_x + half_w;
        let cy: f32 = rect_y + half_h;
        let inv_dst_w: f32 = 1.0 / rect.get_width().max(1.0);
        let inv_dst_h: f32 = 1.0 / rect.get_height().max(1.0);
        let src_w_f: f32 = src_w as f32;
        let src_h_f: f32 = src_h as f32;
        let src_w_usize: usize = src_w as usize;
        let max_sx: usize = src_w_usize.saturating_sub(1);
        let max_sy: usize = (src_h as usize).saturating_sub(1);
        let has_radius: bool = radius.max_radius() > 0.0;
        x_lut.clear();
        for pos_x in x0..x1 {
            let tex_u: f32 = (((pos_x as f32) + 0.5 - rect_x) * inv_dst_w).clamp(0.0, 1.0);
            let fx: f32 = (tex_u * src_w_f - 0.5).clamp(0.0, max_sx as f32);
            let sx0: usize = (fx.floor() as usize).min(max_sx);
            let sx1: usize = (sx0 + 1).min(max_sx);
            let wx: u32 = ((fx - (sx0 as f32)) * 256.0).round().clamp(0.0, 256.0) as u32;
            x_lut.push((sx0, sx1, wx));
        }
        let x_lut_ref: &[(usize, usize, u32)] = x_lut.as_slice();
        if !has_radius {
            let x0_u: usize = x0 as usize;
            let sx_min: usize = x_lut_ref
                .first()
                .map_or(0, |event_ref: &(usize, usize, u32)| event_ref.0);
            let sx_max: usize = x_lut_ref
                .last()
                .map_or(0, |error_val: &(usize, usize, u32)| error_val.1)
                .min(max_sx);
            let src_row_bytes_len: usize = src_w_usize * 4;
            let can_fast_opaque: bool = !x_lut_ref.is_empty()
                && sx_min <= sx_max
                && sx_max < src_w_usize
                && (src_h as usize) * src_row_bytes_len <= src_bytes.len();
            if can_fast_opaque {
                let mut cached_op_sy: usize = usize::MAX;
                let mut cached_op_val: bool = false;
                let mut cached_op_sy2: usize = usize::MAX;
                let mut cached_op_val2: bool = false;
                let ran_vrow: bool = BAND_IMAGE_VROW_U32
                    .try_with(|cell: &RefCell<Vec<u32>>| {
                        let _ran_packed: bool = BAND_IMAGE_X_PACKED
                            .try_with(|pcell: &RefCell<Vec<u32>>| {
                                if let (Ok(mut vrow_guard), Ok(mut packed_guard)) =
                                    (cell.try_borrow_mut(), pcell.try_borrow_mut())
                                {
                                    if vrow_guard.len() < src_w_usize + 1 {
                                        vrow_guard.resize(src_w_usize + 1, 0);
                                    }
                                    packed_guard.clear();
                                    for &(sx0, _, wx) in x_lut_ref.iter() {
                                        packed_guard.push(((sx0 as u32) << 9) | (wx & 0x1FF));
                                    }
                                    let x_packed_ref: &[u32] = packed_guard.as_slice();
                                    let vrow: &mut [u32] = vrow_guard.as_mut_slice();
                                    let mut prev_vkey: (usize, usize, u32) =
                                        (usize::MAX, usize::MAX, u32::MAX);
                                    let check_start: usize = sx_min * 4;
                                    let check_end: usize = (sx_max + 1) * 4;
                                    for pos_y in y0..y1 {
                                        let Some(dst_row) = band.row_slice_mut(pos_y) else {
                                            continue;
                                        };
                                        let item_val: f32 = (((pos_y as f32) + 0.5 - rect_y)
                                            * inv_dst_h)
                                            .clamp(0.0, 1.0);
                                        let fy: f32 =
                                            (item_val * src_h_f - 0.5).clamp(0.0, max_sy as f32);
                                        let sy0: usize = (fy.floor() as usize).min(max_sy);
                                        let sy1: usize = (sy0 + 1).min(max_sy);
                                        let wy: u32 =
                                            ((fy - (sy0 as f32)) * 256.0).round().clamp(0.0, 256.0)
                                                as u32;
                                        let r0_off: usize = sy0 * src_row_bytes_len;
                                        let op0: bool = if sy0 == cached_op_sy {
                                            cached_op_val
                                        } else if sy0 == cached_op_sy2 {
                                            cached_op_val2
                                        } else {
                                            let val: bool = is_rgba_slice_opaque(
                                                &src_bytes
                                                    [(r0_off + check_start)..(r0_off + check_end)],
                                            );
                                            cached_op_sy2 = cached_op_sy;
                                            cached_op_val2 = cached_op_val;
                                            cached_op_sy = sy0;
                                            cached_op_val = val;
                                            val
                                        };
                                        if wy == 0 || sy0 == sy1 {
                                            if op0 {
                                                let vkey: (usize, usize, u32) = (sy0, sy0, 0);
                                                if prev_vkey != vkey {
                                                    let row0_px: &[[u8; 4]] = src_bytes
                                                        [r0_off..(r0_off + src_row_bytes_len)]
                                                        .as_chunks::<4>()
                                                        .0;
                                                    Self::copy_opaque_row_to_vrow(
                                                        row0_px,
                                                        (sx_min, sx_max),
                                                        vrow,
                                                    );
                                                    prev_vkey = vkey;
                                                }
                                                Self::blit_opaque_horiz_packed_u32(
                                                    vrow,
                                                    x0_u,
                                                    x_packed_ref,
                                                    dst_row,
                                                );
                                                continue;
                                            }
                                        } else if op0 {
                                            let r1_off: usize = sy1 * src_row_bytes_len;
                                            let op1: bool = if sy1 == cached_op_sy {
                                                cached_op_val
                                            } else if sy1 == cached_op_sy2 {
                                                cached_op_val2
                                            } else {
                                                let val: bool = is_rgba_slice_opaque(
                                                    &src_bytes[(r1_off + check_start)
                                                        ..(r1_off + check_end)],
                                                );
                                                cached_op_sy2 = cached_op_sy;
                                                cached_op_val2 = cached_op_val;
                                                cached_op_sy = sy1;
                                                cached_op_val = val;
                                                val
                                            };
                                            if op1 {
                                                let vkey: (usize, usize, u32) = (sy0, sy1, wy);
                                                if prev_vkey != vkey {
                                                    let row0_px: &[[u8; 4]] = src_bytes
                                                        [r0_off..(r0_off + src_row_bytes_len)]
                                                        .as_chunks::<4>()
                                                        .0;
                                                    let row1_px: &[[u8; 4]] = src_bytes
                                                        [r1_off..(r1_off + src_row_bytes_len)]
                                                        .as_chunks::<4>()
                                                        .0;
                                                    Self::blend_opaque_rows_vert_swar(
                                                        row0_px,
                                                        row1_px,
                                                        (sx_min, sx_max),
                                                        (wy, 256 - wy),
                                                        vrow,
                                                    );
                                                    prev_vkey = vkey;
                                                }
                                                Self::blit_opaque_horiz_packed_u32(
                                                    vrow,
                                                    x0_u,
                                                    x_packed_ref,
                                                    dst_row,
                                                );
                                                continue;
                                            }
                                        }
                                        let y_params: (usize, usize, u32, u32) =
                                            (sy0 * src_w_usize, sy1 * src_w_usize, wy, 256 - wy);
                                        let _: usize = Self::blit_bilinear_span_precomputed(
                                            y_params, x0_u, x_lut_ref, src_bytes, dst_row,
                                        );
                                    }
                                }
                            })
                            .is_ok();
                    })
                    .is_ok();
                if ran_vrow {
                    return ((x1 - x0) as usize) * ((y1 - y0) as usize);
                }
            }
            for coord_y in y0..y1 {
                let Some(dst_row) = band.row_slice_mut(coord_y) else {
                    continue;
                };
                let tex_v: f32 = (((coord_y as f32) + 0.5 - rect_y) * inv_dst_h).clamp(0.0, 1.0);
                let fy: f32 = (tex_v * src_h_f - 0.5).clamp(0.0, max_sy as f32);
                let sy0: usize = (fy.floor() as usize).min(max_sy);
                let sy1: usize = (sy0 + 1).min(max_sy);
                let wy: u32 = ((fy - (sy0 as f32)) * 256.0).round().clamp(0.0, 256.0) as u32;
                let y_params: (usize, usize, u32, u32) =
                    (sy0 * src_w_usize, sy1 * src_w_usize, wy, 256 - wy);
                let _: usize = Self::blit_bilinear_span_precomputed(
                    y_params, x0_u, x_lut_ref, src_bytes, dst_row,
                );
            }
            return ((x1 - x0) as usize) * ((y1 - y0) as usize);
        }
        let r_max: f32 = radius.max_radius().min(half_w).min(half_h).max(0.0);
        let ix0: u32 = ((rect_x + 1.0).ceil().max(0.0) as u32).clamp(x0, x1);
        let ix1: u32 = ((rect.right() - 1.0).floor().max(0.0) as u32).clamp(ix0, x1);
        let iy0: u32 = ((rect_y + r_max + 1.0).ceil().max(0.0) as u32).clamp(y0, y1);
        let iy1: u32 = ((rect.bottom() - r_max - 1.0).floor().max(0.0) as u32).clamp(iy0, y1);
        let cx0: u32 = ((rect_x + r_max + 1.0).ceil().max(0.0) as u32).clamp(x0, x1);
        let cx1: u32 = ((rect.right() - r_max - 1.0).floor().max(0.0) as u32).clamp(cx0, x1);
        let mut shaded: usize = 0;
        for sample_y in y0..iy0 {
            let Some(dst_row) = band.row_slice_mut(sample_y) else {
                continue;
            };
            let bary_v: f32 = (((sample_y as f32) + 0.5 - rect_y) * inv_dst_h).clamp(0.0, 1.0);
            let fy: f32 = (bary_v * src_h_f - 0.5).clamp(0.0, max_sy as f32);
            let sy0: usize = (fy.floor() as usize).min(max_sy);
            let sy1: usize = (sy0 + 1).min(max_sy);
            let wy: u32 = ((fy - (sy0 as f32)) * 256.0).round().clamp(0.0, 256.0) as u32;
            let y_params: (usize, usize, u32, u32) =
                (sy0 * src_w_usize, sy1 * src_w_usize, wy, 256 - wy);
            let py: f32 = (sample_y as f32) + 0.5 - cy;
            let dist_y: f32 = py.abs() - half_h;
            let mid_cov: f32 = sdf_coverage(dist_y, aa);
            if cx0 < cx1 && mid_cov > 0.0 {
                let lut_s: usize = (cx0 - x0) as usize;
                let lut_e: usize = (cx1 - x0) as usize;
                if mid_cov >= 0.9995 {
                    let _: usize = Self::blit_bilinear_span_precomputed(
                        y_params,
                        cx0 as usize,
                        &x_lut_ref[lut_s..lut_e],
                        src_bytes,
                        dst_row,
                    );
                } else {
                    for coord_x in cx0..cx1 {
                        let rgba: [u8; 4] = sample_bilinear_fixed(
                            src_bytes,
                            y_params,
                            x_lut_ref[(coord_x - x0) as usize],
                        );
                        let off: usize = (coord_x as usize) * 4;
                        blend_rgba_pixel_with_cov(&mut dst_row[off..off + 4], rgba, mid_cov);
                    }
                }
                shaded += (cx1 - cx0) as usize;
            }
            for sample_x in x0..cx0 {
                let px: f32 = (sample_x as f32) + 0.5 - cx;
                let cr: f32 = quadrant_corner_radius(radius, px, py);
                let cov: f32 = sdf_coverage(rounded_box_sdf(px, py, half_w, half_h, cr), aa);
                if cov > 0.0 {
                    let rgba: [u8; 4] = sample_bilinear_fixed(
                        src_bytes,
                        y_params,
                        x_lut_ref[(sample_x - x0) as usize],
                    );
                    let off: usize = (sample_x as usize) * 4;
                    blend_rgba_pixel_with_cov(&mut dst_row[off..off + 4], rgba, cov);
                    shaded += 1;
                }
            }
            for value_x in cx1..x1 {
                let px: f32 = (value_x as f32) + 0.5 - cx;
                let cr: f32 = quadrant_corner_radius(radius, px, py);
                let cov: f32 = sdf_coverage(rounded_box_sdf(px, py, half_w, half_h, cr), aa);
                if cov > 0.0 {
                    let rgba: [u8; 4] = sample_bilinear_fixed(
                        src_bytes,
                        y_params,
                        x_lut_ref[(value_x - x0) as usize],
                    );
                    let off: usize = (value_x as usize) * 4;
                    blend_rgba_pixel_with_cov(&mut dst_row[off..off + 4], rgba, cov);
                    shaded += 1;
                }
            }
        }
        for value_y in iy0..iy1 {
            let Some(dst_row) = band.row_slice_mut(value_y) else {
                continue;
            };
            let sample_val: f32 = (((value_y as f32) + 0.5 - rect_y) * inv_dst_h).clamp(0.0, 1.0);
            let fy: f32 = (sample_val * src_h_f - 0.5).clamp(0.0, max_sy as f32);
            let sy0: usize = (fy.floor() as usize).min(max_sy);
            let sy1: usize = (sy0 + 1).min(max_sy);
            let wy: u32 = ((fy - (sy0 as f32)) * 256.0).round().clamp(0.0, 256.0) as u32;
            let y_params: (usize, usize, u32, u32) =
                (sy0 * src_w_usize, sy1 * src_w_usize, wy, 256 - wy);
            if ix0 < ix1 {
                let lut_s: usize = (ix0 - x0) as usize;
                let lut_e: usize = (ix1 - x0) as usize;
                let _: usize = Self::blit_bilinear_span_precomputed(
                    y_params,
                    ix0 as usize,
                    &x_lut_ref[lut_s..lut_e],
                    src_bytes,
                    dst_row,
                );
                shaded += (ix1 - ix0) as usize;
            }
            for pos_x_primary in x0..ix0 {
                let dist: f32 = ((pos_x_primary as f32) + 0.5 - cx).abs() - half_w;
                let cov: f32 = sdf_coverage(dist, aa);
                if cov > 0.0 {
                    let rgba: [u8; 4] = sample_bilinear_fixed(
                        src_bytes,
                        y_params,
                        x_lut_ref[(pos_x_primary - x0) as usize],
                    );
                    let off: usize = (pos_x_primary as usize) * 4;
                    blend_rgba_pixel_with_cov(&mut dst_row[off..off + 4], rgba, cov);
                    shaded += 1;
                }
            }
            for pos_x_secondary in ix1..x1 {
                let dist: f32 = ((pos_x_secondary as f32) + 0.5 - cx).abs() - half_w;
                let cov: f32 = sdf_coverage(dist, aa);
                if cov > 0.0 {
                    let rgba: [u8; 4] = sample_bilinear_fixed(
                        src_bytes,
                        y_params,
                        x_lut_ref[(pos_x_secondary - x0) as usize],
                    );
                    let off: usize = (pos_x_secondary as usize) * 4;
                    blend_rgba_pixel_with_cov(&mut dst_row[off..off + 4], rgba, cov);
                    shaded += 1;
                }
            }
        }
        for pos_y_primary in iy1..y1 {
            let Some(dst_row) = band.row_slice_mut(pos_y_primary) else {
                continue;
            };
            let item_val_primary: f32 =
                (((pos_y_primary as f32) + 0.5 - rect_y) * inv_dst_h).clamp(0.0, 1.0);
            let fy: f32 = (item_val_primary * src_h_f - 0.5).clamp(0.0, max_sy as f32);
            let sy0: usize = (fy.floor() as usize).min(max_sy);
            let sy1: usize = (sy0 + 1).min(max_sy);
            let wy: u32 = ((fy - (sy0 as f32)) * 256.0).round().clamp(0.0, 256.0) as u32;
            let y_params: (usize, usize, u32, u32) =
                (sy0 * src_w_usize, sy1 * src_w_usize, wy, 256 - wy);
            let py: f32 = (pos_y_primary as f32) + 0.5 - cy;
            let dist_y: f32 = py.abs() - half_h;
            let mid_cov: f32 = sdf_coverage(dist_y, aa);
            if cx0 < cx1 && mid_cov > 0.0 {
                let lut_s: usize = (cx0 - x0) as usize;
                let lut_e: usize = (cx1 - x0) as usize;
                if mid_cov >= 0.9995 {
                    let _: usize = Self::blit_bilinear_span_precomputed(
                        y_params,
                        cx0 as usize,
                        &x_lut_ref[lut_s..lut_e],
                        src_bytes,
                        dst_row,
                    );
                } else {
                    for pos_x_next in cx0..cx1 {
                        let rgba: [u8; 4] = sample_bilinear_fixed(
                            src_bytes,
                            y_params,
                            x_lut_ref[(pos_x_next - x0) as usize],
                        );
                        let off: usize = (pos_x_next as usize) * 4;
                        blend_rgba_pixel_with_cov(&mut dst_row[off..off + 4], rgba, mid_cov);
                    }
                }
                shaded += (cx1 - cx0) as usize;
            }
            for pos_x_alt in x0..cx0 {
                let px: f32 = (pos_x_alt as f32) + 0.5 - cx;
                let cr: f32 = quadrant_corner_radius(radius, px, py);
                let cov: f32 = sdf_coverage(rounded_box_sdf(px, py, half_w, half_h, cr), aa);
                if cov > 0.0 {
                    let rgba: [u8; 4] = sample_bilinear_fixed(
                        src_bytes,
                        y_params,
                        x_lut_ref[(pos_x_alt - x0) as usize],
                    );
                    let off: usize = (pos_x_alt as usize) * 4;
                    blend_rgba_pixel_with_cov(&mut dst_row[off..off + 4], rgba, cov);
                    shaded += 1;
                }
            }
            for pos_x_inner in cx1..x1 {
                let px: f32 = (pos_x_inner as f32) + 0.5 - cx;
                let cr: f32 = quadrant_corner_radius(radius, px, py);
                let cov: f32 = sdf_coverage(rounded_box_sdf(px, py, half_w, half_h, cr), aa);
                if cov > 0.0 {
                    let rgba: [u8; 4] = sample_bilinear_fixed(
                        src_bytes,
                        y_params,
                        x_lut_ref[(pos_x_inner - x0) as usize],
                    );
                    let off: usize = (pos_x_inner as usize) * 4;
                    blend_rgba_pixel_with_cov(&mut dst_row[off..off + 4], rgba, cov);
                    shaded += 1;
                }
            }
        }
        shaded
    }

    /// Blits a decoded RGBA8 pixel slice into `band` with 1:1 scanline fast paths, reusable `x_lut` bilinear filtering, and corner-only SDF clipping.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical destination bounds.
    /// - `(u32, u32, &[u8])` - Source `(width, height, rgba_bytes)` tuple.
    /// - `CornerRadius` - Physical corner radii.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    /// - `f32` - Overall image opacity.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_rgba_bytes_with_opacity(
        band: &mut PixelBand<'_>,
        rect: Rect,
        source: (u32, u32, &[u8]),
        radius: CornerRadius,
        clip: Rect,
        aa: AntialiasingMode,
        opacity: f32,
    ) -> usize {
        let clamped_op: f32 = opacity.clamp(0.0, 1.0);
        if clamped_op <= 0.001 {
            return 0;
        }
        if clamped_op >= 0.999 {
            return Self::raster_rgba_bytes(band, rect, source, radius, clip, aa);
        }
        let (src_w, src_h, src_bytes): (u32, u32, &[u8]) = source;
        if src_w == 0 || src_h == 0 || src_bytes.len() < ((src_w as usize) * (src_h as usize) * 4) {
            return 0;
        }
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let inv_w: f32 = 1.0 / rect.get_width().max(1.0);
        let inv_h: f32 = 1.0 / rect.get_height().max(1.0);
        let max_sx: usize = (src_w as usize).saturating_sub(1);
        let max_sy: usize = (src_h as usize).saturating_sub(1);
        let src_w_usize: usize = src_w as usize;
        let has_radius: bool = radius.max_radius() > 0.0;
        let half_w: f32 = rect.get_width() * 0.5;
        let half_h: f32 = rect.get_height() * 0.5;
        let cx: f32 = rect.get_x() + half_w;
        let cy: f32 = rect.get_y() + half_h;
        let mut shaded: usize = 0;
        for py in y0..y1 {
            let Some(dst_row) = band.row_slice_mut(py) else {
                continue;
            };
            let v: f32 = (((py as f32) + 0.5 - rect.get_y()) * inv_h).clamp(0.0, 1.0);
            let sy: usize = ((v * (src_h as f32)).floor() as usize).min(max_sy);
            let row_off: usize = sy * src_w_usize * 4;
            for px in x0..x1 {
                let cov: f32 = if has_radius {
                    let dx: f32 = ((px as f32) + 0.5 - cx).abs();
                    let dy: f32 = ((py as f32) + 0.5 - cy).abs();
                    let cr: f32 = if (px as f32) + 0.5 < cx {
                        if (py as f32) + 0.5 < cy {
                            radius.get_top_left()
                        } else {
                            radius.get_bottom_left()
                        }
                    } else if (py as f32) + 0.5 < cy {
                        radius.get_top_right()
                    } else {
                        radius.get_bottom_right()
                    }
                    .min(half_w)
                    .min(half_h);
                    let qx: f32 = dx - (half_w - cr);
                    let qy: f32 = dy - (half_h - cr);
                    let sd: f32 = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - cr;
                    let edge: f32 = sdf_coverage(sd, aa);
                    if edge <= 0.0 {
                        continue;
                    }
                    edge * clamped_op
                } else {
                    clamped_op
                };
                let u: f32 = (((px as f32) + 0.5 - rect.get_x()) * inv_w).clamp(0.0, 1.0);
                let sx: usize = ((u * (src_w as f32)).floor() as usize).min(max_sx);
                let s_idx: usize = row_off + sx * 4;
                let d_idx: usize = (px as usize) * 4;
                if s_idx + 4 <= src_bytes.len() && d_idx + 4 <= dst_row.len() {
                    let src_px: [u8; 4] = [
                        src_bytes[s_idx],
                        src_bytes[s_idx + 1],
                        src_bytes[s_idx + 2],
                        src_bytes[s_idx + 3],
                    ];
                    let dst_px: &mut [u8; 4] =
                        &mut dst_row[d_idx..(d_idx + 4)].as_chunks_mut::<4>().0[0];
                    blend_rgba_pixel_with_cov(dst_px, src_px, cov);
                    shaded += 1;
                }
            }
        }
        shaded
    }

    /// Blits a decoded RGBA8 pixel slice into `band` with 1:1 scanline fast paths, reusable `x_lut` bilinear filtering, and corner-only SDF clipping.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical destination bounds.
    /// - `(u32, u32, &[u8])` - Source `(width, height, rgba_bytes)` tuple.
    /// - `CornerRadius` - Physical corner radii.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_rgba_bytes(
        band: &mut PixelBand<'_>,
        rect: Rect,
        source: (u32, u32, &[u8]),
        radius: CornerRadius,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        let (src_w, src_h, src_bytes): (u32, u32, &[u8]) = source;
        if src_w == 0 || src_h == 0 {
            return 0;
        }
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let half_w: f32 = rect.get_width() * 0.5;
        let half_h: f32 = rect.get_height() * 0.5;
        let cx: f32 = rect.get_x() + half_w;
        let cy: f32 = rect.get_y() + half_h;
        let inv_dst_w: f32 = 1.0 / rect.get_width().max(1.0);
        let inv_dst_h: f32 = 1.0 / rect.get_height().max(1.0);
        let use_bilinear: bool = aa != AntialiasingMode::None
            && ((rect.get_width() - (src_w as f32)).abs() > 0.5
                || (rect.get_height() - (src_h as f32)).abs() > 0.5);
        let has_radius: bool = radius.max_radius() > 0.0;
        let max_sx: usize = (src_w as usize).saturating_sub(1);
        let max_sy: usize = (src_h as usize).saturating_sub(1);
        let src_w_usize: usize = src_w as usize;
        let is_exact_1to1: bool = !use_bilinear
            && (rect.get_width() - (src_w as f32)).abs() <= 0.01
            && (rect.get_height() - (src_h as f32)).abs() <= 0.01
            && (rect.get_x() - rect.get_x().round()).abs() <= 0.01
            && (rect.get_y() - rect.get_y().round()).abs() <= 0.01;
        let rx0_i: i32 = rect.get_x().round() as i32;
        let ry0_i: i32 = rect.get_y().round() as i32;
        if is_exact_1to1
            && !has_radius
            && (x0 as i32) >= rx0_i
            && (x1 as i32) <= rx0_i + (src_w as i32)
            && (y0 as i32) >= ry0_i
            && (y1 as i32) <= ry0_i + (src_h as i32)
        {
            let span_w: usize = (x1 - x0) as usize;
            let src_x_off: usize = ((x0 as i32) - rx0_i) as usize;
            let dst_byte0: usize = (x0 as usize) * 4;
            let dst_byte1: usize = (x1 as usize) * 4;
            for pos_y in y0..y1 {
                let Some(dst_row) = band.row_slice_mut(pos_y) else {
                    continue;
                };
                let sy: usize = ((pos_y as i32) - ry0_i) as usize;
                let src_byte0: usize = (sy * src_w_usize + src_x_off) * 4;
                let src_byte1: usize = src_byte0 + span_w * 4;
                if src_byte1 <= src_bytes.len() && dst_byte1 <= dst_row.len() {
                    blit_1to1_rgba_span(
                        &src_bytes[src_byte0..src_byte1],
                        &mut dst_row[dst_byte0..dst_byte1],
                    );
                }
            }
            return span_w * ((y1 - y0) as usize);
        }
        if use_bilinear {
            let mut shaded: usize = 0;
            let ran_tls: bool = BAND_IMAGE_X_LUT
                .try_with(|cell: &RefCell<Vec<(usize, usize, u32)>>| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        shaded = Self::raster_image_bilinear_with_lut(
                            band,
                            rect,
                            (src_w, src_h, src_bytes),
                            (x0, y0, x1, y1),
                            radius,
                            aa,
                            &mut guard,
                        );
                    }
                })
                .is_ok();
            if !ran_tls {
                let mut fallback_lut: Vec<(usize, usize, u32)> =
                    Vec::with_capacity((x1 - x0) as usize);
                shaded = Self::raster_image_bilinear_with_lut(
                    band,
                    rect,
                    (src_w, src_h, src_bytes),
                    (x0, y0, x1, y1),
                    radius,
                    aa,
                    &mut fallback_lut,
                );
            }
            return shaded;
        }
        if !has_radius && (src_h as usize) * src_w_usize * 4 <= src_bytes.len() {
            let x0_u: usize = x0 as usize;
            let span_w: usize = (x1 - x0) as usize;
            let dst_b0: usize = x0_u * 4;
            let dst_b1: usize = (x1 as usize) * 4;
            let src_w_f: f32 = src_w as f32;
            let src_h_f: f32 = src_h as f32;
            let mut sx_arr_ok: bool = false;
            let _ran_tls_nn: bool = BAND_IMAGE_X_LUT
                .try_with(|cell: &RefCell<Vec<(usize, usize, u32)>>| {
                    if let Ok(mut lut) = cell.try_borrow_mut() {
                        lut.clear();
                        for pos_x in x0..x1 {
                            let tex_u: f32 =
                                (((pos_x as f32) + 0.5 - rect.get_x()) * inv_dst_w).clamp(0.0, 1.0);
                            let sx: usize = ((tex_u * src_w_f).floor() as usize).min(max_sx);
                            lut.push((sx, 0, 0));
                        }
                        let lut_ref: &[(usize, usize, u32)] = lut.as_slice();
                        let row_bytes_len: usize = src_w_usize * 4;
                        let mut cached_sy: usize = usize::MAX;
                        let mut cached_opaque: bool = false;
                        for coord_y in y0..y1 {
                            let Some(dst_row) = band.row_slice_mut(coord_y) else {
                                continue;
                            };
                            if dst_b1 > dst_row.len() {
                                continue;
                            }
                            let item_val: f32 = (((coord_y as f32) + 0.5 - rect.get_y())
                                * inv_dst_h)
                                .clamp(0.0, 1.0);
                            let sy: usize = ((item_val * src_h_f).floor() as usize).min(max_sy);
                            let r_off: usize = sy * row_bytes_len;
                            let row_slice: &[u8] = &src_bytes[r_off..(r_off + row_bytes_len)];
                            let is_op: bool = if sy == cached_sy {
                                cached_opaque
                            } else {
                                cached_sy = sy;
                                cached_opaque = is_rgba_slice_opaque(row_slice);
                                cached_opaque
                            };
                            let src_px: &[[u8; 4]] = row_slice.as_chunks::<4>().0;
                            let dst_px: &mut [[u8; 4]] =
                                dst_row[dst_b0..dst_b1].as_chunks_mut::<4>().0;
                            if is_op {
                                let sptr: *const [u8; 4] = src_px.as_ptr();
                                for (dp, &(sx, _, _)) in dst_px.iter_mut().zip(lut_ref.iter()) {
                                    // SAFETY: Every `sx` in `lut_ref` is clamped to `<= max_sx < src_px.len()`.
                                    *dp = unsafe { *sptr.add(sx) };
                                }
                            } else {
                                for (dp, &(sx, _, _)) in dst_px.iter_mut().zip(lut_ref.iter()) {
                                    blend_rgba_pixel_with_cov(dp, src_px[sx], 1.0);
                                }
                            }
                        }
                        sx_arr_ok = true;
                    }
                })
                .is_ok();
            if sx_arr_ok {
                return span_w * ((y1 - y0) as usize);
            }
        }
        let mut shaded: usize = 0;
        let r_max: f32 = if has_radius {
            radius.max_radius().min(half_w).min(half_h).max(0.0)
        } else {
            0.0
        };
        let ix0: u32 = ((rect.get_x() + 1.0).ceil().max(0.0) as u32).clamp(x0, x1);
        let ix1: u32 = ((rect.right() - 1.0).floor().max(0.0) as u32).clamp(ix0, x1);
        let iy0: u32 = ((rect.get_y() + r_max + 1.0).ceil().max(0.0) as u32).clamp(y0, y1);
        let iy1: u32 = ((rect.bottom() - r_max - 1.0).floor().max(0.0) as u32).clamp(iy0, y1);
        let can_1to1_interior: bool = is_exact_1to1
            && (ix0 as i32) >= rx0_i
            && (ix1 as i32) <= rx0_i + (src_w as i32)
            && (iy0 as i32) >= ry0_i
            && (iy1 as i32) <= ry0_i + (src_h as i32);
        for sample_y in y0..y1 {
            let Some(dst_row) = band.row_slice_mut(sample_y) else {
                continue;
            };
            let tex_v: f32 = (((sample_y as f32) + 0.5 - rect.get_y()) * inv_dst_h).clamp(0.0, 1.0);
            let py: f32 = (sample_y as f32) + 0.5 - cy;
            let sy: usize = ((tex_v * (src_h as f32)).floor() as usize).min(max_sy);
            let row: usize = sy * src_w_usize;
            if has_radius && can_1to1_interior && sample_y >= iy0 && sample_y < iy1 && ix0 < ix1 {
                let src_off: usize = (row + (((ix0 as i32) - rx0_i) as usize)) * 4;
                let span_bytes: usize = ((ix1 - ix0) as usize) * 4;
                let dst_off: usize = (ix0 as usize) * 4;
                if src_off + span_bytes <= src_bytes.len() && dst_off + span_bytes <= dst_row.len()
                {
                    blit_1to1_rgba_span(
                        &src_bytes[src_off..src_off + span_bytes],
                        &mut dst_row[dst_off..dst_off + span_bytes],
                    );
                }
                shaded += (ix1 - ix0) as usize;
                for coord_x in x0..ix0 {
                    let dist: f32 = ((coord_x as f32) + 0.5 - cx).abs() - half_w;
                    let cov: f32 = sdf_coverage(dist, aa);
                    if cov > 0.0 {
                        let bary_u: f32 =
                            (((coord_x as f32) + 0.5 - rect.get_x()) * inv_dst_w).clamp(0.0, 1.0);
                        let sx: usize = ((bary_u * (src_w as f32)).floor() as usize).min(max_sx);
                        let idx: usize = (row + sx) * 4;
                        if idx + 4 <= src_bytes.len() {
                            let off: usize = (coord_x as usize) * 4;
                            blend_rgba_pixel_with_cov(
                                &mut dst_row[off..off + 4],
                                [
                                    src_bytes[idx],
                                    src_bytes[idx + 1],
                                    src_bytes[idx + 2],
                                    src_bytes[idx + 3],
                                ],
                                cov,
                            );
                            shaded += 1;
                        }
                    }
                }
                for sample_x in ix1..x1 {
                    let dist: f32 = ((sample_x as f32) + 0.5 - cx).abs() - half_w;
                    let cov: f32 = sdf_coverage(dist, aa);
                    if cov > 0.0 {
                        let unit_u: f32 =
                            (((sample_x as f32) + 0.5 - rect.get_x()) * inv_dst_w).clamp(0.0, 1.0);
                        let sx: usize = ((unit_u * (src_w as f32)).floor() as usize).min(max_sx);
                        let idx: usize = (row + sx) * 4;
                        if idx + 4 <= src_bytes.len() {
                            let off: usize = (sample_x as usize) * 4;
                            blend_rgba_pixel_with_cov(
                                &mut dst_row[off..off + 4],
                                [
                                    src_bytes[idx],
                                    src_bytes[idx + 1],
                                    src_bytes[idx + 2],
                                    src_bytes[idx + 3],
                                ],
                                cov,
                            );
                            shaded += 1;
                        }
                    }
                }
                continue;
            }
            for value_x in x0..x1 {
                let cov: f32 = if has_radius {
                    let px: f32 = (value_x as f32) + 0.5 - cx;
                    let cr: f32 = quadrant_corner_radius(radius, px, py);
                    sdf_coverage(rounded_box_sdf(px, py, half_w, half_h, cr), aa)
                } else {
                    1.0
                };
                if cov <= 0.0 {
                    continue;
                }
                let upper_val: f32 =
                    (((value_x as f32) + 0.5 - rect.get_x()) * inv_dst_w).clamp(0.0, 1.0);
                let sx: usize = ((upper_val * (src_w as f32)).floor() as usize).min(max_sx);
                let idx: usize = (row + sx) * 4;
                if idx + 4 <= src_bytes.len() {
                    let off: usize = (value_x as usize) * 4;
                    blend_rgba_pixel_with_cov(
                        &mut dst_row[off..off + 4],
                        [
                            src_bytes[idx],
                            src_bytes[idx + 1],
                            src_bytes[idx + 2],
                            src_bytes[idx + 3],
                        ],
                        cov,
                    );
                    shaded += 1;
                }
            }
        }
        shaded
    }

    /// Rasterizes an anti-aliased line segment between `from` and `to` using oriented scanline X-bounds and squared-distance rejection.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Point` - Physical start point.
    /// - `Point` - Physical end point.
    /// - `Color` - Stroke color.
    /// - `f32` - Physical stroke width.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_line(
        band: &mut PixelBand<'_>,
        from: Point,
        to: Point,
        color: Color,
        width: f32,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        if color.get_alpha() == 0 {
            return 0;
        }
        let half_w: f32 = width * 0.5;
        let min_x: f32 = from.get_x().min(to.get_x()) - half_w - 1.0;
        let min_y: f32 = from.get_y().min(to.get_y()) - half_w - 1.0;
        let max_x: f32 = from.get_x().max(to.get_x()) + half_w + 1.0;
        let max_y: f32 = from.get_y().max(to.get_y()) + half_w + 1.0;
        let Some(vis) = Rect::new(min_x, min_y, max_x - min_x, max_y - min_y).intersect(clip)
        else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let fx0: f32 = from.get_x();
        let fy0: f32 = from.get_y();
        let dx: f32 = to.get_x() - fx0;
        let dy: f32 = to.get_y() - fy0;
        let len_sq: f32 = (dx * dx + dy * dy).max(1e-6);
        let inv_len_sq: f32 = 1.0 / len_sq;
        let outer_r: f32 = half_w + 0.9;
        let outer_r_sq: f32 = outer_r * outer_r;
        let inner_r: f32 = (half_w - 0.9).max(0.0);
        let inner_r_sq: f32 = inner_r * inner_r;
        let has_inner: bool = half_w > 0.9;
        let use_oriented_x: bool = dy.abs() > 1e-4;
        let slope_x_per_y: f32 = if use_oriented_x { dx / dy } else { 0.0 };
        let x_pad: f32 = if use_oriented_x {
            outer_r * (len_sq.sqrt() / dy.abs()) + 0.5
        } else {
            0.0
        };
        let base_alpha: f32 = (color.get_alpha() as f32) * (1.0 / 255.0);
        let lin_rgb: [f32; 3] = [
            SRGB_TO_LIN_LUT[color.get_red() as usize],
            SRGB_TO_LIN_LUT[color.get_green() as usize],
            SRGB_TO_LIN_LUT[color.get_blue() as usize],
        ];
        let mut shaded: usize = 0;
        for pos_y in y0..y1 {
            let py: f32 = (pos_y as f32) + 0.5;
            let py_off: f32 = py - fy0;
            let (row_x0, row_x1): (u32, u32) = if use_oriented_x {
                let x_center: f32 = fx0 + py_off * slope_x_per_y;
                let rx0: u32 = ((x_center - x_pad).floor().max(0.0) as u32).clamp(x0, x1);
                let rx1: u32 = ((x_center + x_pad).ceil().max(0.0) as u32).clamp(rx0, x1);
                (rx0, rx1)
            } else {
                (x0, x1)
            };
            if row_x0 >= row_x1 {
                continue;
            }
            let Some(row) = band.row_slice_mut(pos_y) else {
                continue;
            };
            let py_dy: f32 = py_off * dy;
            for pos_x in row_x0..row_x1 {
                let px: f32 = (pos_x as f32) + 0.5;
                let blend_factor: f32 = (((px - fx0) * dx + py_dy) * inv_len_sq).clamp(0.0, 1.0);
                let dpx: f32 = px - (fx0 + blend_factor * dx);
                let dpy: f32 = py - (fy0 + blend_factor * dy);
                let dist_sq: f32 = dpx * dpx + dpy * dpy;
                if dist_sq >= outer_r_sq {
                    continue;
                }
                let cov: f32 = if has_inner && dist_sq <= inner_r_sq {
                    1.0
                } else {
                    sdf_coverage(dist_sq.sqrt() - half_w, aa)
                };
                if cov > 0.0 {
                    blend_row_pixel_f32_precomputed(row, pos_x, color, lin_rgb, base_alpha * cov);
                    shaded += 1;
                }
            }
        }
        shaded
    }

    /// Rasterizes a two-stop radial gradient inside an SDF rounded rectangle using a stack-resident 256-entry Bayer-dithered LUT.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical bounds.
    /// - `RadialGradient` - Radial center, radius, and color stops.
    /// - `CornerRadius` - Physical corner radii.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_radial_gradient_rect(
        band: &mut PixelBand<'_>,
        rect: Rect,
        gradient: RadialGradient,
        radius: CornerRadius,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let lut: GradientColorLut = GradientColorLut::from_two_stops(
            gradient.get_inner_color(),
            gradient.get_outer_color(),
        );
        let opaque: bool = lut.is_fully_opaque();
        let half_w: f32 = rect.get_width() * 0.5;
        let half_h: f32 = rect.get_height() * 0.5;
        let box_cx: f32 = rect.get_x() + half_w;
        let box_cy: f32 = rect.get_y() + half_h;
        let grad_cx: f32 = rect.get_x() + rect.get_width() * gradient.get_center_x();
        let grad_cy: f32 = rect.get_y() + rect.get_height() * gradient.get_center_y();
        let grad_r: f32 =
            (rect.get_width().min(rect.get_height()) * gradient.get_radius().max(1e-4)).max(1e-4);
        let inv_r: f32 = 1.0 / grad_r;
        let r_max: f32 = radius.max_radius().min(half_w).min(half_h).max(0.0);
        let ix0: u32 = ((rect.get_x() + r_max + 1.0).ceil().max(0.0) as u32).clamp(x0, x1);
        let ix1: u32 = ((rect.right() - r_max - 1.0).floor().max(0.0) as u32).clamp(ix0, x1);
        let iy0: u32 = ((rect.get_y() + r_max + 1.0).ceil().max(0.0) as u32).clamp(y0, y1);
        let iy1: u32 = ((rect.bottom() - r_max - 1.0).floor().max(0.0) as u32).clamp(iy0, y1);
        let mut shaded: usize = 0;
        for pos_y in y0..y1 {
            let Some(row) = band.row_slice_mut(pos_y) else {
                continue;
            };
            let py_box: f32 = (pos_y as f32) + 0.5 - box_cy;
            let dy: f32 = (pos_y as f32) + 0.5 - grad_cy;
            let dy_sq: f32 = dy * dy;
            let y_term: f32 = ((pos_y as f32) + 0.5) * 0.005_837_15;
            let in_inner_y: bool = pos_y >= iy0 && pos_y < iy1;
            for pos_x in x0..x1 {
                let cov: f32 = if in_inner_y && pos_x >= ix0 && pos_x < ix1 {
                    1.0
                } else {
                    let px_box: f32 = (pos_x as f32) + 0.5 - box_cx;
                    gradient_rounded_pixel_coverage((px_box, py_box, half_w, half_h), radius, aa)
                };
                if cov <= 0.0 {
                    continue;
                }
                let dx: f32 = (pos_x as f32) + 0.5 - grad_cx;
                let t: f32 = ((dx * dx + dy_sq).sqrt() * inv_r).clamp(0.0, 1.0);
                let sample: Color = lut.sample_dithered(t, pos_x, pos_y);
                if opaque && cov >= 0.9995 {
                    let off: usize = (pos_x as usize) * 4;
                    if off + 4 <= row.len() {
                        row[off] = sample.get_red();
                        row[off + 1] = sample.get_green();
                        row[off + 2] = sample.get_blue();
                        row[off + 3] = 255;
                    }
                } else {
                    blend_gradient_row_pixel(row, pos_x, y_term, sample, cov);
                }
                shaded += 1;
            }
        }
        shaded
    }

    /// Rasterizes a two-stop angular conic gradient inside an SDF rounded rectangle using a stack-resident 256-entry Bayer-dithered LUT.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical bounds.
    /// - `ConicGradient` - Conic center, starting sweep angle, and color stops.
    /// - `CornerRadius` - Physical corner radii.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_conic_gradient_rect(
        band: &mut PixelBand<'_>,
        rect: Rect,
        gradient: ConicGradient,
        radius: CornerRadius,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let lut: GradientColorLut =
            GradientColorLut::from_two_stops(gradient.get_start_color(), gradient.get_end_color());
        let opaque: bool = lut.is_fully_opaque();
        let half_w: f32 = rect.get_width() * 0.5;
        let half_h: f32 = rect.get_height() * 0.5;
        let box_cx: f32 = rect.get_x() + half_w;
        let box_cy: f32 = rect.get_y() + half_h;
        let grad_cx: f32 = rect.get_x() + rect.get_width() * gradient.get_center_x();
        let grad_cy: f32 = rect.get_y() + rect.get_height() * gradient.get_center_y();
        let start_rad: f32 = gradient.get_start_angle_deg().to_radians();
        let inv_tau: f32 = 1.0 / TAU;
        let r_max: f32 = radius.max_radius().min(half_w).min(half_h).max(0.0);
        let ix0: u32 = ((rect.get_x() + r_max + 1.0).ceil().max(0.0) as u32).clamp(x0, x1);
        let ix1: u32 = ((rect.right() - r_max - 1.0).floor().max(0.0) as u32).clamp(ix0, x1);
        let iy0: u32 = ((rect.get_y() + r_max + 1.0).ceil().max(0.0) as u32).clamp(y0, y1);
        let iy1: u32 = ((rect.bottom() - r_max - 1.0).floor().max(0.0) as u32).clamp(iy0, y1);
        let mut shaded: usize = 0;
        for pos_y in y0..y1 {
            let Some(row) = band.row_slice_mut(pos_y) else {
                continue;
            };
            let py_box: f32 = (pos_y as f32) + 0.5 - box_cy;
            let dy: f32 = (pos_y as f32) + 0.5 - grad_cy;
            let y_term: f32 = ((pos_y as f32) + 0.5) * 0.005_837_15;
            let in_inner_y: bool = pos_y >= iy0 && pos_y < iy1;
            for pos_x in x0..x1 {
                let cov: f32 = if in_inner_y && pos_x >= ix0 && pos_x < ix1 {
                    1.0
                } else {
                    let px_box: f32 = (pos_x as f32) + 0.5 - box_cx;
                    gradient_rounded_pixel_coverage((px_box, py_box, half_w, half_h), radius, aa)
                };
                if cov <= 0.0 {
                    continue;
                }
                let dx: f32 = (pos_x as f32) + 0.5 - grad_cx;
                let clockwise_rad: f32 = (dx.atan2(-dy) - start_rad).rem_euclid(TAU);
                let t: f32 = (clockwise_rad * inv_tau).clamp(0.0, 1.0);
                let sample: Color = lut.sample_dithered(t, pos_x, pos_y);
                if opaque && cov >= 0.9995 {
                    let off: usize = (pos_x as usize) * 4;
                    if off + 4 <= row.len() {
                        row[off] = sample.get_red();
                        row[off + 1] = sample.get_green();
                        row[off + 2] = sample.get_blue();
                        row[off + 3] = 255;
                    }
                } else {
                    blend_gradient_row_pixel(row, pos_x, y_term, sample, cov);
                }
                shaded += 1;
            }
        }
        shaded
    }

    /// Rasterizes a repeating dashed anti-aliased line segment by delegating visible dash intervals to `raster_line`.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `(Point, Point)` - Physical `(from, to)` endpoints.
    /// - `Color` - Stroke color.
    /// - `f32` - Physical stroke width.
    /// - `StrokeDash` - Physical repeating dash pattern.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Total shaded pixel count across all emitted dashes.
    fn raster_dashed_line(
        band: &mut PixelBand<'_>,
        endpoints: (Point, Point),
        color: Color,
        width: f32,
        dash: StrokeDash,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        if color.get_alpha() == 0 {
            return 0;
        }
        let (from, to): (Point, Point) = endpoints;
        let mut shaded: usize = 0;
        let _: usize = dash.emit_segments(from, to, |seg_from: Point, seg_to: Point| {
            shaded = shaded.saturating_add(Self::raster_line(
                band, seg_from, seg_to, color, width, clip, aa,
            ));
        });
        shaded
    }

    /// Rasterizes an analytical SDF anti-aliased filled circle with LUT interior chord fills and tight 4x4 RGSS rim sampling.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Point` - Physical center point.
    /// - `f32` - Physical radius.
    /// - `Color` - Fill color.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_circle(
        band: &mut PixelBand<'_>,
        center: Point,
        radius: f32,
        color: Color,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        if radius <= 0.0 || color.get_alpha() == 0 {
            return 0;
        }
        let bounds: Rect = Rect::new(
            center.get_x() - radius - 1.0,
            center.get_y() - radius - 1.0,
            (radius + 1.0) * 2.0,
            (radius + 1.0) * 2.0,
        );
        let Some(vis) = bounds.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let outer_r: f32 = if aa == AntialiasingMode::None {
            radius + 0.5
        } else {
            radius + 0.65
        };
        let inner_r: f32 = if aa == AntialiasingMode::None {
            (radius - 0.5).max(0.0)
        } else {
            (radius - 0.65).max(0.0)
        };
        let outer_r2: f32 = outer_r * outer_r;
        let inner_r2: f32 = inner_r * inner_r;
        let r2: f32 = radius * radius;
        let cx: f32 = center.get_x();
        let cy: f32 = center.get_y();
        let base_alpha: f32 = (color.get_alpha() as f32) * (1.0 / 255.0);
        let lin_rgb: [f32; 3] = [
            SRGB_TO_LIN_LUT[color.get_red() as usize],
            SRGB_TO_LIN_LUT[color.get_green() as usize],
            SRGB_TO_LIN_LUT[color.get_blue() as usize],
        ];
        let interior_luts: Option<[[u8; 256]; 4]> = if color.get_alpha() < 255 && radius >= 12.0 {
            Some(build_linear_blend_luts(color))
        } else {
            None
        };
        let mut shaded: usize = 0;
        for pos_y in y0..y1 {
            let dy: f32 = (pos_y as f32) + 0.5 - cy;
            let dy2: f32 = dy * dy;
            if dy2 >= outer_r2 {
                continue;
            }
            let out_dx: f32 = (outer_r2 - dy2).sqrt();
            let row_x0: u32 = ((cx - out_dx).floor().max(0.0) as u32).clamp(x0, x1);
            let row_x1: u32 = ((cx + out_dx).ceil().max(0.0) as u32).clamp(row_x0, x1);
            if row_x0 >= row_x1 {
                continue;
            }
            if dy2 < inner_r2 && inner_r > 0.65 {
                let in_dx: f32 = (inner_r2 - dy2).sqrt();
                let in_x0: u32 = ((cx - in_dx).ceil().max(0.0) as u32).clamp(row_x0, row_x1);
                let in_x1: u32 = ((cx + in_dx).floor().max(0.0) as u32).clamp(in_x0, row_x1);
                if in_x0 < in_x1 {
                    if let Some(ref luts) = interior_luts {
                        band.fill_span_linear_luts(in_x0, in_x1, pos_y, luts);
                    } else {
                        band.fill_span_linear(in_x0, in_x1, pos_y, color);
                    }
                    shaded += (in_x1 - in_x0) as usize;
                }
                if (row_x0 < in_x0 || in_x1 < row_x1)
                    && let Some(row) = band.row_slice_mut(pos_y)
                {
                    for pos_x in row_x0..in_x0 {
                        let dx: f32 = (pos_x as f32) + 0.5 - cx;
                        let cov: f32 = if aa == AntialiasingMode::None {
                            if dx * dx + dy2 <= r2 { 1.0 } else { 0.0 }
                        } else {
                            circle_supersampled_coverage(dx, dy, radius)
                        };
                        if cov > 0.0 {
                            blend_row_pixel_f32_precomputed(
                                row,
                                pos_x,
                                color,
                                lin_rgb,
                                base_alpha * cov,
                            );
                            shaded += 1;
                        }
                    }
                    for coord_x in in_x1..row_x1 {
                        let dx: f32 = (coord_x as f32) + 0.5 - cx;
                        let cov: f32 = if aa == AntialiasingMode::None {
                            if dx * dx + dy2 <= r2 { 1.0 } else { 0.0 }
                        } else {
                            circle_supersampled_coverage(dx, dy, radius)
                        };
                        if cov > 0.0 {
                            blend_row_pixel_f32_precomputed(
                                row,
                                coord_x,
                                color,
                                lin_rgb,
                                base_alpha * cov,
                            );
                            shaded += 1;
                        }
                    }
                }
            } else if let Some(row) = band.row_slice_mut(pos_y) {
                for sample_x in row_x0..row_x1 {
                    let dx: f32 = (sample_x as f32) + 0.5 - cx;
                    let cov: f32 = if aa == AntialiasingMode::None {
                        if dx * dx + dy2 <= r2 { 1.0 } else { 0.0 }
                    } else {
                        circle_supersampled_coverage(dx, dy, radius)
                    };
                    if cov > 0.0 {
                        blend_row_pixel_f32_precomputed(
                            row,
                            sample_x,
                            color,
                            lin_rgb,
                            base_alpha * cov,
                        );
                        shaded += 1;
                    }
                }
            }
        }
        shaded
    }

    /// Solves the 1D horizontal interval `[s_min, s_max]` where all three linear edge distances satisfy `d_i(s) >= thresh`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Edge distances `[d0, d1, d2]` evaluated at scanline reference `px_base`.
    /// - `[f32; 3]` - Per-pixel horizontal edge distance steps `[a0, a1, a2]`.
    /// - `f32` - Distance threshold (`-0.86` for outer rim, `+0.86` for solid interior).
    /// - `f32` - Upper horizontal offset bound `(clip_x1 - clip_x0) as f32`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Active offset interval `(s_min, s_max)` (`s_min > s_max` when empty).
    #[inline(always)]
    #[must_use]
    fn solve_triangle_scanline_interval(
        d_base: [f32; 3],
        a_step: [f32; 3],
        thresh: f32,
        max_s: f32,
    ) -> (f32, f32) {
        let mut s_min: f32 = 0.0;
        let mut s_max: f32 = max_s;
        for idx in 0..3usize {
            let alpha_val: f32 = a_step[idx];
            let delta_val: f32 = d_base[idx];
            if alpha_val > 1e-6 {
                let bound: f32 = (thresh - delta_val) / alpha_val;
                if bound > s_min {
                    s_min = bound;
                }
            } else if alpha_val < -1e-6 {
                let bound: f32 = (thresh - delta_val) / alpha_val;
                if bound < s_max {
                    s_max = bound;
                }
            } else if delta_val < thresh {
                return (1.0, 0.0);
            }
        }
        (s_min, s_max)
    }

    /// Rasterizes a solid filled triangle using scanline edge-interval solving, LUT interior span fills, and edge-only 4x4 RGSS.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Point` - First physical vertex.
    /// - `Point` - Second physical vertex.
    /// - `Point` - Third physical vertex.
    /// - `Color` - Fill color.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_triangle(
        band: &mut PixelBand<'_>,
        p0: Point,
        p1: Point,
        p2: Point,
        color: Color,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        if color.get_alpha() == 0 {
            return 0;
        }
        let dx0: f32 = p1.get_x() - p0.get_x();
        let dy0: f32 = p1.get_y() - p0.get_y();
        let dx1: f32 = p2.get_x() - p1.get_x();
        let dy1: f32 = p2.get_y() - p1.get_y();
        let dx2: f32 = p0.get_x() - p2.get_x();
        let dy2: f32 = p0.get_y() - p2.get_y();
        let area: f32 = dx0 * (p2.get_y() - p0.get_y()) - dy0 * (p2.get_x() - p0.get_x());
        if area.abs() < 1e-5 {
            return 0;
        }
        let min_x: f32 = p0.get_x().min(p1.get_x()).min(p2.get_x()) - 1.0;
        let min_y: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y()) - 1.0;
        let max_x: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x()) + 1.0;
        let max_y: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y()) + 1.0;
        let Some(vis) = Rect::new(min_x, min_y, max_x - min_x, max_y - min_y).intersect(clip)
        else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let clip_x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let clip_x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if clip_x0 >= clip_x1 || y0 >= y1 {
            return 0;
        }
        if aa == AntialiasingMode::None {
            let edges: [(Point, Point); 3] = [(p0, p1), (p1, p2), (p2, p0)];
            let mut shaded: usize = 0;
            for pos_y in y0..y1 {
                let py: f32 = (pos_y as f32) + 0.5;
                let mut min_ix: f32 = f32::INFINITY;
                let mut max_ix: f32 = f32::NEG_INFINITY;
                for (alpha_val, blue_val) in edges.iter() {
                    let ay: f32 = alpha_val.get_y();
                    let by: f32 = blue_val.get_y();
                    if (ay <= py && by > py) || (by <= py && ay > py) {
                        let blend_factor: f32 = (py - ay) / (by - ay);
                        let ix: f32 = alpha_val.get_x()
                            + blend_factor * (blue_val.get_x() - alpha_val.get_x());
                        min_ix = min_ix.min(ix);
                        max_ix = max_ix.max(ix);
                    }
                }
                if min_ix <= max_ix {
                    let sx0: u32 = (min_ix.floor().max(0.0) as u32).clamp(clip_x0, clip_x1);
                    let sx1: u32 = (max_ix.ceil().max(0.0) as u32).clamp(clip_x0, clip_x1);
                    if sx0 < sx1 {
                        band.fill_span_linear(sx0, sx1, pos_y, color);
                        shaded += (sx1 - sx0) as usize;
                    }
                }
            }
            return shaded;
        }
        let sign: f32 = if area > 0.0 { 1.0 } else { -1.0 };
        let inv_l0: f32 = sign / dx0.hypot(dy0).max(1e-5);
        let inv_l1: f32 = sign / dx1.hypot(dy1).max(1e-5);
        let inv_l2: f32 = sign / dx2.hypot(dy2).max(1e-5);
        let a_step: [f32; 3] = [-dy0 * inv_l0, -dy1 * inv_l1, -dy2 * inv_l2];
        let b_step: [f32; 3] = [dx0 * inv_l0, dx1 * inv_l1, dx2 * inv_l2];
        let base_alpha: f32 = (color.get_alpha() as f32) * (1.0 / 255.0);
        let lin_rgb: [f32; 3] = [
            SRGB_TO_LIN_LUT[color.get_red() as usize],
            SRGB_TO_LIN_LUT[color.get_green() as usize],
            SRGB_TO_LIN_LUT[color.get_blue() as usize],
        ];
        let interior_luts: Option<[[u8; 256]; 4]> =
            if color.get_alpha() < 255 && (area.abs() * 0.5) >= 256.0 {
                Some(build_linear_blend_luts(color))
            } else {
                None
            };
        let px_base: f32 = (clip_x0 as f32) + 0.5;
        let max_s: f32 = (clip_x1 - clip_x0) as f32;
        let py_start: f32 = (y0 as f32) + 0.5;
        let mut d_row: [f32; 3] = [
            (dx0 * (py_start - p0.get_y()) - dy0 * (px_base - p0.get_x())) * inv_l0,
            (dx1 * (py_start - p1.get_y()) - dy1 * (px_base - p1.get_x())) * inv_l1,
            (dx2 * (py_start - p2.get_y()) - dy2 * (px_base - p2.get_x())) * inv_l2,
        ];
        let edge_deltas: [(f32, f32); 3] = [(dx0, dy0), (dx1, dy1), (dx2, dy2)];
        let verts: (Point, Point, Point) = (p0, p1, p2);
        let mut shaded: usize = 0;
        for coord_y in y0..y1 {
            let py: f32 = (coord_y as f32) + 0.5;
            let (out_min, out_max): (f32, f32) =
                Self::solve_triangle_scanline_interval(d_row, a_step, -0.86, max_s);
            if out_min <= out_max {
                let k_out0: u32 = out_min.floor().max(0.0) as u32;
                let k_out1: u32 = (out_max.ceil().max(0.0) as u32).saturating_add(1);
                let row_x0: u32 = clip_x0.saturating_add(k_out0).clamp(clip_x0, clip_x1);
                let row_x1: u32 = clip_x0.saturating_add(k_out1).clamp(row_x0, clip_x1);
                if row_x0 < row_x1 {
                    let (in_min, in_max): (f32, f32) =
                        Self::solve_triangle_scanline_interval(d_row, a_step, 0.86, max_s);
                    let (in_x0, in_x1): (u32, u32) = if in_min <= in_max && in_max >= 0.0 {
                        let k_in0: u32 = in_min.ceil().max(0.0) as u32;
                        let k_in1: u32 = (in_max.floor().max(0.0) as u32).saturating_add(1);
                        let ix0: u32 = clip_x0.saturating_add(k_in0).clamp(row_x0, row_x1);
                        let ix1: u32 = clip_x0.saturating_add(k_in1).clamp(ix0, row_x1);
                        (ix0, ix1)
                    } else {
                        (row_x1, row_x1)
                    };
                    if in_x0 < in_x1 {
                        if let Some(ref luts) = interior_luts {
                            band.fill_span_linear_luts(in_x0, in_x1, coord_y, luts);
                        } else {
                            band.fill_span_linear(in_x0, in_x1, coord_y, color);
                        }
                        shaded += (in_x1 - in_x0) as usize;
                    }
                    if (row_x0 < in_x0 || in_x1 < row_x1)
                        && let Some(row) = band.row_slice_mut(coord_y)
                    {
                        let mut rim_spans: [(u32, u32); 2] = [(row_x0, in_x0), (in_x1, row_x1)];
                        if in_x0 >= in_x1 {
                            rim_spans = [(row_x0, row_x1), (row_x1, row_x1)];
                        }
                        for (sx0, sx1) in rim_spans.into_iter() {
                            if sx0 >= sx1 {
                                continue;
                            }
                            let s0: f32 = (sx0 - clip_x0) as f32;
                            let mut d0: f32 = d_row[0] + a_step[0] * s0;
                            let mut d1: f32 = d_row[1] + a_step[1] * s0;
                            let mut d2: f32 = d_row[2] + a_step[2] * s0;
                            for pos_x in sx0..sx1 {
                                if d0 >= -0.85 && d1 >= -0.85 && d2 >= -0.85 {
                                    if d0 > 0.85 && d1 > 0.85 && d2 > 0.85 {
                                        blend_row_pixel_linear_precomputed(
                                            row, pos_x, color, lin_rgb,
                                        );
                                        shaded += 1;
                                    } else {
                                        let px: f32 = (pos_x as f32) + 0.5;
                                        let cov: f32 = triangle_supersampled_coverage_precomputed(
                                            (px, py),
                                            verts,
                                            edge_deltas,
                                            sign,
                                        );
                                        if cov >= 0.999 {
                                            blend_row_pixel_linear_precomputed(
                                                row, pos_x, color, lin_rgb,
                                            );
                                            shaded += 1;
                                        } else if cov > 0.0 {
                                            blend_row_pixel_f32_precomputed(
                                                row,
                                                pos_x,
                                                color,
                                                lin_rgb,
                                                base_alpha * cov,
                                            );
                                            shaded += 1;
                                        }
                                    }
                                }
                                d0 += a_step[0];
                                d1 += a_step[1];
                                d2 += a_step[2];
                            }
                        }
                    }
                }
            }
            d_row[0] += b_step[0];
            d_row[1] += b_step[1];
            d_row[2] += b_step[2];
        }
        shaded
    }

    /// Blits a bilinearly filtered sprite scanline with multiplicative `tint` using precomputed 8.8 LUTs.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize, u32, u32)` - Vertical row parameters `(row0_px, row1_px, wy_256, iwy_256)`.
    /// - `usize` - Starting destination X pixel coordinate within `dst_row`.
    /// - `&[(usize, usize, u32)]` - Horizontal sample LUT slice `(sx0, sx1, wx_256)`.
    /// - `&[u8]` - Source RGBA8 sprite sheet buffer.
    /// - `&mut [u8]` - Destination framebuffer row slice.
    /// - `Color` - Multiplicative tint RGBA color.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of non-transparent sprite pixels shaded.
    #[inline(always)]
    fn blit_sprite_span_tinted(
        y_params: (usize, usize, u32, u32),
        dst_x0: usize,
        x_lut: &[(usize, usize, u32)],
        src_bytes: &[u8],
        dst_row: &mut [u8],
        tint: Color,
    ) -> usize {
        let (row0, row1, wy, iwy): (usize, usize, u32, u32) = y_params;
        let span_bytes_start: usize = dst_x0 * 4;
        let span_bytes_end: usize = (dst_x0 + x_lut.len()) * 4;
        if span_bytes_end > dst_row.len() {
            return 0;
        }
        let dst_chunks: &mut [[u8; 4]] = dst_row[span_bytes_start..span_bytes_end]
            .as_chunks_mut::<4>()
            .0;
        let src_len: usize = src_bytes.len();
        let transform_val: u32 = tint.get_red() as u32;
        let tg: u32 = tint.get_green() as u32;
        let tb: u32 = tint.get_blue() as u32;
        let ta: u32 = tint.get_alpha() as u32;
        let mut shaded: usize = 0;
        if wy == 0 {
            for (dp, &(sx0, sx1, wx)) in dst_chunks.iter_mut().zip(x_lut.iter()) {
                let i0: usize = (row0 + sx0) * 4;
                let i1: usize = (row0 + sx1) * 4;
                if i1 + 4 > src_len {
                    continue;
                }
                let iwx: u32 = 256 - wx;
                let a0: u32 = src_bytes[i0 + 3] as u32;
                let a1: u32 = src_bytes[i1 + 3] as u32;
                let (sr_raw, sg_raw, sb_raw, sa_raw): (u32, u32, u32, u32) = if (a0 & a1) == 255 {
                    (
                        ((src_bytes[i0] as u32) * iwx + (src_bytes[i1] as u32) * wx + 128) >> 8,
                        ((src_bytes[i0 + 1] as u32) * iwx + (src_bytes[i1 + 1] as u32) * wx + 128)
                            >> 8,
                        ((src_bytes[i0 + 2] as u32) * iwx + (src_bytes[i1 + 2] as u32) * wx + 128)
                            >> 8,
                        255,
                    )
                } else {
                    let aw0: u32 = a0 * iwx;
                    let aw1: u32 = a1 * wx;
                    let a_sum: u32 = aw0 + aw1;
                    let a_out: u32 = (a_sum + 128) >> 8;
                    if a_out == 0 || a_sum == 0 {
                        continue;
                    }
                    let half_a: u32 = a_sum >> 1;
                    (
                        (((src_bytes[i0] as u32) * aw0 + (src_bytes[i1] as u32) * aw1 + half_a)
                            / a_sum)
                            .min(255),
                        (((src_bytes[i0 + 1] as u32) * aw0
                            + (src_bytes[i1 + 1] as u32) * aw1
                            + half_a)
                            / a_sum)
                            .min(255),
                        (((src_bytes[i0 + 2] as u32) * aw0
                            + (src_bytes[i1 + 2] as u32) * aw1
                            + half_a)
                            / a_sum)
                            .min(255),
                        a_out,
                    )
                };
                let rr: u32 = sr_raw * transform_val + 128;
                let gg: u32 = sg_raw * tg + 128;
                let bb: u32 = sb_raw * tb + 128;
                let aa_v: u32 = sa_raw * ta + 128;
                let red_val: u32 = (rr + (rr >> 8)) >> 8;
                let green_val: u32 = (gg + (gg >> 8)) >> 8;
                let blue_val: u32 = (bb + (bb >> 8)) >> 8;
                let alpha_val: u32 = (aa_v + (aa_v >> 8)) >> 8;
                if alpha_val == 255 {
                    dp[0] = red_val as u8;
                    dp[1] = green_val as u8;
                    dp[2] = blue_val as u8;
                    dp[3] = 255;
                } else if alpha_val > 0 {
                    let inv_a: u32 = 255 - alpha_val;
                    let vr: u32 = red_val * alpha_val + (dp[0] as u32) * inv_a + 128;
                    let vg: u32 = green_val * alpha_val + (dp[1] as u32) * inv_a + 128;
                    let vb: u32 = blue_val * alpha_val + (dp[2] as u32) * inv_a + 128;
                    let va: u32 = (dp[3] as u32) * inv_a + 128;
                    dp[0] = ((vr + (vr >> 8)) >> 8) as u8;
                    dp[1] = ((vg + (vg >> 8)) >> 8) as u8;
                    dp[2] = ((vb + (vb >> 8)) >> 8) as u8;
                    dp[3] = (alpha_val + ((va + (va >> 8)) >> 8)).min(255) as u8;
                }
                shaded += 1;
            }
            return shaded;
        }
        for (dp, &(sx0, sx1, wx)) in dst_chunks.iter_mut().zip(x_lut.iter()) {
            let i00: usize = (row0 + sx0) * 4;
            let i10: usize = (row0 + sx1) * 4;
            let i01: usize = (row1 + sx0) * 4;
            let i11: usize = (row1 + sx1) * 4;
            if i11 + 4 > src_len {
                continue;
            }
            let iwx: u32 = 256 - wx;
            let w00: u32 = iwx * iwy;
            let w10: u32 = wx * iwy;
            let w01: u32 = iwx * wy;
            let w11: u32 = wx * wy;
            let a00: u32 = src_bytes[i00 + 3] as u32;
            let a10: u32 = src_bytes[i10 + 3] as u32;
            let a01: u32 = src_bytes[i01 + 3] as u32;
            let a11: u32 = src_bytes[i11 + 3] as u32;
            let (sr_raw, sg_raw, sb_raw, sa_raw): (u32, u32, u32, u32) =
                if (a00 & a10 & a01 & a11) == 255 {
                    (
                        ((src_bytes[i00] as u32) * w00
                            + (src_bytes[i10] as u32) * w10
                            + (src_bytes[i01] as u32) * w01
                            + (src_bytes[i11] as u32) * w11
                            + 32768)
                            >> 16,
                        ((src_bytes[i00 + 1] as u32) * w00
                            + (src_bytes[i10 + 1] as u32) * w10
                            + (src_bytes[i01 + 1] as u32) * w01
                            + (src_bytes[i11 + 1] as u32) * w11
                            + 32768)
                            >> 16,
                        ((src_bytes[i00 + 2] as u32) * w00
                            + (src_bytes[i10 + 2] as u32) * w10
                            + (src_bytes[i01 + 2] as u32) * w01
                            + (src_bytes[i11 + 2] as u32) * w11
                            + 32768)
                            >> 16,
                        255,
                    )
                } else {
                    let aw00: u64 = (a00 as u64) * (w00 as u64);
                    let aw10: u64 = (a10 as u64) * (w10 as u64);
                    let aw01: u64 = (a01 as u64) * (w01 as u64);
                    let aw11: u64 = (a11 as u64) * (w11 as u64);
                    let a_sum: u64 = aw00 + aw10 + aw01 + aw11;
                    let a_out: u32 = ((a_sum + 32768) >> 16) as u32;
                    if a_out == 0 || a_sum == 0 {
                        continue;
                    }
                    let half_a: u64 = a_sum >> 1;
                    (
                        ((((src_bytes[i00] as u64) * aw00
                            + (src_bytes[i10] as u64) * aw10
                            + (src_bytes[i01] as u64) * aw01
                            + (src_bytes[i11] as u64) * aw11
                            + half_a)
                            / a_sum)
                            .min(255)) as u32,
                        ((((src_bytes[i00 + 1] as u64) * aw00
                            + (src_bytes[i10 + 1] as u64) * aw10
                            + (src_bytes[i01 + 1] as u64) * aw01
                            + (src_bytes[i11 + 1] as u64) * aw11
                            + half_a)
                            / a_sum)
                            .min(255)) as u32,
                        ((((src_bytes[i00 + 2] as u64) * aw00
                            + (src_bytes[i10 + 2] as u64) * aw10
                            + (src_bytes[i01 + 2] as u64) * aw01
                            + (src_bytes[i11 + 2] as u64) * aw11
                            + half_a)
                            / a_sum)
                            .min(255)) as u32,
                        a_out,
                    )
                };
            let rr: u32 = sr_raw * transform_val + 128;
            let gg: u32 = sg_raw * tg + 128;
            let bb: u32 = sb_raw * tb + 128;
            let aa_v: u32 = sa_raw * ta + 128;
            let radius_val: u32 = (rr + (rr >> 8)) >> 8;
            let geometry_val: u32 = (gg + (gg >> 8)) >> 8;
            let byte_val: u32 = (bb + (bb >> 8)) >> 8;
            let first_val: u32 = (aa_v + (aa_v >> 8)) >> 8;
            if first_val == 255 {
                dp[0] = radius_val as u8;
                dp[1] = geometry_val as u8;
                dp[2] = byte_val as u8;
                dp[3] = 255;
            } else if first_val > 0 {
                let inv_a: u32 = 255 - first_val;
                let vr: u32 = radius_val * first_val + (dp[0] as u32) * inv_a + 128;
                let vg: u32 = geometry_val * first_val + (dp[1] as u32) * inv_a + 128;
                let vb: u32 = byte_val * first_val + (dp[2] as u32) * inv_a + 128;
                let va: u32 = (dp[3] as u32) * inv_a + 128;
                dp[0] = ((vr + (vr >> 8)) >> 8) as u8;
                dp[1] = ((vg + (vg >> 8)) >> 8) as u8;
                dp[2] = ((vb + (vb >> 8)) >> 8) as u8;
                dp[3] = (first_val + ((va + (va >> 8)) >> 8)).min(255) as u8;
            }
            shaded += 1;
        }
        shaded
    }

    /// Executes `raster_sprite_region` using reusable horizontal fixed-point sample buffer `x_lut`.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `(Rect, Rect)` - Tuple `(dst_rect, src_rect)` in physical/source pixels.
    /// - `(u32, u32, &[u8])` - Source sprite sheet `(buf_w, buf_h, src_bytes)`.
    /// - `(u32, u32, u32, u32)` - Clipped visible bounds `(x0, y0, x1, y1)`.
    /// - `Color` - Multiplicative tint color.
    /// - `bool` - Whether bilinear filtering is active.
    /// - `&mut Vec<(usize, usize, u32)>` - Reusable horizontal LUT scratch buffer.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of shaded sprite pixels.
    fn raster_sprite_region_with_lut(
        band: &mut PixelBand<'_>,
        rects: (Rect, Rect),
        src_info: (u32, u32, &[u8]),
        bounds: (u32, u32, u32, u32),
        tint: Color,
        use_bilinear: bool,
        x_lut: &mut Vec<(usize, usize, u32)>,
    ) -> usize {
        let (rect, src_rect): (Rect, Rect) = rects;
        let (buf_w, buf_h, src_bytes): (u32, u32, &[u8]) = src_info;
        let (x0, y0, x1, y1): (u32, u32, u32, u32) = bounds;
        let inv_w: f32 = 1.0 / rect.get_width().max(1.0);
        let inv_h: f32 = 1.0 / rect.get_height().max(1.0);
        let untinted: bool = tint == COLOR_WHITE;
        let max_sx: u32 = ((src_rect.right().ceil() as u32).saturating_sub(1)).min(buf_w - 1);
        let max_sy: u32 = ((src_rect.bottom().ceil() as u32).saturating_sub(1)).min(buf_h - 1);
        let min_sx: u32 = (src_rect.get_x().floor().max(0.0) as u32).min(max_sx);
        let min_sy: u32 = (src_rect.get_y().floor().max(0.0) as u32).min(max_sy);
        let buf_w_usize: usize = buf_w as usize;
        let rect_x: f32 = rect.get_x();
        let rect_y: f32 = rect.get_y();
        let src_x: f32 = src_rect.get_x();
        let src_y: f32 = src_rect.get_y();
        let src_w: f32 = src_rect.get_width();
        let src_h: f32 = src_rect.get_height();
        let min_sx_f: f32 = min_sx as f32;
        let max_sx_f: f32 = max_sx as f32;
        let min_sy_f: f32 = min_sy as f32;
        let max_sy_f: f32 = max_sy as f32;
        x_lut.clear();
        for pos_x in x0..x1 {
            let tex_u: f32 = (((pos_x as f32) + 0.5 - rect_x) * inv_w).clamp(0.0, 1.0);
            let fx: f32 = (src_x + tex_u * src_w - 0.5).clamp(min_sx_f, max_sx_f);
            let sx0: u32 = (fx.floor() as u32).clamp(min_sx, max_sx);
            let sx1: u32 = if use_bilinear {
                (sx0 + 1).min(max_sx)
            } else {
                sx0
            };
            let wx: u32 = if use_bilinear {
                ((fx - (sx0 as f32)) * 256.0).round().clamp(0.0, 256.0) as u32
            } else {
                0
            };
            x_lut.push((sx0 as usize, sx1 as usize, wx));
        }
        let x_lut_ref: &[(usize, usize, u32)] = x_lut.as_slice();
        let x0_u: usize = x0 as usize;
        let mut shaded: usize = 0;
        for pos_y in y0..y1 {
            let Some(dst_row) = band.row_slice_mut(pos_y) else {
                continue;
            };
            let item_val: f32 = (((pos_y as f32) + 0.5 - rect_y) * inv_h).clamp(0.0, 1.0);
            let fy: f32 = (src_y + item_val * src_h - 0.5).clamp(min_sy_f, max_sy_f);
            let sy0: u32 = (fy.floor() as u32).clamp(min_sy, max_sy);
            let sy1: u32 = if use_bilinear {
                (sy0 + 1).min(max_sy)
            } else {
                sy0
            };
            let wy: u32 = if use_bilinear {
                ((fy - (sy0 as f32)) * 256.0).round().clamp(0.0, 256.0) as u32
            } else {
                0
            };
            let y_params: (usize, usize, u32, u32) = (
                (sy0 as usize) * buf_w_usize,
                (sy1 as usize) * buf_w_usize,
                wy,
                256 - wy,
            );
            if untinted {
                shaded += Self::blit_bilinear_span_precomputed(
                    y_params, x0_u, x_lut_ref, src_bytes, dst_row,
                );
            } else {
                shaded += Self::blit_sprite_span_tinted(
                    y_params, x0_u, x_lut_ref, src_bytes, dst_row, tint,
                );
            }
        }
        shaded
    }

    /// Blits a cropped sub-rectangle of an `ImageBuffer` sprite sheet into `band` with fixed-point `x_lut` filtering and optional tint.
    ///
    /// # Arguments
    ///
    /// - `&mut PixelBand<'_>` - Target pixel band.
    /// - `Rect` - Physical destination bounds.
    /// - `&ImageBuffer` - Source sprite-sheet RGBA8 buffer.
    /// - `Rect` - Source pixel sub-rectangle.
    /// - `Color` - Multiplicative tint color.
    /// - `Rect` - Active clip bounds.
    /// - `AntialiasingMode` - Active AA policy.
    ///
    /// # Returns
    ///
    /// - `usize` - Shaded pixel count.
    fn raster_sprite_region(
        band: &mut PixelBand<'_>,
        rect: Rect,
        buffer: &ImageBuffer,
        src_rect: Rect,
        tint: Color,
        clip: Rect,
        aa: AntialiasingMode,
    ) -> usize {
        if buffer.get_width() == 0
            || buffer.get_height() == 0
            || tint.get_alpha() == 0
            || src_rect.get_width() <= 0.0
            || src_rect.get_height() <= 0.0
        {
            return 0;
        }
        let Some(vis) = rect.intersect(clip) else {
            return 0;
        };
        let fb_w: u32 = band.width();
        let band_y0: u32 = band.y_offset();
        let band_y1: u32 = band.y_end();
        let x0: u32 = (vis.get_x().floor().max(0.0) as u32).min(fb_w);
        let y0: u32 = (vis.get_y().floor().max(0.0) as u32).clamp(band_y0, band_y1);
        let x1: u32 = (vis.right().ceil().max(0.0) as u32).min(fb_w);
        let y1: u32 = (vis.bottom().ceil().max(0.0) as u32).clamp(band_y0, band_y1);
        if x0 >= x1 || y0 >= y1 {
            return 0;
        }
        let buf_w: u32 = buffer.get_width();
        let buf_h: u32 = buffer.get_height();
        let src_bytes: &[u8] = buffer.get_pixels();
        let use_bilinear: bool = aa != AntialiasingMode::None
            && ((rect.get_width() - src_rect.get_width()).abs() > 0.5
                || (rect.get_height() - src_rect.get_height()).abs() > 0.5);
        if !use_bilinear
            && tint == COLOR_WHITE
            && (rect.get_width() - src_rect.get_width()).abs() <= 0.01
            && (rect.get_height() - src_rect.get_height()).abs() <= 0.01
            && (rect.get_x() - rect.get_x().round()).abs() <= 0.01
            && (rect.get_y() - rect.get_y().round()).abs() <= 0.01
            && (src_rect.get_x() - src_rect.get_x().round()).abs() <= 0.01
            && (src_rect.get_y() - src_rect.get_y().round()).abs() <= 0.01
        {
            let rx0_i: i32 = rect.get_x().round() as i32;
            let ry0_i: i32 = rect.get_y().round() as i32;
            let sx0_i: i32 = src_rect.get_x().round() as i32;
            let sy0_i: i32 = src_rect.get_y().round() as i32;
            let span_w: usize = (x1 - x0) as usize;
            let src_x0_i: i32 = sx0_i + ((x0 as i32) - rx0_i);
            let src_y0_i: i32 = sy0_i + ((y0 as i32) - ry0_i);
            let src_y1_i: i32 = sy0_i + ((y1 as i32) - ry0_i);
            if src_x0_i >= 0
                && src_x0_i + (span_w as i32) <= (buf_w as i32)
                && src_y0_i >= 0
                && src_y1_i <= (buf_h as i32)
            {
                let buf_w_u: usize = buf_w as usize;
                let dst_b0: usize = (x0 as usize) * 4;
                let dst_b1: usize = (x1 as usize) * 4;
                let src_x0_u: usize = src_x0_i as usize;
                for pos_y in y0..y1 {
                    let Some(dst_row) = band.row_slice_mut(pos_y) else {
                        continue;
                    };
                    let sy: usize = (sy0_i + ((pos_y as i32) - ry0_i)) as usize;
                    let src_b0: usize = (sy * buf_w_u + src_x0_u) * 4;
                    let src_b1: usize = src_b0 + span_w * 4;
                    if src_b1 <= src_bytes.len() && dst_b1 <= dst_row.len() {
                        blit_1to1_rgba_span(
                            &src_bytes[src_b0..src_b1],
                            &mut dst_row[dst_b0..dst_b1],
                        );
                    }
                }
                return span_w * ((y1 - y0) as usize);
            }
        }
        let mut shaded: usize = 0;
        let ran_tls: bool = BAND_IMAGE_X_LUT
            .try_with(|cell: &RefCell<Vec<(usize, usize, u32)>>| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    shaded = Self::raster_sprite_region_with_lut(
                        band,
                        (rect, src_rect),
                        (buf_w, buf_h, src_bytes),
                        (x0, y0, x1, y1),
                        tint,
                        use_bilinear,
                        &mut guard,
                    );
                }
            })
            .is_ok();
        if !ran_tls {
            let mut fallback_lut: Vec<(usize, usize, u32)> = Vec::with_capacity((x1 - x0) as usize);
            shaded = Self::raster_sprite_region_with_lut(
                band,
                (rect, src_rect),
                (buf_w, buf_h, src_bytes),
                (x0, y0, x1, y1),
                tint,
                use_bilinear,
                &mut fallback_lut,
            );
        }
        shaded
    }
}

/// Extended static associated API wrappers on `SoftwareRenderer`.
impl SoftwareRenderer {
    /// Evaluates Interleaved Gradient Noise (IGN) in `[-0.5, 0.5]` to dither 8-bit shadows and gradients without visible banding.
    ///
    /// # Arguments
    ///
    /// - `u32` - Physical pixel X coordinate.
    /// - `u32` - Physical pixel Y coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Centered high-frequency dither value in `[-0.5, 0.5]`.
    #[must_use]
    pub fn interleaved_gradient_noise(pos_x: u32, pos_y: u32) -> f32 {
        interleaved_gradient_noise(pos_x, pos_y)
    }

    /// Evaluates the true 2D analytical Gaussian shadow falloff `0.5 * erfc(dist / (sigma * sqrt(2)))`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Signed distance from the shadow caster box in physical pixels.
    /// - `f32` - Gaussian standard deviation `sigma` in physical pixels.
    ///
    /// # Returns
    ///
    /// - `f32` - Smooth $C^\infty$ shadow opacity multiplier in `[0.0, 1.0]`.
    #[must_use]
    pub fn gaussian_shadow_falloff(dist: f32, sigma: f32) -> f32 {
        gaussian_shadow_falloff(dist, sigma)
    }

    /// Evaluates 4x4 rotated-grid supersampled coverage for a triangle at physical pixel `(px, py)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Pixel center X coordinate.
    /// - `f32` - Pixel center Y coordinate.
    /// - `Point` - First triangle vertex.
    /// - `Point` - Second triangle vertex.
    /// - `Point` - Third triangle vertex.
    ///
    /// # Returns
    ///
    /// - `f32` - Subpixel coverage in `[0.0, 1.0]`.
    #[must_use]
    pub fn triangle_supersampled_coverage(
        px: f32,
        py: f32,
        p0: Point,
        p1: Point,
        p2: Point,
    ) -> f32 {
        triangle_supersampled_coverage(px, py, p0, p1, p2)
    }

    /// Composites a rounded rectangle's fill and concentric border cleanly into a single RGBA sample with zero seam bleed.
    ///
    /// # Arguments
    ///
    /// - `Color` - Interior fill color.
    /// - `Color` - Concentric border stroke color.
    /// - `f32` - Outer shape smoothstep coverage in `[0.0, 1.0]`.
    /// - `f32` - Inner fill smoothstep coverage in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Color` - Premultiplication-free blended RGBA pixel sample ready for framebuffer alpha blending.
    #[must_use]
    pub fn composite_fill_and_border(
        fill: Color,
        border: Color,
        outer_cov: f32,
        inner_cov: f32,
    ) -> Color {
        composite_fill_and_border(fill, border, outer_cov, inner_cov)
    }

    /// Applies the canonical 5-tap FXAA pass matching the GPU UI uber-shaders (`WGSL`/`MSL`/`GLSL`/`HLSL` `kind == 7u`) for external/3D RGBA8 surfaces (`>= 64x64`).
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Tightly packed input RGBA8 pixel bytes (`width * height * 4`).
    /// - `u32` - Surface width in physical pixels.
    /// - `u32` - Surface height in physical pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - FXAA-filtered RGBA8 surface bytes matching GPU external-texture sampling.
    #[must_use]
    pub fn apply_fxaa_5tap_srgb(src: &[u8], width: u32, height: u32) -> Vec<u8> {
        apply_fxaa_5tap_srgb_buffer(src, width, height)
    }

    /// Applies the canonical 5-tap FXAA pass into a caller-owned reusable buffer `out`, avoiding per-frame allocations on external/3D surfaces (`>= 64x64`).
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Tightly packed input RGBA8 pixel bytes (`width * height * 4`).
    /// - `u32` - Surface width in physical pixels.
    /// - `u32` - Surface height in physical pixels.
    /// - `&mut Vec<u8>` - Reusable destination RGBA8 buffer overwritten with filtered pixels.
    pub fn apply_fxaa_5tap_srgb_into(src: &[u8], width: u32, height: u32, out: &mut Vec<u8>) {
        apply_fxaa_5tap_srgb_into(src, width, height, out);
    }

    /// Returns `true` when the unified background `EngineWorkerPool` has completed asynchronous post-Frame-1 warm-up.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when worker threads are ready for lock-free dispatch.
    #[must_use]
    pub fn is_band_worker_pool_ready() -> bool {
        is_band_worker_pool_ready()
    }

    /// Returns the current adaptive worker spin iteration limit (`~3072` during active motion, `0` when idle).
    ///
    /// # Returns
    ///
    /// - `u32` - Active adaptive spin iteration count.
    #[must_use]
    pub fn band_worker_active_spin_limit() -> u32 {
        band_worker_active_spin_limit()
    }
}
