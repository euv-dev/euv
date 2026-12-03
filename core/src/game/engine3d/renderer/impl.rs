use super::*;

/// Persistent work-stealing multi-core thread pool for `Engine3dWorkerPool`.
#[cfg(not(target_arch = "wasm32"))]
impl Engine3dWorkerPool {
    /// Creates a warm persistent worker pool sized to host CPU cores (`1..=24` total threads including caller) with extended lock-free spin-before-park dispatch.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized worker pool with zero per-frame thread spawn overhead.
    #[must_use]
    pub(crate) fn new() -> Self {
        let total: usize = available_parallelism()
            .map(usize::from)
            .unwrap_or(4)
            .clamp(1, ENGINE3D_WORKER_MAX_THREADS);
        let requested_workers: usize = total.saturating_sub(1);
        let mut slots: Vec<Engine3dWorkerSlot> = Vec::with_capacity(requested_workers);
        for _ in 0..requested_workers {
            slots.push(Engine3dWorkerSlot::default());
        }
        let shared: Arc<Engine3dPoolShared> = Arc::new(Engine3dPoolShared {
            active_job: AtomicUsize::new(0),
            active_workers: AtomicUsize::new(0),
            caller_parked: AlignedAtomicUsize {
                value: AtomicUsize::new(0),
            },
            caller_lock: Mutex::new(()),
            wake_caller: Condvar::new(),
            slots,
        });
        let mut spawned_count: usize = 0;
        for idx in 0..requested_workers {
            let shared_clone: Arc<Engine3dPoolShared> = Arc::clone(&shared);
            let name: String = format!("{ENGINE3D_WORKER_PREFIX}-{idx}");
            let spawn_res: io::Result<JoinHandle<()>> =
                Builder::new().name(name).spawn(move || {
                    let slot: &Engine3dWorkerSlot = &shared_clone.slots[idx];
                    let mut seen_epoch: usize = 0;
                    loop {
                        let mut spins: u32 = 0;
                        let job_ptr: usize = loop {
                            let cur_epoch: usize = slot.epoch.load(Ordering::Acquire);
                            if cur_epoch != seen_epoch {
                                let ptr: usize = shared_clone.active_job.load(Ordering::Acquire);
                                if ptr != 0 {
                                    seen_epoch = cur_epoch;
                                    break ptr;
                                }
                            }
                            if spins < ENGINE3D_WORKER_SPIN_LIMIT {
                                spins += 1;
                                spin_loop();
                                continue;
                            }
                            let Ok(mut guard) = slot.lock.lock() else {
                                return;
                            };
                            slot.parked.store(1, Ordering::SeqCst);
                            let parked_ptr: Option<usize> = loop {
                                let locked_epoch: usize = slot.epoch.load(Ordering::SeqCst);
                                if locked_epoch != seen_epoch {
                                    let ptr: usize =
                                        shared_clone.active_job.load(Ordering::Acquire);
                                    if ptr != 0 {
                                        seen_epoch = locked_epoch;
                                        break Some(ptr);
                                    }
                                }
                                let Ok(next_guard) = slot.wake.wait(guard) else {
                                    break None;
                                };
                                guard = next_guard;
                            };
                            slot.parked.store(0, Ordering::SeqCst);
                            let Some(ptr) = parked_ptr else {
                                return;
                            };
                            break ptr;
                        };
                        // SAFETY: Caller keeps `Engine3dJob` pinned on its stack until `workers_done >= active_workers`.
                        let job: &Engine3dJob = unsafe { &*(job_ptr as *const Engine3dJob) };
                        run_engine3d_job_loop(job);
                        let expected: usize = shared_clone.active_workers.load(Ordering::Acquire);
                        let finished: usize =
                            job.workers_done.value.fetch_add(1, Ordering::SeqCst) + 1;
                        if finished >= expected
                            && shared_clone.caller_parked.value.load(Ordering::SeqCst) != 0
                        {
                            let _guard: Result<
                                MutexGuard<'_, ()>,
                                PoisonError<MutexGuard<'_, ()>>,
                            > = shared_clone.caller_lock.lock();
                            shared_clone.wake_caller.notify_one();
                        }
                    }
                });
            if spawn_res.is_ok() {
                spawned_count += 1;
            } else {
                break;
            }
        }
        Self {
            worker_count: spawned_count,
            dispatch_lock: Mutex::new(()),
            shared,
        }
    }
}

/// Structure-of-Arrays allocation and disjoint raw pointer helpers for `RtProbeGridSoa`.
impl RtProbeGridSoa {
    /// Resizes all 13 SoA probe arrays to `len` elements without reallocating once capacity suffices.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable SoA probe grid.
    /// - `usize` - Total probe count `gw * gh`.
    pub(crate) fn resize(&mut self, len: usize) {
        let Self {
            shadow,
            refl_r,
            refl_g,
            refl_b,
            gi_r,
            gi_g,
            gi_b,
            ao,
            depth,
            nx,
            ny,
            nz,
            world_x,
            world_y,
            world_z,
            valid,
        } = self;
        if shadow.len() == len {
            return;
        }
        shadow.resize(len, 1.0);
        refl_r.resize(len, 0.0);
        refl_g.resize(len, 0.0);
        refl_b.resize(len, 0.0);
        gi_r.resize(len, 0.0);
        gi_g.resize(len, 0.0);
        gi_b.resize(len, 0.0);
        ao.resize(len, 1.0);
        depth.resize(len, 0.0);
        nx.resize(len, 0.0);
        ny.resize(len, 1.0);
        nz.resize(len, 0.0);
        world_x.resize(len, 0.0);
        world_y.resize(len, 0.0);
        world_z.resize(len, 0.0);
        valid.resize(len, 0);
    }

    /// Returns whether this SoA probe grid is empty.
    ///
    /// # Arguments
    ///
    /// - `&Self` - SoA probe grid reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when zero probes are stored.
    #[inline(always)]
    #[must_use]
    pub(crate) fn is_empty(&self) -> bool {
        let Self { valid, .. } = self;
        valid.is_empty()
    }

    /// Captures base writable addresses for parallel disjoint-tile writes across Barrier 1 workers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable SoA probe grid.
    ///
    /// # Returns
    ///
    /// - `RtProbeGridMutPtrs` - Raw base pointer bundle for disjoint tile writes.
    #[must_use]
    pub(crate) fn mut_ptrs(&mut self) -> RtProbeGridMutPtrs {
        let Self {
            shadow,
            refl_r,
            refl_g,
            refl_b,
            gi_r,
            gi_g,
            gi_b,
            ao,
            depth,
            nx,
            ny,
            nz,
            world_x,
            world_y,
            world_z,
            valid,
        } = self;
        RtProbeGridMutPtrs {
            shadow: shadow.as_mut_ptr() as usize,
            refl_r: refl_r.as_mut_ptr() as usize,
            refl_g: refl_g.as_mut_ptr() as usize,
            refl_b: refl_b.as_mut_ptr() as usize,
            gi_r: gi_r.as_mut_ptr() as usize,
            gi_g: gi_g.as_mut_ptr() as usize,
            gi_b: gi_b.as_mut_ptr() as usize,
            ao: ao.as_mut_ptr() as usize,
            depth: depth.as_mut_ptr() as usize,
            nx: nx.as_mut_ptr() as usize,
            ny: ny.as_mut_ptr() as usize,
            nz: nz.as_mut_ptr() as usize,
            world_x: world_x.as_mut_ptr() as usize,
            world_y: world_y.as_mut_ptr() as usize,
            world_z: world_z.as_mut_ptr() as usize,
            valid: valid.as_mut_ptr() as usize,
        }
    }
}

/// Disjoint probe writes into `RtProbeGridSoa` via raw base addresses.
impl RtProbeGridMutPtrs {
    /// Marks probe `idx` as invalid sky with zeroed radiance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Raw pointer bundle.
    /// - `usize` - Disjoint probe linear index `gy * gw + gx`.
    #[inline(always)]
    pub(crate) unsafe fn write_invalid(&self, idx: usize) {
        let Self { valid, .. } = *self;
        // SAFETY: Caller guarantees `idx` lies within this tile's strictly disjoint probe rectangle.
        unsafe {
            *(valid as *mut u8).add(idx) = 0;
        }
    }

    /// Writes a probe's world-space surface position at disjoint index `idx` for next-frame temporal validation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Raw pointer bundle.
    /// - `usize` - Disjoint probe linear index `gy * gw + gx`.
    /// - `Vec3` - World-space surface position.
    #[inline(always)]
    pub(crate) unsafe fn write_world_pos(&self, idx: usize, world_p: Vec3) {
        let Self {
            world_x: p_wx,
            world_y: p_wy,
            world_z: p_wz,
            ..
        } = *self;
        // SAFETY: Caller guarantees `idx` lies within this tile's strictly disjoint probe rectangle.
        unsafe {
            *(p_wx as *mut f32).add(idx) = world_p.get_x();
            *(p_wy as *mut f32).add(idx) = world_p.get_y();
            *(p_wz as *mut f32).add(idx) = world_p.get_z();
        }
    }

    /// Writes a valid traced probe into all 13 SoA arrays at disjoint index `idx`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Raw pointer bundle.
    /// - `usize` - Disjoint probe linear index `gy * gw + gx`.
    /// - `(f32, f32, f32)` - Scalar terms `(shadow, ao, depth)`.
    /// - `(Vec3, Vec3, Vec3)` - Vector terms `(refl, gi, normal)`.
    #[inline(always)]
    pub(crate) unsafe fn write_valid(
        &self,
        idx: usize,
        scalars: (f32, f32, f32),
        vectors: (Vec3, Vec3, Vec3),
    ) {
        let Self {
            shadow: p_shadow,
            refl_r: p_rr,
            refl_g: p_rg,
            refl_b: p_rb,
            gi_r: p_gr,
            gi_g: p_gg,
            gi_b: p_gb,
            ao: p_ao,
            depth: p_depth,
            nx: p_nx,
            ny: p_ny,
            nz: p_nz,
            valid: p_valid,
            ..
        } = *self;
        let (shadow, ao, depth): (f32, f32, f32) = scalars;
        let (refl, gi, normal): (Vec3, Vec3, Vec3) = vectors;
        // SAFETY: Caller guarantees `idx` lies within this tile's strictly disjoint probe rectangle.
        unsafe {
            *(p_shadow as *mut f32).add(idx) = shadow;
            *(p_rr as *mut f32).add(idx) = refl.get_x();
            *(p_rg as *mut f32).add(idx) = refl.get_y();
            *(p_rb as *mut f32).add(idx) = refl.get_z();
            *(p_gr as *mut f32).add(idx) = gi.get_x();
            *(p_gg as *mut f32).add(idx) = gi.get_y();
            *(p_gb as *mut f32).add(idx) = gi.get_z();
            *(p_ao as *mut f32).add(idx) = ao;
            *(p_depth as *mut f32).add(idx) = depth;
            *(p_nx as *mut f32).add(idx) = normal.get_x();
            *(p_ny as *mut f32).add(idx) = normal.get_y();
            *(p_nz as *mut f32).add(idx) = normal.get_z();
            *(p_valid as *mut u8).add(idx) = 1;
        }
    }
}

/// Zero-initialized constructor helper for fixed-capacity stack `RtProbeRowStack`.
impl Default for RtProbeRowStack {
    /// Returns a zeroed L1-resident single-row probe buffer with `valid = 0` across all `PROBE_ROW_STACK_CAP` lanes.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready stack-allocated probe row buffer.
    fn default() -> Self {
        Self {
            shadow: [1.0; PROBE_ROW_STACK_CAP],
            refl_r: [0.0; PROBE_ROW_STACK_CAP],
            refl_g: [0.0; PROBE_ROW_STACK_CAP],
            refl_b: [0.0; PROBE_ROW_STACK_CAP],
            gi_r: [0.0; PROBE_ROW_STACK_CAP],
            gi_g: [0.0; PROBE_ROW_STACK_CAP],
            gi_b: [0.0; PROBE_ROW_STACK_CAP],
            ao: [1.0; PROBE_ROW_STACK_CAP],
            depth: [0.0; PROBE_ROW_STACK_CAP],
            nx: [0.0; PROBE_ROW_STACK_CAP],
            ny: [1.0; PROBE_ROW_STACK_CAP],
            nz: [0.0; PROBE_ROW_STACK_CAP],
            valid: [0; PROBE_ROW_STACK_CAP],
        }
    }
}

/// Borrowed row view constructor for `RtProbeRowStack`.
impl RtProbeRowStack {
    /// Borrows the active `0..gw` prefix of this stack row as a zero-copy `RtProbeRowView`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Stack probe row reference.
    /// - `usize` - Active probe grid width `gw <= 256`.
    ///
    /// # Returns
    ///
    /// - `RtProbeRowView<'_>` - Zero-copy borrowed SoA row view.
    #[inline(always)]
    #[must_use]
    pub(crate) fn as_view(&self, gw: usize) -> RtProbeRowView<'_> {
        let Self {
            shadow,
            refl_r,
            refl_g,
            refl_b,
            gi_r,
            gi_g,
            gi_b,
            ao,
            depth,
            nx,
            ny,
            nz,
            valid,
        } = self;
        RtProbeRowView {
            shadow: &shadow[..gw],
            refl_r: &refl_r[..gw],
            refl_g: &refl_g[..gw],
            refl_b: &refl_b[..gw],
            gi_r: &gi_r[..gw],
            gi_g: &gi_g[..gw],
            gi_b: &gi_b[..gw],
            ao: &ao[..gw],
            depth: &depth[..gw],
            nx: &nx[..gw],
            ny: &ny[..gw],
            nz: &nz[..gw],
            valid: &valid[..gw],
        }
    }
}

/// Default empty per-thread probe row denoise scratch state.
impl Default for RtProbeRowScratch {
    /// Creates an empty per-thread 2-row probe denoise scratch cache invalidated at generation `0`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready per-thread probe row scratch state.
    fn default() -> Self {
        Self {
            frame_gen: 0,
            cached_gy_a: usize::MAX,
            cached_gy_b: usize::MAX,
            buf_a: RtProbeRowStack::default(),
            buf_b: RtProbeRowStack::default(),
        }
    }
}

/// 4-corner SIMD bilateral probe cell loader and vectorized 1x/4x upsampler for `CachedProbeCell`.
impl CachedProbeCell {
    /// Returns an empty invalid probe cell sentinel.
    ///
    /// # Returns
    ///
    /// - `Self` - Invalid cell with `vmask == 0`.
    #[inline(always)]
    #[must_use]
    pub(crate) fn empty() -> Self {
        Self {
            depth: [0.0; 4],
            shadow: [0.0; 4],
            refl_r: [0.0; 4],
            refl_g: [0.0; 4],
            refl_b: [0.0; 4],
            gi_r: [0.0; 4],
            gi_g: [0.0; 4],
            gi_b: [0.0; 4],
            ao: [0.0; 4],
            tol_scale: [0.0; 4],
            tol_bias: [0.0; 4],
            valid_u32: [0; 4],
            vmask: 0,
        }
    }

    /// Loads a single bilinear probe corner `i` into `cell`, returning its bitmask contribution (`1 << i` or `0`).
    ///
    /// # Arguments
    ///
    /// - `&mut Self` - Destination cell updated in-place.
    /// - `usize` - Corner lane index `0..4`.
    /// - `&RtProbeRowView<'_>` - Source probe row.
    /// - `usize` - Column index `gx`.
    /// - `(f32, f32, f32)` - Surface normal `(snx, sny, snz)`.
    /// - `(bool, bool)` - `(do_refl, gi_active)` flags.
    ///
    /// # Returns
    ///
    /// - `u8` - `1 << i` when corner passes validity and normal agreement, else `0`.
    #[inline(always)]
    fn load_corner(
        cell: &mut Self,
        item_index: usize,
        row: &RtProbeRowView<'_>,
        gx: usize,
        sn: (f32, f32, f32),
        flags: (bool, bool),
    ) -> u8 {
        if row.valid[gx] != 0 {
            let (snx, sny, snz): (f32, f32, f32) = sn;
            let ndot: f32 = snx.mul_add(row.nx[gx], sny.mul_add(row.ny[gx], snz * row.nz[gx]));
            if ndot >= 0.78 {
                let (do_refl, gi_active): (bool, bool) = flags;
                cell.valid_u32[item_index] = u32::MAX;
                if ndot > 0.95 {
                    cell.tol_scale[item_index] = 0.58;
                    cell.tol_bias[item_index] = 2.4;
                } else {
                    cell.tol_scale[item_index] = 0.20;
                    cell.tol_bias[item_index] = 0.75;
                }
                cell.depth[item_index] = row.depth[gx];
                cell.shadow[item_index] = row.shadow[gx];
                if do_refl {
                    cell.refl_r[item_index] = row.refl_r[gx];
                    cell.refl_g[item_index] = row.refl_g[gx];
                    cell.refl_b[item_index] = row.refl_b[gx];
                }
                if gi_active {
                    cell.gi_r[item_index] = row.gi_r[gx];
                    cell.gi_g[item_index] = row.gi_g[gx];
                    cell.gi_b[item_index] = row.gi_b[gx];
                    cell.ao[item_index] = row.ao[gx];
                }
                return 1_u8 << item_index;
            }
        }
        cell.valid_u32[item_index] = 0;
        0
    }

    /// Loads and normal-filters the 4 bilinear corner probes `(r0/r1, gx0/gx1)` in-place into `cell` once per `(gx0, gx1, tid)` span without copying or closure calls.
    ///
    /// # Arguments
    ///
    /// - `&mut Self` - Destination 16-byte-aligned SIMD probe cell updated in-place.
    /// - `&RtProbeRowView<'_>` - Top probe row `gy0`.
    /// - `&RtProbeRowView<'_>` - Bottom probe row `gy1`.
    /// - `(usize, usize)` - Column indices `(gx0, gx1)`.
    /// - `Vec3` - Pixel unit shading normal.
    /// - `(bool, bool)` - `(do_refl, gi_active)` flags to skip unneeded channels.
    #[inline(always)]
    pub(crate) fn load_into(
        cell: &mut Self,
        r0: &RtProbeRowView<'_>,
        r1: &RtProbeRowView<'_>,
        gx_pair: (usize, usize),
        normal: Vec3,
        flags: (bool, bool),
    ) {
        let (gx0, gx1): (usize, usize) = gx_pair;
        let sn: (f32, f32, f32) = (normal.get_x(), normal.get_y(), normal.get_z());
        let mut vmask: u8 = Self::load_corner(cell, 0, r0, gx0, sn, flags);
        vmask |= Self::load_corner(cell, 1, r0, gx1, sn, flags);
        vmask |= Self::load_corner(cell, 2, r1, gx0, sn, flags);
        vmask |= Self::load_corner(cell, 3, r1, gx1, sn, flags);
        cell.vmask = vmask;
    }

    /// Shifts a cached `(gx, gx+1)` cell one column right in place for `(gx+1, gx+2)`, reusing corners `1 -> 0` and `3 -> 2` and loading only the 2 new right-hand probes.
    ///
    /// # Arguments
    ///
    /// - `&mut Self` - Cached cell updated in place.
    /// - `&RtProbeRowView<'_>` - Top probe row `gy0`.
    /// - `&RtProbeRowView<'_>` - Bottom probe row `gy1`.
    /// - `usize` - New right-hand column index `gx + 2`.
    /// - `Vec3` - Pixel unit shading normal.
    /// - `(bool, bool)` - `(do_refl, gi_active)` flags.
    #[inline(always)]
    pub(crate) fn shift_right_in_place(
        cell: &mut Self,
        r0: &RtProbeRowView<'_>,
        r1: &RtProbeRowView<'_>,
        gx_new: usize,
        normal: Vec3,
        flags: (bool, bool),
    ) {
        let (do_refl, gi_active): (bool, bool) = flags;
        cell.valid_u32[0] = cell.valid_u32[1];
        cell.valid_u32[2] = cell.valid_u32[3];
        cell.tol_scale[0] = cell.tol_scale[1];
        cell.tol_scale[2] = cell.tol_scale[3];
        cell.tol_bias[0] = cell.tol_bias[1];
        cell.tol_bias[2] = cell.tol_bias[3];
        cell.depth[0] = cell.depth[1];
        cell.depth[2] = cell.depth[3];
        cell.shadow[0] = cell.shadow[1];
        cell.shadow[2] = cell.shadow[3];
        if do_refl {
            cell.refl_r[0] = cell.refl_r[1];
            cell.refl_r[2] = cell.refl_r[3];
            cell.refl_g[0] = cell.refl_g[1];
            cell.refl_g[2] = cell.refl_g[3];
            cell.refl_b[0] = cell.refl_b[1];
            cell.refl_b[2] = cell.refl_b[3];
        }
        if gi_active {
            cell.gi_r[0] = cell.gi_r[1];
            cell.gi_r[2] = cell.gi_r[3];
            cell.gi_g[0] = cell.gi_g[1];
            cell.gi_g[2] = cell.gi_g[3];
            cell.gi_b[0] = cell.gi_b[1];
            cell.gi_b[2] = cell.gi_b[3];
            cell.ao[0] = cell.ao[1];
            cell.ao[2] = cell.ao[3];
        }
        let sn: (f32, f32, f32) = (normal.get_x(), normal.get_y(), normal.get_z());
        let mut vmask: u8 = ((cell.vmask & 2) >> 1) | ((cell.vmask & 8) >> 1);
        vmask |= Self::load_corner(cell, 1, r0, gx_new, sn, flags);
        vmask |= Self::load_corner(cell, 3, r1, gx_new, sn, flags);
        cell.vmask = vmask;
    }

    /// Evaluates bilateral probe upsampling for 4 horizontal pixels lying within the same cached `(gx0, gx1)` cell, reading depths from `out.depths[off..off+4]` and writing into `out` at `off <= 28`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pre-packed 4-corner probe cell.
    /// - `[f32; 4]` - Horizontal fractional coordinates `fx` of the 4 pixels.
    /// - `(f32, f32)` - Vertical bilinear weights `(wy0, wy1)`.
    /// - `(bool, bool, bool)` - `(check_shadow_edge, do_refl, gi_active)`.
    /// - `(&mut RunScratch32, usize)` - Destination 32-pixel L1 scratch (containing `depths`) and lane offset `off <= 28`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when all 4 pixels succeeded without requiring edge fallback rays.
    #[inline(always)]
    #[must_use]
    pub(crate) fn sample_4x_same_cell(
        cell: &Self,
        fx_4: [f32; 4],
        wy: (f32, f32),
        flags: (bool, bool, bool),
        dst: (&mut RunScratch32, usize),
    ) -> bool {
        let vmask: u8 = cell.vmask;
        if vmask == 0 {
            return false;
        }
        let (out, off): (&mut RunScratch32, usize) = dst;
        let (wy0, wy1): (f32, f32) = wy;
        let (check_shadow_edge, do_refl, gi_active): (bool, bool, bool) = flags;
        #[cfg(target_arch = "aarch64")]
        {
            // SAFETY: `off <= 28` guarantees `off + 4 <= 32` inside `RunScratch32`, and NEON `vld1q_f32`/`vst1q_f32` support arbitrary 4-byte-aligned element offsets.
            unsafe {
                let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
                let one: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
                let eps: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1e-4);
                let d_4: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(out.depths.as_ptr().add(off));
                let fx_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(fx_4.as_ptr());
                let wx0_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vsubq_f32(one, fx_v);
                let wy0_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(wy0);
                let wy1_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(wy1);
                let bw0: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(wx0_v, wy0_v);
                let bw1: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(fx_v, wy0_v);
                let bw2: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(wx0_v, wy1_v);
                let bw3: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(fx_v, wy1_v);
                let tol_hi: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(2.4),
                    d_4,
                    core::arch::aarch64::vdupq_n_f32(0.58),
                );
                let inv_tol_hi: core::arch::aarch64::float32x4_t = Renderer3D::neon_rcp_4x(tol_hi);
                let mut tol_lo_ready: bool = false;
                let mut tol_lo: core::arch::aarch64::float32x4_t = zero;
                let mut inv_tol_lo: core::arch::aarch64::float32x4_t = zero;
                let mut w_sum: core::arch::aarch64::float32x4_t = zero;
                let mut s_sum: core::arch::aarch64::float32x4_t = zero;
                let mut s_min: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(2.0);
                let mut s_max: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(-1.0);
                let mut rr_sum: core::arch::aarch64::float32x4_t = zero;
                let mut rg_sum: core::arch::aarch64::float32x4_t = zero;
                let mut rb_sum: core::arch::aarch64::float32x4_t = zero;
                let mut gr_sum: core::arch::aarch64::float32x4_t = zero;
                let mut gg_sum: core::arch::aarch64::float32x4_t = zero;
                let mut gb_sum: core::arch::aarch64::float32x4_t = zero;
                let mut ao_sum: core::arch::aarch64::float32x4_t = zero;
                for char_item in 0..4_usize {
                    if (vmask & (1_u8 << char_item)) == 0 {
                        continue;
                    }
                    let bw_c: core::arch::aarch64::float32x4_t = match char_item {
                        0 => bw0,
                        1 => bw1,
                        2 => bw2,
                        _ => bw3,
                    };
                    let (tol_c, inv_tol_c): (
                        core::arch::aarch64::float32x4_t,
                        core::arch::aarch64::float32x4_t,
                    ) = if cell.tol_scale[char_item] > 0.4 {
                        (tol_hi, inv_tol_hi)
                    } else {
                        if !tol_lo_ready {
                            tol_lo = core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vdupq_n_f32(0.75),
                                d_4,
                                core::arch::aarch64::vdupq_n_f32(0.20),
                            );
                            inv_tol_lo = Renderer3D::neon_rcp_4x(tol_lo);
                            tol_lo_ready = true;
                        }
                        (tol_lo, inv_tol_lo)
                    };
                    let d_diff: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                            d_4,
                            core::arch::aarch64::vdupq_n_f32(cell.depth[char_item]),
                        ));
                    let in_tol: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcleq_f32(d_diff, tol_c);
                    let wt_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        eps,
                        bw_c,
                        core::arch::aarch64::vfmsq_f32(one, d_diff, inv_tol_c),
                    );
                    let wt: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vbslq_f32(in_tol, wt_raw, zero);
                    w_sum = core::arch::aarch64::vaddq_f32(w_sum, wt);
                    let sh_c: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vdupq_n_f32(cell.shadow[char_item]);
                    s_sum = core::arch::aarch64::vfmaq_f32(s_sum, wt, sh_c);
                    if check_shadow_edge {
                        s_min = core::arch::aarch64::vminq_f32(
                            s_min,
                            core::arch::aarch64::vbslq_f32(
                                in_tol,
                                sh_c,
                                core::arch::aarch64::vdupq_n_f32(2.0),
                            ),
                        );
                        s_max = core::arch::aarch64::vmaxq_f32(
                            s_max,
                            core::arch::aarch64::vbslq_f32(
                                in_tol,
                                sh_c,
                                core::arch::aarch64::vdupq_n_f32(-1.0),
                            ),
                        );
                    }
                    if do_refl {
                        rr_sum = core::arch::aarch64::vfmaq_f32(
                            rr_sum,
                            wt,
                            core::arch::aarch64::vdupq_n_f32(cell.refl_r[char_item]),
                        );
                        rg_sum = core::arch::aarch64::vfmaq_f32(
                            rg_sum,
                            wt,
                            core::arch::aarch64::vdupq_n_f32(cell.refl_g[char_item]),
                        );
                        rb_sum = core::arch::aarch64::vfmaq_f32(
                            rb_sum,
                            wt,
                            core::arch::aarch64::vdupq_n_f32(cell.refl_b[char_item]),
                        );
                    }
                    if gi_active {
                        gr_sum = core::arch::aarch64::vfmaq_f32(
                            gr_sum,
                            wt,
                            core::arch::aarch64::vdupq_n_f32(cell.gi_r[char_item]),
                        );
                        gg_sum = core::arch::aarch64::vfmaq_f32(
                            gg_sum,
                            wt,
                            core::arch::aarch64::vdupq_n_f32(cell.gi_g[char_item]),
                        );
                        gb_sum = core::arch::aarch64::vfmaq_f32(
                            gb_sum,
                            wt,
                            core::arch::aarch64::vdupq_n_f32(cell.gi_b[char_item]),
                        );
                        ao_sum = core::arch::aarch64::vfmaq_f32(
                            ao_sum,
                            wt,
                            core::arch::aarch64::vdupq_n_f32(cell.ao[char_item]),
                        );
                    }
                }
                if core::arch::aarch64::vminvq_f32(w_sum) <= 1e-5 {
                    return false;
                }
                if check_shadow_edge {
                    let near_m: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcltq_f32(d_4, core::arch::aarch64::vdupq_n_f32(42.0));
                    let edge_m: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                        near_m,
                        core::arch::aarch64::vcgtq_f32(
                            core::arch::aarch64::vsubq_f32(s_max, s_min),
                            core::arch::aarch64::vdupq_n_f32(0.12),
                        ),
                    );
                    if core::arch::aarch64::vmaxvq_u32(edge_m) != 0 {
                        return false;
                    }
                }
                let inv_ws: core::arch::aarch64::float32x4_t = Renderer3D::neon_rcp_4x(w_sum);
                core::arch::aarch64::vst1q_f32(
                    out.shadow.as_mut_ptr().add(off),
                    core::arch::aarch64::vmulq_f32(s_sum, inv_ws),
                );
                if do_refl {
                    core::arch::aarch64::vst1q_f32(
                        out.refl_r.as_mut_ptr().add(off),
                        core::arch::aarch64::vmulq_f32(rr_sum, inv_ws),
                    );
                    core::arch::aarch64::vst1q_f32(
                        out.refl_g.as_mut_ptr().add(off),
                        core::arch::aarch64::vmulq_f32(rg_sum, inv_ws),
                    );
                    core::arch::aarch64::vst1q_f32(
                        out.refl_b.as_mut_ptr().add(off),
                        core::arch::aarch64::vmulq_f32(rb_sum, inv_ws),
                    );
                }
                if gi_active {
                    core::arch::aarch64::vst1q_f32(
                        out.gi_r.as_mut_ptr().add(off),
                        core::arch::aarch64::vmulq_f32(gr_sum, inv_ws),
                    );
                    core::arch::aarch64::vst1q_f32(
                        out.gi_g.as_mut_ptr().add(off),
                        core::arch::aarch64::vmulq_f32(gg_sum, inv_ws),
                    );
                    core::arch::aarch64::vst1q_f32(
                        out.gi_b.as_mut_ptr().add(off),
                        core::arch::aarch64::vmulq_f32(gb_sum, inv_ws),
                    );
                    core::arch::aarch64::vst1q_f32(
                        out.ao.as_mut_ptr().add(off),
                        core::arch::aarch64::vmulq_f32(ao_sum, inv_ws),
                    );
                }
            }
            true
        }
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: `off <= 28` guarantees `off + 4 <= 32` inside `RunScratch32`, and SSE2 is mandatory on `x86_64`.
            unsafe {
                let zero: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_setzero_ps();
                let one: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(1.0);
                let eps: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(1e-4);
                let abs_mask: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(-0.0);
                let d_4: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(out.depths.as_ptr().add(off));
                let fx_v: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(fx_4.as_ptr());
                let wx0_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(one, fx_v);
                let wy0_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(wy0);
                let wy1_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(wy1);
                let bw0: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(wx0_v, wy0_v);
                let bw1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(fx_v, wy0_v);
                let bw2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(wx0_v, wy1_v);
                let bw3: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(fx_v, wy1_v);
                let tol_hi: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(d_4, core::arch::x86_64::_mm_set1_ps(0.58)),
                    core::arch::x86_64::_mm_set1_ps(2.4),
                );
                let inv_tol_hi: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_div_ps(one, tol_hi);
                let mut tol_lo_ready: bool = false;
                let mut tol_lo: core::arch::x86_64::__m128 = zero;
                let mut inv_tol_lo: core::arch::x86_64::__m128 = zero;
                let mut w_sum: core::arch::x86_64::__m128 = zero;
                let mut s_sum: core::arch::x86_64::__m128 = zero;
                let mut s_min: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(2.0);
                let mut s_max: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(-1.0);
                let mut rr_sum: core::arch::x86_64::__m128 = zero;
                let mut rg_sum: core::arch::x86_64::__m128 = zero;
                let mut rb_sum: core::arch::x86_64::__m128 = zero;
                let mut gr_sum: core::arch::x86_64::__m128 = zero;
                let mut gg_sum: core::arch::x86_64::__m128 = zero;
                let mut gb_sum: core::arch::x86_64::__m128 = zero;
                let mut ao_sum: core::arch::x86_64::__m128 = zero;
                for color_item in 0..4_usize {
                    if (vmask & (1_u8 << color_item)) == 0 {
                        continue;
                    }
                    let bw_c: core::arch::x86_64::__m128 = match color_item {
                        0 => bw0,
                        1 => bw1,
                        2 => bw2,
                        _ => bw3,
                    };
                    let (tol_c, inv_tol_c): (
                        core::arch::x86_64::__m128,
                        core::arch::x86_64::__m128,
                    ) = if cell.tol_scale[color_item] > 0.4 {
                        (tol_hi, inv_tol_hi)
                    } else {
                        if !tol_lo_ready {
                            tol_lo = core::arch::x86_64::_mm_add_ps(
                                core::arch::x86_64::_mm_mul_ps(
                                    d_4,
                                    core::arch::x86_64::_mm_set1_ps(0.20),
                                ),
                                core::arch::x86_64::_mm_set1_ps(0.75),
                            );
                            inv_tol_lo = core::arch::x86_64::_mm_div_ps(one, tol_lo);
                            tol_lo_ready = true;
                        }
                        (tol_lo, inv_tol_lo)
                    };
                    let d_diff: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_andnot_ps(
                        abs_mask,
                        core::arch::x86_64::_mm_sub_ps(
                            d_4,
                            core::arch::x86_64::_mm_set1_ps(cell.depth[color_item]),
                        ),
                    );
                    let in_tol: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_cmple_ps(d_diff, tol_c);
                    let wt_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        eps,
                        core::arch::x86_64::_mm_mul_ps(
                            bw_c,
                            core::arch::x86_64::_mm_sub_ps(
                                one,
                                core::arch::x86_64::_mm_mul_ps(d_diff, inv_tol_c),
                            ),
                        ),
                    );
                    let wt: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_and_ps(in_tol, wt_raw);
                    w_sum = core::arch::x86_64::_mm_add_ps(w_sum, wt);
                    let sh_c: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_set1_ps(cell.shadow[color_item]);
                    s_sum = core::arch::x86_64::_mm_add_ps(
                        s_sum,
                        core::arch::x86_64::_mm_mul_ps(wt, sh_c),
                    );
                    if check_shadow_edge {
                        let sh_min_cand: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_or_ps(
                            core::arch::x86_64::_mm_and_ps(in_tol, sh_c),
                            core::arch::x86_64::_mm_andnot_ps(
                                in_tol,
                                core::arch::x86_64::_mm_set1_ps(2.0),
                            ),
                        );
                        let sh_max_cand: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_or_ps(
                            core::arch::x86_64::_mm_and_ps(in_tol, sh_c),
                            core::arch::x86_64::_mm_andnot_ps(
                                in_tol,
                                core::arch::x86_64::_mm_set1_ps(-1.0),
                            ),
                        );
                        s_min = core::arch::x86_64::_mm_min_ps(s_min, sh_min_cand);
                        s_max = core::arch::x86_64::_mm_max_ps(s_max, sh_max_cand);
                    }
                    if do_refl {
                        rr_sum = core::arch::x86_64::_mm_add_ps(
                            rr_sum,
                            core::arch::x86_64::_mm_mul_ps(
                                wt,
                                core::arch::x86_64::_mm_set1_ps(cell.refl_r[color_item]),
                            ),
                        );
                        rg_sum = core::arch::x86_64::_mm_add_ps(
                            rg_sum,
                            core::arch::x86_64::_mm_mul_ps(
                                wt,
                                core::arch::x86_64::_mm_set1_ps(cell.refl_g[color_item]),
                            ),
                        );
                        rb_sum = core::arch::x86_64::_mm_add_ps(
                            rb_sum,
                            core::arch::x86_64::_mm_mul_ps(
                                wt,
                                core::arch::x86_64::_mm_set1_ps(cell.refl_b[color_item]),
                            ),
                        );
                    }
                    if gi_active {
                        gr_sum = core::arch::x86_64::_mm_add_ps(
                            gr_sum,
                            core::arch::x86_64::_mm_mul_ps(
                                wt,
                                core::arch::x86_64::_mm_set1_ps(cell.gi_r[color_item]),
                            ),
                        );
                        gg_sum = core::arch::x86_64::_mm_add_ps(
                            gg_sum,
                            core::arch::x86_64::_mm_mul_ps(
                                wt,
                                core::arch::x86_64::_mm_set1_ps(cell.gi_g[color_item]),
                            ),
                        );
                        gb_sum = core::arch::x86_64::_mm_add_ps(
                            gb_sum,
                            core::arch::x86_64::_mm_mul_ps(
                                wt,
                                core::arch::x86_64::_mm_set1_ps(cell.gi_b[color_item]),
                            ),
                        );
                        ao_sum = core::arch::x86_64::_mm_add_ps(
                            ao_sum,
                            core::arch::x86_64::_mm_mul_ps(
                                wt,
                                core::arch::x86_64::_mm_set1_ps(cell.ao[color_item]),
                            ),
                        );
                    }
                }
                if core::arch::x86_64::_mm_movemask_ps(core::arch::x86_64::_mm_cmple_ps(
                    w_sum,
                    core::arch::x86_64::_mm_set1_ps(1e-5),
                )) != 0
                {
                    return false;
                }
                if check_shadow_edge {
                    let near_m: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmplt_ps(
                        d_4,
                        core::arch::x86_64::_mm_set1_ps(42.0),
                    );
                    let edge_m: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                        near_m,
                        core::arch::x86_64::_mm_cmpgt_ps(
                            core::arch::x86_64::_mm_sub_ps(s_max, s_min),
                            core::arch::x86_64::_mm_set1_ps(0.12),
                        ),
                    );
                    if core::arch::x86_64::_mm_movemask_ps(edge_m) != 0 {
                        return false;
                    }
                }
                let inv_ws: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_div_ps(one, w_sum);
                core::arch::x86_64::_mm_storeu_ps(
                    out.shadow.as_mut_ptr().add(off),
                    core::arch::x86_64::_mm_mul_ps(s_sum, inv_ws),
                );
                if do_refl {
                    core::arch::x86_64::_mm_storeu_ps(
                        out.refl_r.as_mut_ptr().add(off),
                        core::arch::x86_64::_mm_mul_ps(rr_sum, inv_ws),
                    );
                    core::arch::x86_64::_mm_storeu_ps(
                        out.refl_g.as_mut_ptr().add(off),
                        core::arch::x86_64::_mm_mul_ps(rg_sum, inv_ws),
                    );
                    core::arch::x86_64::_mm_storeu_ps(
                        out.refl_b.as_mut_ptr().add(off),
                        core::arch::x86_64::_mm_mul_ps(rb_sum, inv_ws),
                    );
                }
                if gi_active {
                    core::arch::x86_64::_mm_storeu_ps(
                        out.gi_r.as_mut_ptr().add(off),
                        core::arch::x86_64::_mm_mul_ps(gr_sum, inv_ws),
                    );
                    core::arch::x86_64::_mm_storeu_ps(
                        out.gi_g.as_mut_ptr().add(off),
                        core::arch::x86_64::_mm_mul_ps(gg_sum, inv_ws),
                    );
                    core::arch::x86_64::_mm_storeu_ps(
                        out.gi_b.as_mut_ptr().add(off),
                        core::arch::x86_64::_mm_mul_ps(gb_sum, inv_ws),
                    );
                    core::arch::x86_64::_mm_storeu_ps(
                        out.ao.as_mut_ptr().add(off),
                        core::arch::x86_64::_mm_mul_ps(ao_sum, inv_ws),
                    );
                }
            }
            true
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            // SAFETY: `off <= 28` guarantees `off + 4 <= 32` inside `RunScratch32`; `simd128` is enabled on `wasm32`.
            unsafe {
                let zero: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.0);
                let one: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(1.0);
                let eps: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(1e-4);
                let d_4: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(out.depths.as_ptr().add(off).cast());
                let fx_v: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(fx_4.as_ptr().cast());
                let wx0_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(one, fx_v);
                let wy0_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(wy0);
                let wy1_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(wy1);
                let bw0: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(wx0_v, wy0_v);
                let bw1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(fx_v, wy0_v);
                let bw2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(wx0_v, wy1_v);
                let bw3: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(fx_v, wy1_v);
                let tol_hi: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(d_4, core::arch::wasm32::f32x4_splat(0.58)),
                    core::arch::wasm32::f32x4_splat(2.4),
                );
                let inv_tol_hi: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_div(one, tol_hi);
                let mut tol_lo_ready: bool = false;
                let mut tol_lo: core::arch::wasm32::v128 = zero;
                let mut inv_tol_lo: core::arch::wasm32::v128 = zero;
                let mut w_sum: core::arch::wasm32::v128 = zero;
                let mut s_sum: core::arch::wasm32::v128 = zero;
                let mut s_min: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(2.0);
                let mut s_max: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(-1.0);
                let mut rr_sum: core::arch::wasm32::v128 = zero;
                let mut rg_sum: core::arch::wasm32::v128 = zero;
                let mut rb_sum: core::arch::wasm32::v128 = zero;
                let mut gr_sum: core::arch::wasm32::v128 = zero;
                let mut gg_sum: core::arch::wasm32::v128 = zero;
                let mut gb_sum: core::arch::wasm32::v128 = zero;
                let mut ao_sum: core::arch::wasm32::v128 = zero;
                for cell_item in 0..4_usize {
                    if (vmask & (1_u8 << cell_item)) == 0 {
                        continue;
                    }
                    let bw_c: core::arch::wasm32::v128 = match cell_item {
                        0 => bw0,
                        1 => bw1,
                        2 => bw2,
                        _ => bw3,
                    };
                    let (tol_c, inv_tol_c): (core::arch::wasm32::v128, core::arch::wasm32::v128) =
                        if cell.tol_scale[cell_item] > 0.4 {
                            (tol_hi, inv_tol_hi)
                        } else {
                            if !tol_lo_ready {
                                tol_lo = core::arch::wasm32::f32x4_add(
                                    core::arch::wasm32::f32x4_mul(
                                        d_4,
                                        core::arch::wasm32::f32x4_splat(0.20),
                                    ),
                                    core::arch::wasm32::f32x4_splat(0.75),
                                );
                                inv_tol_lo = core::arch::wasm32::f32x4_div(one, tol_lo);
                                tol_lo_ready = true;
                            }
                            (tol_lo, inv_tol_lo)
                        };
                    let d_diff: core::arch::wasm32::v128 =
                        core::arch::wasm32::f32x4_abs(core::arch::wasm32::f32x4_sub(
                            d_4,
                            core::arch::wasm32::f32x4_splat(cell.depth[cell_item]),
                        ));
                    let in_tol: core::arch::wasm32::v128 =
                        core::arch::wasm32::f32x4_le(d_diff, tol_c);
                    let wt_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        eps,
                        core::arch::wasm32::f32x4_mul(
                            bw_c,
                            core::arch::wasm32::f32x4_sub(
                                one,
                                core::arch::wasm32::f32x4_mul(d_diff, inv_tol_c),
                            ),
                        ),
                    );
                    let wt: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(in_tol, wt_raw);
                    w_sum = core::arch::wasm32::f32x4_add(w_sum, wt);
                    let sh_c: core::arch::wasm32::v128 =
                        core::arch::wasm32::f32x4_splat(cell.shadow[cell_item]);
                    s_sum = core::arch::wasm32::f32x4_add(
                        s_sum,
                        core::arch::wasm32::f32x4_mul(wt, sh_c),
                    );
                    if check_shadow_edge {
                        s_min = core::arch::wasm32::f32x4_pmin(
                            s_min,
                            core::arch::wasm32::v128_bitselect(
                                sh_c,
                                core::arch::wasm32::f32x4_splat(2.0),
                                in_tol,
                            ),
                        );
                        s_max = core::arch::wasm32::f32x4_pmax(
                            s_max,
                            core::arch::wasm32::v128_bitselect(
                                sh_c,
                                core::arch::wasm32::f32x4_splat(-1.0),
                                in_tol,
                            ),
                        );
                    }
                    if do_refl {
                        rr_sum = core::arch::wasm32::f32x4_add(
                            rr_sum,
                            core::arch::wasm32::f32x4_mul(
                                wt,
                                core::arch::wasm32::f32x4_splat(cell.refl_r[cell_item]),
                            ),
                        );
                        rg_sum = core::arch::wasm32::f32x4_add(
                            rg_sum,
                            core::arch::wasm32::f32x4_mul(
                                wt,
                                core::arch::wasm32::f32x4_splat(cell.refl_g[cell_item]),
                            ),
                        );
                        rb_sum = core::arch::wasm32::f32x4_add(
                            rb_sum,
                            core::arch::wasm32::f32x4_mul(
                                wt,
                                core::arch::wasm32::f32x4_splat(cell.refl_b[cell_item]),
                            ),
                        );
                    }
                    if gi_active {
                        gr_sum = core::arch::wasm32::f32x4_add(
                            gr_sum,
                            core::arch::wasm32::f32x4_mul(
                                wt,
                                core::arch::wasm32::f32x4_splat(cell.gi_r[cell_item]),
                            ),
                        );
                        gg_sum = core::arch::wasm32::f32x4_add(
                            gg_sum,
                            core::arch::wasm32::f32x4_mul(
                                wt,
                                core::arch::wasm32::f32x4_splat(cell.gi_g[cell_item]),
                            ),
                        );
                        gb_sum = core::arch::wasm32::f32x4_add(
                            gb_sum,
                            core::arch::wasm32::f32x4_mul(
                                wt,
                                core::arch::wasm32::f32x4_splat(cell.gi_b[cell_item]),
                            ),
                        );
                        ao_sum = core::arch::wasm32::f32x4_add(
                            ao_sum,
                            core::arch::wasm32::f32x4_mul(
                                wt,
                                core::arch::wasm32::f32x4_splat(cell.ao[cell_item]),
                            ),
                        );
                    }
                }
                if core::arch::wasm32::i32x4_bitmask(core::arch::wasm32::f32x4_le(
                    w_sum,
                    core::arch::wasm32::f32x4_splat(1e-5),
                )) != 0
                {
                    return false;
                }
                if check_shadow_edge {
                    let near_m: core::arch::wasm32::v128 =
                        core::arch::wasm32::f32x4_lt(d_4, core::arch::wasm32::f32x4_splat(18.0));
                    let edge_m: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                        near_m,
                        core::arch::wasm32::f32x4_gt(
                            core::arch::wasm32::f32x4_sub(s_max, s_min),
                            core::arch::wasm32::f32x4_splat(0.12),
                        ),
                    );
                    if core::arch::wasm32::v128_any_true(edge_m) {
                        return false;
                    }
                }
                let inv_ws: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_div(one, w_sum);
                core::arch::wasm32::v128_store(
                    out.shadow.as_mut_ptr().add(off).cast(),
                    core::arch::wasm32::f32x4_mul(s_sum, inv_ws),
                );
                if do_refl {
                    core::arch::wasm32::v128_store(
                        out.refl_r.as_mut_ptr().add(off).cast(),
                        core::arch::wasm32::f32x4_mul(rr_sum, inv_ws),
                    );
                    core::arch::wasm32::v128_store(
                        out.refl_g.as_mut_ptr().add(off).cast(),
                        core::arch::wasm32::f32x4_mul(rg_sum, inv_ws),
                    );
                    core::arch::wasm32::v128_store(
                        out.refl_b.as_mut_ptr().add(off).cast(),
                        core::arch::wasm32::f32x4_mul(rb_sum, inv_ws),
                    );
                }
                if gi_active {
                    core::arch::wasm32::v128_store(
                        out.gi_r.as_mut_ptr().add(off).cast(),
                        core::arch::wasm32::f32x4_mul(gr_sum, inv_ws),
                    );
                    core::arch::wasm32::v128_store(
                        out.gi_g.as_mut_ptr().add(off).cast(),
                        core::arch::wasm32::f32x4_mul(gg_sum, inv_ws),
                    );
                    core::arch::wasm32::v128_store(
                        out.gi_b.as_mut_ptr().add(off).cast(),
                        core::arch::wasm32::f32x4_mul(gb_sum, inv_ws),
                    );
                    core::arch::wasm32::v128_store(
                        out.ao.as_mut_ptr().add(off).cast(),
                        core::arch::wasm32::f32x4_mul(ao_sum, inv_ws),
                    );
                }
            }
            true
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            for (lane, &fx) in fx_4.iter().enumerate() {
                let dst_i: usize = off + lane;
                let depth_l: f32 = out.depths[dst_i];
                let wx0: f32 = 1.0 - fx;
                let bws: [f32; 4] = [wx0 * wy0, fx * wy0, wx0 * wy1, fx * wy1];
                let (vm, sh, s_min, s_max, rf, gi, ao): (u32, f32, f32, f32, Vec3, Vec3, f32) =
                    Self::sample_1x(cell, bws, depth_l, (do_refl, gi_active));
                let edge_max_d: f32 = if cfg!(target_arch = "wasm32") {
                    18.0
                } else {
                    42.0
                };
                if vm == 0 || (check_shadow_edge && depth_l < edge_max_d && (s_max - s_min) > 0.12)
                {
                    return false;
                }
                out.shadow[dst_i] = sh;
                if do_refl {
                    out.refl_r[dst_i] = rf.get_x();
                    out.refl_g[dst_i] = rf.get_y();
                    out.refl_b[dst_i] = rf.get_z();
                }
                if gi_active {
                    out.gi_r[dst_i] = gi.get_x();
                    out.gi_g[dst_i] = gi.get_y();
                    out.gi_b[dst_i] = gi.get_z();
                    out.ao[dst_i] = ao;
                }
            }
            true
        }
    }

    /// Evaluates bilateral probe upsampling for a single pixel against a cached 4-corner SIMD cell.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pre-packed 4-corner probe cell.
    /// - `[f32; 4]` - Bilinear corner weights `[w00, w10, w01, w11]`.
    /// - `f32` - Pixel linear depth.
    /// - `(bool, bool)` - `(do_refl, gi_active)` flags.
    ///
    /// # Returns
    ///
    /// - `(u32, f32, f32, f32, Vec3, Vec3, f32)` - `(valid_matches, shadow, s_min, s_max, refl, gi, ao)`.
    #[inline(always)]
    #[must_use]
    pub(crate) fn sample_1x(
        cell: &Self,
        bws: [f32; 4],
        depth: f32,
        flags: (bool, bool),
    ) -> (u32, f32, f32, f32, Vec3, Vec3, f32) {
        if cell.vmask == 0 {
            return (0, 1.0, 2.0, -1.0, Vec3::zero(), Vec3::zero(), 1.0);
        }
        let (do_refl, gi_active): (bool, bool) = flags;
        #[cfg(target_arch = "aarch64")]
        {
            // SAFETY: `CachedProbeCell` arrays are 16-byte aligned; NEON is mandatory on `aarch64`.
            unsafe {
                let d_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(depth);
                let c_depth: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(cell.depth.as_ptr());
                let c_tscale: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(cell.tol_scale.as_ptr());
                let c_tbias: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(cell.tol_bias.as_ptr());
                let c_vbits: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vld1q_u32(cell.valid_u32.as_ptr());
                let d_diff: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(d_v, c_depth));
                let tol: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(c_tbias, d_v, c_tscale);
                let in_tol: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    c_vbits,
                    core::arch::aarch64::vcleq_f32(d_diff, tol),
                );
                let one: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
                let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
                let bws_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(bws.as_ptr());
                let inv_tol: core::arch::aarch64::float32x4_t = Renderer3D::neon_rcp_4x(tol);
                let wt_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(1e-4),
                    bws_v,
                    core::arch::aarch64::vfmsq_f32(one, d_diff, inv_tol),
                );
                let wt: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vbslq_f32(in_tol, wt_raw, zero);
                let w_sum: f32 = core::arch::aarch64::vaddvq_f32(wt);
                if w_sum <= 1e-5 {
                    return (0, 1.0, 2.0, -1.0, Vec3::zero(), Vec3::zero(), 1.0);
                }
                let inv_ws: f32 = 1.0 / w_sum;
                let c_shadow: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(cell.shadow.as_ptr());
                let sh: f32 =
                    core::arch::aarch64::vaddvq_f32(core::arch::aarch64::vmulq_f32(wt, c_shadow))
                        * inv_ws;
                let (s_min, s_max): (f32, f32) = if gi_active {
                    (sh, sh)
                } else {
                    (
                        core::arch::aarch64::vminvq_f32(core::arch::aarch64::vbslq_f32(
                            in_tol,
                            c_shadow,
                            core::arch::aarch64::vdupq_n_f32(2.0),
                        )),
                        core::arch::aarch64::vmaxvq_f32(core::arch::aarch64::vbslq_f32(
                            in_tol,
                            c_shadow,
                            core::arch::aarch64::vdupq_n_f32(-1.0),
                        )),
                    )
                };
                let refl: Vec3 = if do_refl {
                    let rr: f32 = core::arch::aarch64::vaddvq_f32(core::arch::aarch64::vmulq_f32(
                        wt,
                        core::arch::aarch64::vld1q_f32(cell.refl_r.as_ptr()),
                    )) * inv_ws;
                    let rg: f32 = core::arch::aarch64::vaddvq_f32(core::arch::aarch64::vmulq_f32(
                        wt,
                        core::arch::aarch64::vld1q_f32(cell.refl_g.as_ptr()),
                    )) * inv_ws;
                    let rb: f32 = core::arch::aarch64::vaddvq_f32(core::arch::aarch64::vmulq_f32(
                        wt,
                        core::arch::aarch64::vld1q_f32(cell.refl_b.as_ptr()),
                    )) * inv_ws;
                    Vec3::new(rr, rg, rb)
                } else {
                    Vec3::zero()
                };
                let (gi, ao): (Vec3, f32) = if gi_active {
                    let gr: f32 = core::arch::aarch64::vaddvq_f32(core::arch::aarch64::vmulq_f32(
                        wt,
                        core::arch::aarch64::vld1q_f32(cell.gi_r.as_ptr()),
                    )) * inv_ws;
                    let gg: f32 = core::arch::aarch64::vaddvq_f32(core::arch::aarch64::vmulq_f32(
                        wt,
                        core::arch::aarch64::vld1q_f32(cell.gi_g.as_ptr()),
                    )) * inv_ws;
                    let gb: f32 = core::arch::aarch64::vaddvq_f32(core::arch::aarch64::vmulq_f32(
                        wt,
                        core::arch::aarch64::vld1q_f32(cell.gi_b.as_ptr()),
                    )) * inv_ws;
                    let ao_v: f32 =
                        core::arch::aarch64::vaddvq_f32(core::arch::aarch64::vmulq_f32(
                            wt,
                            core::arch::aarch64::vld1q_f32(cell.ao.as_ptr()),
                        )) * inv_ws;
                    (Vec3::new(gr, gg, gb), ao_v)
                } else {
                    (Vec3::zero(), 1.0)
                };
                (1, sh, s_min, s_max, refl, gi, ao)
            }
        }
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: `CachedProbeCell` arrays are 16-byte aligned; SSE2 is mandatory on `x86_64`.
            unsafe {
                let d_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(depth);
                let c_depth: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(cell.depth.as_ptr());
                let c_tscale: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(cell.tol_scale.as_ptr());
                let c_tbias: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(cell.tol_bias.as_ptr());
                let c_vbits: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_castsi128_ps(core::arch::x86_64::_mm_load_si128(
                        cell.valid_u32
                            .as_ptr()
                            .cast::<core::arch::x86_64::__m128i>(),
                    ));
                let abs_mask: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(-0.0);
                let d_diff: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_andnot_ps(
                    abs_mask,
                    core::arch::x86_64::_mm_sub_ps(d_v, c_depth),
                );
                let tol: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    c_tbias,
                    core::arch::x86_64::_mm_mul_ps(d_v, c_tscale),
                );
                let in_tol: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                    c_vbits,
                    core::arch::x86_64::_mm_cmple_ps(d_diff, tol),
                );
                let one: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(1.0);
                let bws_v: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(bws.as_ptr());
                let wt_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_set1_ps(1e-4),
                    core::arch::x86_64::_mm_mul_ps(
                        bws_v,
                        core::arch::x86_64::_mm_sub_ps(
                            one,
                            core::arch::x86_64::_mm_div_ps(d_diff, tol),
                        ),
                    ),
                );
                let wt: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(in_tol, wt_raw);
                let w_sum: f32 = Renderer3D::sse_hsum_4x(wt);
                if w_sum <= 1e-5 {
                    return (0, 1.0, 2.0, -1.0, Vec3::zero(), Vec3::zero(), 1.0);
                }
                let inv_ws: f32 = 1.0 / w_sum;
                let c_shadow: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(cell.shadow.as_ptr());
                let sh: f32 =
                    Renderer3D::sse_hsum_4x(core::arch::x86_64::_mm_mul_ps(wt, c_shadow)) * inv_ws;
                let (s_min, s_max): (f32, f32) = if gi_active {
                    (sh, sh)
                } else {
                    let s_min_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_or_ps(
                        core::arch::x86_64::_mm_and_ps(in_tol, c_shadow),
                        core::arch::x86_64::_mm_andnot_ps(
                            in_tol,
                            core::arch::x86_64::_mm_set1_ps(2.0),
                        ),
                    );
                    let s_max_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_or_ps(
                        core::arch::x86_64::_mm_and_ps(in_tol, c_shadow),
                        core::arch::x86_64::_mm_andnot_ps(
                            in_tol,
                            core::arch::x86_64::_mm_set1_ps(-1.0),
                        ),
                    );
                    (
                        Renderer3D::sse_hmin_4x(s_min_v),
                        Renderer3D::sse_hmax_4x(s_max_v),
                    )
                };
                let refl: Vec3 = if do_refl {
                    let rr: f32 = Renderer3D::sse_hsum_4x(core::arch::x86_64::_mm_mul_ps(
                        wt,
                        core::arch::x86_64::_mm_load_ps(cell.refl_r.as_ptr()),
                    )) * inv_ws;
                    let rg: f32 = Renderer3D::sse_hsum_4x(core::arch::x86_64::_mm_mul_ps(
                        wt,
                        core::arch::x86_64::_mm_load_ps(cell.refl_g.as_ptr()),
                    )) * inv_ws;
                    let rb: f32 = Renderer3D::sse_hsum_4x(core::arch::x86_64::_mm_mul_ps(
                        wt,
                        core::arch::x86_64::_mm_load_ps(cell.refl_b.as_ptr()),
                    )) * inv_ws;
                    Vec3::new(rr, rg, rb)
                } else {
                    Vec3::zero()
                };
                let (gi, ao): (Vec3, f32) = if gi_active {
                    let gr: f32 = Renderer3D::sse_hsum_4x(core::arch::x86_64::_mm_mul_ps(
                        wt,
                        core::arch::x86_64::_mm_load_ps(cell.gi_r.as_ptr()),
                    )) * inv_ws;
                    let gg: f32 = Renderer3D::sse_hsum_4x(core::arch::x86_64::_mm_mul_ps(
                        wt,
                        core::arch::x86_64::_mm_load_ps(cell.gi_g.as_ptr()),
                    )) * inv_ws;
                    let gb: f32 = Renderer3D::sse_hsum_4x(core::arch::x86_64::_mm_mul_ps(
                        wt,
                        core::arch::x86_64::_mm_load_ps(cell.gi_b.as_ptr()),
                    )) * inv_ws;
                    let ao_v: f32 = Renderer3D::sse_hsum_4x(core::arch::x86_64::_mm_mul_ps(
                        wt,
                        core::arch::x86_64::_mm_load_ps(cell.ao.as_ptr()),
                    )) * inv_ws;
                    (Vec3::new(gr, gg, gb), ao_v)
                } else {
                    (Vec3::zero(), 1.0)
                };
                (1, sh, s_min, s_max, refl, gi, ao)
            }
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            // SAFETY: `CachedProbeCell` arrays are 16-byte aligned; `simd128` is enabled on `wasm32`.
            unsafe {
                let d_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(depth);
                let c_depth: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(cell.depth.as_ptr().cast());
                let c_tscale: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(cell.tol_scale.as_ptr().cast());
                let c_tbias: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(cell.tol_bias.as_ptr().cast());
                let c_vbits: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(cell.valid_u32.as_ptr().cast());
                let d_diff: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_abs(core::arch::wasm32::f32x4_sub(d_v, c_depth));
                let tol: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    c_tbias,
                    core::arch::wasm32::f32x4_mul(d_v, c_tscale),
                );
                let in_tol: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                    c_vbits,
                    core::arch::wasm32::f32x4_le(d_diff, tol),
                );
                let one: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(1.0);
                let bws_v: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(bws.as_ptr().cast());
                let wt_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_splat(1e-4),
                    core::arch::wasm32::f32x4_mul(
                        bws_v,
                        core::arch::wasm32::f32x4_sub(
                            one,
                            core::arch::wasm32::f32x4_div(d_diff, tol),
                        ),
                    ),
                );
                let wt: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(in_tol, wt_raw);
                let w_sum: f32 = Renderer3D::wasm_hsum_4x(wt);
                if w_sum <= 1e-5 {
                    return (0, 1.0, 2.0, -1.0, Vec3::zero(), Vec3::zero(), 1.0);
                }
                let inv_ws: f32 = 1.0 / w_sum;
                let c_shadow: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(cell.shadow.as_ptr().cast());
                let sh: f32 =
                    Renderer3D::wasm_hsum_4x(core::arch::wasm32::f32x4_mul(wt, c_shadow)) * inv_ws;
                let (s_min, s_max): (f32, f32) = if gi_active {
                    (sh, sh)
                } else {
                    let s_min_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_bitselect(
                        c_shadow,
                        core::arch::wasm32::f32x4_splat(2.0),
                        in_tol,
                    );
                    let s_max_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_bitselect(
                        c_shadow,
                        core::arch::wasm32::f32x4_splat(-1.0),
                        in_tol,
                    );
                    (
                        Renderer3D::wasm_hmin_4x(s_min_v),
                        Renderer3D::wasm_hmax_4x(s_max_v),
                    )
                };
                let refl: Vec3 = if do_refl {
                    let rr: f32 = Renderer3D::wasm_hsum_4x(core::arch::wasm32::f32x4_mul(
                        wt,
                        core::arch::wasm32::v128_load(cell.refl_r.as_ptr().cast()),
                    )) * inv_ws;
                    let rg: f32 = Renderer3D::wasm_hsum_4x(core::arch::wasm32::f32x4_mul(
                        wt,
                        core::arch::wasm32::v128_load(cell.refl_g.as_ptr().cast()),
                    )) * inv_ws;
                    let rb: f32 = Renderer3D::wasm_hsum_4x(core::arch::wasm32::f32x4_mul(
                        wt,
                        core::arch::wasm32::v128_load(cell.refl_b.as_ptr().cast()),
                    )) * inv_ws;
                    Vec3::new(rr, rg, rb)
                } else {
                    Vec3::zero()
                };
                let (gi, ao): (Vec3, f32) = if gi_active {
                    let gr: f32 = Renderer3D::wasm_hsum_4x(core::arch::wasm32::f32x4_mul(
                        wt,
                        core::arch::wasm32::v128_load(cell.gi_r.as_ptr().cast()),
                    )) * inv_ws;
                    let gg: f32 = Renderer3D::wasm_hsum_4x(core::arch::wasm32::f32x4_mul(
                        wt,
                        core::arch::wasm32::v128_load(cell.gi_g.as_ptr().cast()),
                    )) * inv_ws;
                    let gb: f32 = Renderer3D::wasm_hsum_4x(core::arch::wasm32::f32x4_mul(
                        wt,
                        core::arch::wasm32::v128_load(cell.gi_b.as_ptr().cast()),
                    )) * inv_ws;
                    let ao_v: f32 = Renderer3D::wasm_hsum_4x(core::arch::wasm32::f32x4_mul(
                        wt,
                        core::arch::wasm32::v128_load(cell.ao.as_ptr().cast()),
                    )) * inv_ws;
                    (Vec3::new(gr, gg, gb), ao_v)
                } else {
                    (Vec3::zero(), 1.0)
                };
                (1, sh, s_min, s_max, refl, gi, ao)
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let mut w_sum: f32 = 0.0;
            let mut s_sum: f32 = 0.0;
            let mut s_min: f32 = 2.0;
            let mut s_max: f32 = -1.0;
            let mut rr_sum: f32 = 0.0;
            let mut rg_sum: f32 = 0.0;
            let mut rb_sum: f32 = 0.0;
            let mut gr_sum: f32 = 0.0;
            let mut gg_sum: f32 = 0.0;
            let mut gb_sum: f32 = 0.0;
            let mut ao_sum: f32 = 0.0;
            let mut valid_matches: u32 = 0;
            let mut rem: u8 = cell.vmask;
            while rem != 0 {
                let item_index: usize = rem.trailing_zeros() as usize;
                rem &= rem - 1;
                let tol: f32 = depth.mul_add(cell.tol_scale[item_index], cell.tol_bias[item_index]);
                let d_diff: f32 = (depth - cell.depth[item_index]).abs();
                if d_diff > tol {
                    continue;
                }
                let wt: f32 = bws[item_index].mul_add(1.0 - d_diff / tol, 1e-4);
                w_sum += wt;
                let sh: f32 = cell.shadow[item_index];
                s_sum = sh.mul_add(wt, s_sum);
                s_min = s_min.min(sh);
                s_max = s_max.max(sh);
                if do_refl {
                    rr_sum = cell.refl_r[item_index].mul_add(wt, rr_sum);
                    rg_sum = cell.refl_g[item_index].mul_add(wt, rg_sum);
                    rb_sum = cell.refl_b[item_index].mul_add(wt, rb_sum);
                }
                if gi_active {
                    gr_sum = cell.gi_r[item_index].mul_add(wt, gr_sum);
                    gg_sum = cell.gi_g[item_index].mul_add(wt, gg_sum);
                    gb_sum = cell.gi_b[item_index].mul_add(wt, gb_sum);
                    ao_sum = cell.ao[item_index].mul_add(wt, ao_sum);
                }
                valid_matches += 1;
            }
            if valid_matches > 0 && w_sum > 1e-5 {
                let inv_ws: f32 = 1.0 / w_sum;
                (
                    valid_matches,
                    s_sum * inv_ws,
                    s_min,
                    s_max,
                    Vec3::new(rr_sum * inv_ws, rg_sum * inv_ws, rb_sum * inv_ws),
                    Vec3::new(gr_sum * inv_ws, gg_sum * inv_ws, gb_sum * inv_ws),
                    ao_sum * inv_ws,
                )
            } else {
                (0, 1.0, 2.0, -1.0, Vec3::zero(), Vec3::zero(), 1.0)
            }
        }
    }
}

/// Borrowed row view helper for `RtProbeGridSoa`.
impl RtProbeGridSoa {
    /// Borrows row `gy` of width `gw` from this full SoA grid as a zero-copy `RtProbeRowView`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Full SoA probe grid reference.
    /// - `usize` - Coarse probe row index `gy`.
    /// - `usize` - Coarse probe grid width `gw`.
    ///
    /// # Returns
    ///
    /// - `RtProbeRowView<'_>` - Zero-copy borrowed SoA row view.
    #[inline(always)]
    #[must_use]
    pub(crate) fn row_view(&self, gy: usize, gw: usize) -> RtProbeRowView<'_> {
        let Self {
            shadow,
            refl_r,
            refl_g,
            refl_b,
            gi_r,
            gi_g,
            gi_b,
            ao,
            depth,
            nx,
            ny,
            nz,
            valid,
            ..
        } = self;
        let source_val: usize = gy * gw;
        let event_ref: usize = source_val + gw;
        RtProbeRowView {
            shadow: &shadow[source_val..event_ref],
            refl_r: &refl_r[source_val..event_ref],
            refl_g: &refl_g[source_val..event_ref],
            refl_b: &refl_b[source_val..event_ref],
            gi_r: &gi_r[source_val..event_ref],
            gi_g: &gi_g[source_val..event_ref],
            gi_b: &gi_b[source_val..event_ref],
            ao: &ao[source_val..event_ref],
            depth: &depth[source_val..event_ref],
            nx: &nx[source_val..event_ref],
            ny: &ny[source_val..event_ref],
            nz: &nz[source_val..event_ref],
            valid: &valid[source_val..event_ref],
        }
    }
}

/// Default zero-allocation UE5-class `Renderer3D` with identity motion-vector matrices and pre-allocated subsystems.
impl Default for Renderer3D {
    /// Creates an empty `Renderer3D` initialized with identity previous projection, Hi-Z pyramid, Lumen cache, VSM, Clustered Lighting, TSR, and frame governor.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready UE5-class 3D renderer.
    fn default() -> Self {
        Self {
            color_buffer: Vec::new(),
            aa_buffer: Vec::new(),
            depth_buffer: Vec::new(),
            g_tri_idx: Vec::new(),
            luma_buffer: Vec::new(),
            shaded_tris: Vec::new(),
            rgba_scratch: Vec::new(),
            rt_probes: RtProbeGridSoa::default(),
            prev_rt_probes: RtProbeGridSoa::default(),
            has_probe_history: false,
            prev_probe_gw: 0,
            prev_probe_gh: 0,
            prev_probe_rt_mode: RayTracingMode::default(),
            prev_sun_dir: Vec3::zero(),
            rt_probes_wide_denoised: RtProbeGridSoa::default(),
            bloom_a: Vec::new(),
            bloom_b: Vec::new(),
            bloom_tile_active: Vec::new(),
            visible_scratch: Vec::new(),
            cluster_ranges_scratch: Vec::new(),
            projected_verts_scratch: Vec::new(),
            unique_meshes_scratch: HashSet::new(),
            saved_objs_scratch: Vec::new(),
            raster_tris_scratch: Vec::new(),
            tile_counts_scratch: Vec::new(),
            tile_offsets_scratch: Vec::new(),
            tile_cursors_scratch: Vec::new(),
            tile_tri_indices_scratch: Vec::new(),
            gpu_target: GpuCompositeTarget::default(),
            has_taa_history: false,
            prev_vp_m0: 0.0,
            prev_view_proj: Mat4::identity(),
            has_prev_vp: false,
            prev_render_dims: (0, 0),
            prev_rt_step: 0,
            hiz_pyramid: HiZPyramid::default(),
            hiz_occluder_flags_scratch: Vec::new(),
            lumen_cache: LumenRadianceCache::default(),
            light_clusters: LightClusterGrid3D::default(),
            virtual_shadow_map: VirtualShadowMap::default(),
            tsr_upscaler: TsrUpscaler::default(),
            tsr_internal_scratch: Vec::new(),
            frame_governor: AdaptiveFrameGovernor::default(),
            render_graph: RenderGraph3D::default(),
            rt_stride_bias: 0,
            geom_chunks_scratch: Vec::new(),
            adapted_exposure: 1.0,
            frame_index: 0,
            last_world_revision: 0,
            last_quality_fingerprint: 0,
            taa_accumulated_frames: 0,
            cached_world_reuses: 0,
            width: 0,
            height: 0,
            last_stats: RenderStats3D::default(),
        }
    }
}

/// High-FPS UE5-class Deferred GGX PBR + Persistent Multi-Core Tiled SIMD BVH4/BVH8 + Lumen GI + Volumetric Fog + SIMD Bloom + Morphological AA/TAA renderer.
impl Renderer3D {
    /// Evaluates physically inspired Rayleigh + Mie atmospheric sky and HDR solar disk radiance along `dir`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Unit view or reflection direction.
    /// - `&DirectionalLight3D` - Active sky & sun lighting parameters.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR sky radiance.
    #[must_use]
    pub fn sample_sky(dir: Vec3, sun: &DirectionalLight3D) -> Vec3 {
        let up: f32 = dir.get_y().clamp(0.0, 1.0);
        let blend_factor: f32 = up.sqrt();
        let horizon_glow: f32 = (1.0 - up) * (1.0 - up);
        let mut col: Vec3 = sun
            .get_sky_horizon()
            .lerp(sun.get_sky_zenith(), blend_factor)
            .add(sun.get_sky_horizon().scale(horizon_glow * 0.14));
        let sun_dot: f32 = dir.dot(sun.get_direction()).max(0.0);
        if sun_dot > 0.992 {
            let disk: f32 = ((sun_dot - 0.992) / 0.008).clamp(0.0, 1.0);
            col = col.add(sun.get_color().scale(disk * 3.8 + 0.55));
        } else if sun_dot > 0.72 {
            let h1: f32 = ((sun_dot - 0.72) / 0.28).clamp(0.0, 1.0);
            let h2: f32 = h1 * h1;
            let mie: f32 = h2 * h2;
            col = col.add(sun.get_color().scale(mie * 0.58 + h2 * 0.08));
        }
        col
    }

    /// Reconstructs exact world-space position for pixel `(px, py)` at camera depth `depth`.
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Shared per-frame camera basis.
    /// - `usize` - Pixel X coordinate.
    /// - `usize` - Pixel Y coordinate.
    /// - `f32` - Linear camera-space depth (`1 / inv_w`).
    ///
    /// # Returns
    ///
    /// - `(Vec3, Vec3)` - `(world_pos, unnormalized_view_ray_dir)`.
    #[inline(always)]
    #[must_use]
    fn pixel_world_pos(
        frame_context: &DeferredFrameContext,
        px: usize,
        py: usize,
        depth: f32,
    ) -> (Vec3, Vec3) {
        let ndc_x: f32 = 2.0 * (((px as f32) + 0.5) * frame_context.inv_width) - 1.0;
        let ndc_y: f32 = 1.0 - 2.0 * (((py as f32) + 0.5) * frame_context.inv_height);
        let ray_vec: Vec3 = frame_context
            .camera_forward
            .add(frame_context.camera_right_scaled.scale(ndc_x))
            .add(frame_context.camera_up_scaled.scale(ndc_y));
        (
            frame_context.camera_position.add(ray_vec.scale(depth)),
            ray_vec,
        )
    }

    /// Shades a single BVH closest-hit surface given its world-space normal and PBR material.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Hit world-space unit surface normal.
    /// - `PbrMaterial` - Hit surface PBR material.
    /// - `&DirectionalLight3D` - Active directional sun light.
    /// - `bool` - Enables secondary hemisphere sky energy conservation for multi-bounce Lumen GI.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR hit radiance.
    #[inline(always)]
    #[must_use]
    fn shade_surface_hit(
        hit_n: Vec3,
        mat: PbrMaterial,
        sun: &DirectionalLight3D,
        multi_bounce: bool,
    ) -> Vec3 {
        let h_nl: f32 = hit_n.dot(sun.get_direction()).abs().max(0.18);
        let mut col: Vec3 = mat
            .get_base_color()
            .mul(sun.get_color().scale(h_nl))
            .add(mat.get_emissive());
        if multi_bounce {
            let sky_hemi: Vec3 = sun.get_sky_horizon().lerp(
                sun.get_sky_zenith(),
                (hit_n.get_y() * 0.5 + 0.5).clamp(0.0, 1.0),
            );
            col = col.add(mat.get_base_color().mul(sky_hemi.scale(0.32)));
        }
        col
    }

    /// Computes four blue-noise-rotated hemisphere Lumen GI/AO `(dir, inv_dir)` rays for a triangle normal.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Camera-facing unit surface normal.
    /// - `usize` - Starting slot offset inside `GI_HEMI_RING_16` rotated per frame.
    ///
    /// # Returns
    ///
    /// - `[(Vec3, Vec3); 4]` - Four `(gi_dir, inv_gi_dir)` ray tuples.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn compute_gi_ray_quad(vec_value: Vec3, ring_offset: usize) -> [(Vec3, Vec3); 4] {
        let mut dirs: [(Vec3, Vec3); 4] = [(vec_value, vec_value); 4];
        for (idx, slot) in dirs.iter_mut().enumerate() {
            let jit_arr: [f32; 3] = GI_HEMI_RING_16[(ring_offset + idx) & 15];
            let base_jit: Vec3 = Vec3::new(jit_arr[0], jit_arr[1], jit_arr[2]);
            let jit: Vec3 = if vec_value.dot(base_jit) < -0.15 {
                base_jit.scale(-1.0)
            } else {
                base_jit
            };
            let gi_dir: Vec3 = vec_value.add(jit).normalize();
            *slot = (gi_dir, Ray3D::safe_inv_vec(gi_dir));
        }
        dirs
    }

    /// Performs branchless 4-wide SIMD reverse-Z depth testing and G-Buffer triangle ID updates across a contiguous horizontal span inside a tile-local L1 buffer.
    ///
    /// # Arguments
    ///
    /// - `&mut [f32]` - Contiguous tile-local reverse-Z depth span.
    /// - `&mut [u32]` - Contiguous tile-local G-Buffer triangle ID span.
    /// - `f32` - Starting `1/w` depth at the left edge of the span.
    /// - `f32` - Per-pixel `1/w` derivative `d_inv_w_dx`.
    /// - `u32` - Triangle ID to write on depth pass.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one pixel in this span passed the depth test.
    #[inline(always)]
    fn raster_span_simd(
        d_span: &mut [f32],
        g_span: &mut [u32],
        mut inv_w: f32,
        d_inv_w_dx: f32,
        tri_id: u32,
    ) -> bool {
        let len: usize = d_span.len();
        let mut wrote: bool = false;
        let mut idx: usize = 0;
        #[cfg(target_arch = "aarch64")]
        if len >= 4 {
            // SAFETY: `d_span` and `g_span` share identical length `len`, and `idx + 4 <= len` on every iteration; NEON is mandatory on `aarch64`.
            unsafe {
                let d_ptr: *mut f32 = d_span.as_mut_ptr();
                let g_ptr: *mut u32 = g_span.as_mut_ptr();
                let init: [f32; 4] = [
                    inv_w,
                    inv_w + d_inv_w_dx,
                    inv_w + d_inv_w_dx * 2.0,
                    inv_w + d_inv_w_dx * 3.0,
                ];
                let mut v_w: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(init.as_ptr());
                let v_step: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(d_inv_w_dx * 4.0);
                let v_tid: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vdupq_n_u32(tri_id);
                let mut any_hit: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vdupq_n_u32(0);
                while idx + 4 <= len {
                    let cur_d: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vld1q_f32(d_ptr.add(idx));
                    let cmp: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcgtq_f32(v_w, cur_d);
                    let cur_g: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vld1q_u32(g_ptr.add(idx));
                    let next_d: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vbslq_f32(cmp, v_w, cur_d);
                    let next_g: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vbslq_u32(cmp, v_tid, cur_g);
                    core::arch::aarch64::vst1q_f32(d_ptr.add(idx), next_d);
                    core::arch::aarch64::vst1q_u32(g_ptr.add(idx), next_g);
                    any_hit = core::arch::aarch64::vorrq_u32(any_hit, cmp);
                    v_w = core::arch::aarch64::vaddq_f32(v_w, v_step);
                    idx += 4;
                }
                if core::arch::aarch64::vmaxvq_u32(any_hit) != 0 {
                    wrote = true;
                }
                inv_w += d_inv_w_dx * (idx as f32);
            }
        }
        #[cfg(target_arch = "x86_64")]
        if len >= 4 {
            // SAFETY: `d_span` and `g_span` share identical length `len`, and `idx + 4 <= len` on every iteration; SSE2 is mandatory on `x86_64`.
            unsafe {
                let d_ptr: *mut f32 = d_span.as_mut_ptr();
                let g_ptr: *mut u32 = g_span.as_mut_ptr();
                let init: [f32; 4] = [
                    inv_w,
                    inv_w + d_inv_w_dx,
                    inv_w + d_inv_w_dx * 2.0,
                    inv_w + d_inv_w_dx * 3.0,
                ];
                let mut v_w: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(init.as_ptr());
                let v_step: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(d_inv_w_dx * 4.0);
                let v_tid: core::arch::x86_64::__m128i =
                    core::arch::x86_64::_mm_set1_epi32(tri_id as i32);
                let mut any_mask: i32 = 0;
                while idx + 4 <= len {
                    let cur_d: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_loadu_ps(d_ptr.add(idx));
                    let cmp: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_cmpgt_ps(v_w, cur_d);
                    let matrix_elems: i32 = core::arch::x86_64::_mm_movemask_ps(cmp);
                    if matrix_elems != 0 {
                        any_mask |= matrix_elems;
                        let next_d: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_or_ps(
                            core::arch::x86_64::_mm_and_ps(cmp, v_w),
                            core::arch::x86_64::_mm_andnot_ps(cmp, cur_d),
                        );
                        core::arch::x86_64::_mm_storeu_ps(d_ptr.add(idx), next_d);
                        let cmp_i: core::arch::x86_64::__m128i =
                            core::arch::x86_64::_mm_castps_si128(cmp);
                        let cur_g: core::arch::x86_64::__m128i =
                            core::arch::x86_64::_mm_loadu_si128(
                                g_ptr.add(idx).cast::<core::arch::x86_64::__m128i>(),
                            );
                        let next_g: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_or_si128(
                            core::arch::x86_64::_mm_and_si128(cmp_i, v_tid),
                            core::arch::x86_64::_mm_andnot_si128(cmp_i, cur_g),
                        );
                        core::arch::x86_64::_mm_storeu_si128(
                            g_ptr.add(idx).cast::<core::arch::x86_64::__m128i>(),
                            next_g,
                        );
                    }
                    v_w = core::arch::x86_64::_mm_add_ps(v_w, v_step);
                    idx += 4;
                }
                if any_mask != 0 {
                    wrote = true;
                }
                inv_w += d_inv_w_dx * (idx as f32);
            }
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        if len >= 4 {
            // SAFETY: `d_span` and `g_span` share identical length `len`, and `idx + 4 <= len` on every iteration; `simd128` is enabled on `wasm32`.
            unsafe {
                let d_ptr: *mut f32 = d_span.as_mut_ptr();
                let g_ptr: *mut u32 = g_span.as_mut_ptr();
                let init: [f32; 4] = [
                    inv_w,
                    inv_w + d_inv_w_dx,
                    inv_w + d_inv_w_dx * 2.0,
                    inv_w + d_inv_w_dx * 3.0,
                ];
                let mut v_w: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(init.as_ptr().cast());
                let v_step: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(d_inv_w_dx * 4.0);
                let v_tid: core::arch::wasm32::v128 = core::arch::wasm32::u32x4_splat(tri_id);
                let mut any_hit: core::arch::wasm32::v128 = core::arch::wasm32::u32x4_splat(0);
                while idx + 4 <= len {
                    let cur_d: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_load(d_ptr.add(idx).cast());
                    let cmp: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_gt(v_w, cur_d);
                    let cur_g: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_load(g_ptr.add(idx).cast());
                    let next_d: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_bitselect(v_w, cur_d, cmp);
                    let next_g: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_bitselect(v_tid, cur_g, cmp);
                    core::arch::wasm32::v128_store(d_ptr.add(idx).cast(), next_d);
                    core::arch::wasm32::v128_store(g_ptr.add(idx).cast(), next_g);
                    any_hit = core::arch::wasm32::v128_or(any_hit, cmp);
                    v_w = core::arch::wasm32::f32x4_add(v_w, v_step);
                    idx += 4;
                }
                if core::arch::wasm32::v128_any_true(any_hit) {
                    wrote = true;
                }
                inv_w += d_inv_w_dx * (idx as f32);
            }
        }
        while idx < len {
            if inv_w > d_span[idx] {
                d_span[idx] = inv_w;
                g_span[idx] = tri_id;
                wrote = true;
            }
            inv_w += d_inv_w_dx;
            idx += 1;
        }
        wrote
    }

    /// Fused Barrier 1 worker executing L1-hot `64x64` tiled G-Buffer clear, binned SIMD triangle rasterization, visible-tri bitset marking, and coherent 2x2 probe packet raytracing.
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Immutable per-frame camera, sun, and RT parameters.
    /// - `&TileRasterProbeInputs<'_>` - Read-only binned triangles, shading records, BVH4/BVH8, and object-space dynamic instances.
    /// - `usize` - Inclusive start tile index.
    /// - `usize` - Exclusive end tile index.
    /// - `(usize, usize, RtProbeGridMutPtrs)` - Writable base addresses `(depth_base, gtri_base, probe_ptrs)`.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - `(total_rays, probe_reproj_hits)` traced and reused across `[tile_start..tile_end)`.
    unsafe fn raster_and_trace_tiles(
        frame_context: &DeferredFrameContext,
        inputs: &TileRasterProbeInputs<'_>,
        tile_start: usize,
        tile_end: usize,
        outputs: (usize, usize, RtProbeGridMutPtrs),
    ) -> (usize, usize) {
        let (depth_base, gtri_base, probe_ptrs): (usize, usize, RtProbeGridMutPtrs) = outputs;
        let width_val: usize = frame_context.width;
        let height_val: usize = frame_context.height;
        let gw: usize = frame_context.grid_width;
        let gh: usize = frame_context.grid_height;
        let step: usize = frame_context.raytrace_step;
        let half_step: usize = step / 2;
        let tile_px: usize = inputs.tile_px;
        let tiles_x: usize = inputs.tiles_x;
        let use_soft_shadows: bool =
            frame_context.raytrace_mode == RayTracingMode::FullPathTracedGi;
        let multi_bounce_refl: bool = frame_context.reflection_bounces >= 2;
        let sun_dir: Vec3 = frame_context.sun.get_direction();
        let inv_sun: Vec3 = frame_context.inv_sun_dir;
        let soft_rays: [(Vec3, Vec3); 16] = frame_context.soft_shadow_rays;
        let frame_idx_cur: usize = frame_context.frame_index;
        let gi_ring_offset: usize = (frame_idx_cur & 3) * 4;
        let mut local_depth_uninit: [MaybeUninit<f32>;
            ENGINE3D_TILE_MAX_PX * ENGINE3D_TILE_MAX_PX] =
            [const { MaybeUninit::uninit() }; ENGINE3D_TILE_MAX_PX * ENGINE3D_TILE_MAX_PX];
        let mut local_gtri_uninit: [MaybeUninit<u32>; ENGINE3D_TILE_MAX_PX * ENGINE3D_TILE_MAX_PX] =
            [const { MaybeUninit::uninit() }; ENGINE3D_TILE_MAX_PX * ENGINE3D_TILE_MAX_PX];
        let mut static_shadow_cache: u32 = u32::MAX;
        let mut dyn_shadow_cache: u32 = u32::MAX;
        let mut gi_cache: [(u32, [(Vec3, Vec3); 4]); 4] =
            [(u32::MAX, [(Vec3::zero(), Vec3::zero()); 4]); 4];
        let mut gi_cache_cursor: usize = 0;
        let mut total_rays: usize = 0;
        let mut reproj_hits: usize = 0;
        for tile_id in tile_start..tile_end {
            let tx: usize = tile_id % tiles_x;
            let ty: usize = tile_id / tiles_x;
            let px0: usize = tx * tile_px;
            let py0: usize = ty * tile_px;
            let px1: usize = (px0 + tile_px).min(width_val);
            let py1: usize = (py0 + tile_px).min(height_val);
            let tw: usize = px1 - px0;
            let th: usize = py1 - py0;
            let t_pixels: usize = tw * th;
            if t_pixels == 0 {
                continue;
            }
            // SAFETY: Immediately fills all `t_pixels` elements with `0.0` / `u32::MAX` before creating initialized slices.
            let (local_depth, local_gtri): (&mut [f32], &mut [u32]) = unsafe {
                let dp: *mut f32 = local_depth_uninit.as_mut_ptr().cast::<f32>();
                let gp: *mut u32 = local_gtri_uninit.as_mut_ptr().cast::<u32>();
                let ds: &mut [f32] = from_raw_parts_mut(dp, t_pixels);
                let gs: &mut [u32] = from_raw_parts_mut(gp, t_pixels);
                ds.fill(0.0);
                gs.fill(u32::MAX);
                (ds, gs)
            };
            let bin_start: usize = inputs.tile_offsets[tile_id] as usize;
            let bin_end: usize = inputs.tile_offsets[tile_id + 1] as usize;
            let px0_i: i32 = px0 as i32;
            let px1_last_i: i32 = (px1 - 1) as i32;
            let py0_i: i32 = py0 as i32;
            let py1_last_i: i32 = (py1 - 1) as i32;
            for &tri_slot in inputs.tile_tri_indices[bin_start..bin_end].iter() {
                let tri: &RasterTri2D = &inputs.raster_tris[tri_slot as usize];
                let py_start: i32 = tri.min_y.max(py0_i);
                let py_end: i32 = tri.max_y.min(py1_last_i);
                if py_start > py_end {
                    continue;
                }
                let dy: f32 = (py_start - tri.min_y) as f32;
                let mut w0_row: f32 = tri.dw_dy[0].mul_add(dy, tri.w_start[0]);
                let mut w1_row: f32 = tri.dw_dy[1].mul_add(dy, tri.w_start[1]);
                let mut w2_row: f32 = tri.dw_dy[2].mul_add(dy, tri.w_start[2]);
                let mut inv_w_row: f32 = tri.d_inv_w_dy.mul_add(dy, tri.inv_w_start);
                let mut row_off: usize = ((py_start - py0_i) as usize) * tw;
                let min_x: i32 = tri.min_x;
                let k_tile_min: i32 = (px0_i - min_x).max(0);
                let k_tile_max: i32 = (px1_last_i - min_x).min(tri.span_max);
                if k_tile_min > k_tile_max {
                    continue;
                }
                let k_tile_min_f: f32 = k_tile_min as f32;
                let k_tile_max_f: f32 = k_tile_max as f32;
                let tri_id: u32 = tri.tri_id;
                let slopes: [f32; 3] = tri.slopes;
                let neg_inv_slopes: [f32; 3] = tri.neg_inv_slopes;
                let d_inv_w_dx: f32 = tri.d_inv_w_dx;
                for _py in py_start..=py_end {
                    let vals: [f32; 3] = [w0_row + 1e-5, w1_row + 1e-5, w2_row + 1e-5];
                    let mut k_lo: f32 = k_tile_min_f;
                    let mut k_hi: f32 = k_tile_max_f;
                    let mut valid_span: bool = true;
                    for event_ref in 0..3 {
                        let slope: f32 = slopes[event_ref];
                        let val: f32 = vals[event_ref];
                        if slope > 1e-9 {
                            k_lo = k_lo.max((val * neg_inv_slopes[event_ref]).ceil());
                        } else if slope < -1e-9 {
                            k_hi = k_hi.min((val * neg_inv_slopes[event_ref]).floor());
                        } else if val < 0.0 {
                            valid_span = false;
                            break;
                        }
                    }
                    if valid_span && k_lo <= k_hi {
                        let start_k: i32 = (k_lo as i32).max(k_tile_min);
                        let end_k: i32 = (k_hi as i32).min(k_tile_max);
                        if start_k <= end_k {
                            let inv_w_start_k: f32 = d_inv_w_dx.mul_add(start_k as f32, inv_w_row);
                            let lx0: usize = (min_x + start_k - px0_i) as usize;
                            let lx1: usize = (min_x + end_k - px0_i) as usize;
                            let _: bool = Self::raster_span_simd(
                                &mut local_depth[(row_off + lx0)..=(row_off + lx1)],
                                &mut local_gtri[(row_off + lx0)..=(row_off + lx1)],
                                inv_w_start_k,
                                d_inv_w_dx,
                                tri_id,
                            );
                        }
                    }
                    w0_row += tri.dw_dy[0];
                    w1_row += tri.dw_dy[1];
                    w2_row += tri.dw_dy[2];
                    inv_w_row += tri.d_inv_w_dy;
                    row_off += tw;
                }
            }
            for ly in 0..th {
                let dst_off: usize = (py0 + ly) * width_val + px0;
                let src_off: usize = ly * tw;
                // SAFETY: Tiles cover strictly disjoint `(px0..px1) x (py0..py1)` rectangles inside the global G-Buffer.
                unsafe {
                    (depth_base as *mut f32)
                        .add(dst_off)
                        .copy_from_nonoverlapping(local_depth.as_ptr().add(src_off), tw);
                    (gtri_base as *mut u32)
                        .add(dst_off)
                        .copy_from_nonoverlapping(local_gtri.as_ptr().add(src_off), tw);
                }
            }
            if step == 0 {
                continue;
            }
            let gx0: usize = px0 / step;
            let gx1: usize = px1.div_ceil(step).min(gw);
            let gy0: usize = py0 / step;
            let gy1: usize = py1.div_ceil(step).min(gh);
            let mut gy_base: usize = gy0;
            while gy_base < gy1 {
                let mut gx_base: usize = gx0;
                while gx_base < gx1 {
                    let coords: [(usize, usize); 4] = [
                        (gx_base, gy_base),
                        (gx_base + 1, gy_base),
                        (gx_base, gy_base + 1),
                        (gx_base + 1, gy_base + 1),
                    ];
                    let mut valid_mask: u8 = 0;
                    let mut shadow_mask: u8 = 0;
                    let mut refl_mask: u8 = 0;
                    let mut gi_mask: u8 = 0;
                    let mut p_idx_4: [usize; 4] = [0; 4];
                    let mut tid_4: [usize; 4] = [0; 4];
                    let mut depth_4: [f32; 4] = [0.0; 4];
                    let mut world_p_4: [Vec3; 4] = [Vec3::zero(); 4];
                    let mut origin_4: [Vec3; 4] = [Vec3::zero(); 4];
                    let mut normal_4: [Vec3; 4] = [Vec3::zero(); 4];
                    let mut ray_vec_4: [Vec3; 4] = [Vec3::zero(); 4];
                    let reuse_block: bool = inputs.prev_probes.is_some()
                        && (((gx_base >> 1) + (gy_base >> 1) + inputs.probe_checker_parity) & 1)
                            != 0;
                    let mut sh_pkt: RayPacket4 = RayPacket4 {
                        ox: [0.0; 4],
                        oy: [0.0; 4],
                        oz: [0.0; 4],
                        dx: [sun_dir.get_x(); 4],
                        dy: [sun_dir.get_y(); 4],
                        dz: [sun_dir.get_z(); 4],
                        ix: [inv_sun.get_x(); 4],
                        iy: [inv_sun.get_y(); 4],
                        iz: [inv_sun.get_z(); 4],
                    };
                    let mut refl_dir_4: [Vec3; 4] = [Vec3::zero(); 4];
                    let mut refl_pkt: RayPacket4 = sh_pkt;
                    let mut gi_dir_4: [Vec3; 4] = [Vec3::zero(); 4];
                    let mut gi_pkt: RayPacket4 = sh_pkt;
                    let mut out_shadow: [f32; 4] = [1.0; 4];
                    let mut out_refl: [Vec3; 4] = [frame_context.sun.get_sky_horizon(); 4];
                    let mut out_gi: [Vec3; 4] = [Vec3::zero(); 4];
                    let mut out_ao: [f32; 4] = [1.0; 4];
                    for lane in 0..4 {
                        let (gx, gy): (usize, usize) = coords[lane];
                        if gx >= gx1 || gy >= gy1 {
                            continue;
                        }
                        let pidx: usize = gy * gw + gx;
                        p_idx_4[lane] = pidx;
                        let px: usize = (gx * step + half_step).min(width_val - 1);
                        let py: usize = (gy * step + half_step).min(height_val - 1);
                        let l_off: usize = (py - py0) * tw + (px - px0);
                        let tid: u32 = local_gtri[l_off];
                        if tid == u32::MAX {
                            // SAFETY: Probe index `(gx, gy)` belongs exclusively to this tile.
                            unsafe {
                                probe_ptrs.write_invalid(pidx);
                            }
                            continue;
                        }
                        let inv_w: f32 = local_depth[l_off];
                        let depth: f32 = 1.0 / inv_w.max(1e-6);
                        let tri_idx: usize = tid as usize;
                        let tri: &GShadeTri = &inputs.shaded_tris[tri_idx];
                        let (world_p, ray_vec): (Vec3, Vec3) =
                            Self::pixel_world_pos(frame_context, px, py, depth);
                        let origin: Vec3 = world_p.add(tri.shade_n.scale(0.08));
                        let bit: u8 = 1_u8 << lane;
                        valid_mask |= bit;
                        tid_4[lane] = tri_idx;
                        depth_4[lane] = depth;
                        world_p_4[lane] = world_p;
                        origin_4[lane] = origin;
                        normal_4[lane] = tri.shade_n;
                        ray_vec_4[lane] = ray_vec;
                        if reuse_block
                            && let Some(prev) = inputs.prev_probes
                            && let Some(reproj) = LumenRadianceCache::reproject_world_to_prev_probe(
                                world_p,
                                &inputs.prev_view_proj,
                                inputs.prev_render_dims,
                                (inputs.prev_rt_step, inputs.prev_gw, inputs.prev_gh),
                            )
                        {
                            let prev_idx: usize = reproj.get_prev_index();
                            if prev_idx < prev.valid.len() && prev.valid[prev_idx] != 0 {
                                let wdx: f32 = world_p.get_x() - prev.world_x[prev_idx];
                                let wdy: f32 = world_p.get_y() - prev.world_y[prev_idx];
                                let wdz: f32 = world_p.get_z() - prev.world_z[prev_idx];
                                let wdist_sq: f32 = wdx.mul_add(wdx, wdy.mul_add(wdy, wdz * wdz));
                                let ndot: f32 = tri.shade_n.get_x().mul_add(
                                    prev.nx[prev_idx],
                                    tri.shade_n.get_y().mul_add(
                                        prev.ny[prev_idx],
                                        tri.shade_n.get_z() * prev.nz[prev_idx],
                                    ),
                                );
                                let max_wdist: f32 = depth.mul_add(0.018, 0.30);
                                let d_tol: f32 = reproj.get_prev_depth().mul_add(0.08, 0.25);
                                if wdist_sq <= max_wdist * max_wdist
                                    && ndot >= 0.94
                                    && (reproj.get_prev_depth() - prev.depth[prev_idx]).abs()
                                        <= d_tol
                                {
                                    out_shadow[lane] = prev.shadow[prev_idx];
                                    out_refl[lane] = Vec3::new(
                                        prev.refl_r[prev_idx],
                                        prev.refl_g[prev_idx],
                                        prev.refl_b[prev_idx],
                                    );
                                    out_gi[lane] = Vec3::new(
                                        prev.gi_r[prev_idx],
                                        prev.gi_g[prev_idx],
                                        prev.gi_b[prev_idx],
                                    );
                                    out_ao[lane] = prev.ao[prev_idx];
                                    reproj_hits += 1;
                                    continue;
                                }
                            }
                        }
                        if let Some(clusters) = inputs.light_clusters {
                            let uv_x: f32 = ((px as f32) + 0.5) * frame_context.inv_width;
                            let uv_y: f32 = ((py as f32) + 0.5) * frame_context.inv_height;
                            let local_irrad: Vec3 = clusters.evaluate_irradiance_fast(
                                world_p,
                                tri.shade_n,
                                (uv_x, uv_y, depth),
                            );
                            out_gi[lane] = out_gi[lane].add(local_irrad);
                        }
                        let pattern: usize = (gx & 1) | ((gy & 1) << 1);
                        let blue_slot: usize = (gx.wrapping_mul(73)
                            ^ gy.wrapping_mul(151)
                            ^ frame_idx_cur.wrapping_mul(11))
                            & 15;
                        if tri.n_dot_l > 0.02 {
                            if inputs.use_vsm_far_shadows
                                && depth > 42.0
                                && let Some(vsm) = inputs.vsm
                            {
                                out_shadow[lane] =
                                    vsm.sample_visibility(world_p, tri.shade_n, sun_dir);
                            } else {
                                shadow_mask |= bit;
                                total_rays += 1;
                                let (s_dir, s_inv): (Vec3, Vec3) = if use_soft_shadows {
                                    soft_rays[blue_slot]
                                } else {
                                    (sun_dir, inv_sun)
                                };
                                sh_pkt.ox[lane] = origin.get_x();
                                sh_pkt.oy[lane] = origin.get_y();
                                sh_pkt.oz[lane] = origin.get_z();
                                sh_pkt.dx[lane] = s_dir.get_x();
                                sh_pkt.dy[lane] = s_dir.get_y();
                                sh_pkt.dz[lane] = s_dir.get_z();
                                sh_pkt.ix[lane] = s_inv.get_x();
                                sh_pkt.iy[lane] = s_inv.get_y();
                                sh_pkt.iz[lane] = s_inv.get_z();
                            }
                        }
                        if tri.do_refl {
                            let view_in: Vec3 = ray_vec.normalize();
                            let rdir: Vec3 = view_in.reflect(tri.shade_n).normalize();
                            refl_dir_4[lane] = rdir;
                            if depth > 64.0 {
                                out_refl[lane] = Self::sample_sky(rdir, &frame_context.sun);
                            } else {
                                let rinv: Vec3 = Ray3D::safe_inv_vec(rdir);
                                refl_mask |= bit;
                                total_rays += 1;
                                refl_pkt.ox[lane] = origin.get_x();
                                refl_pkt.oy[lane] = origin.get_y();
                                refl_pkt.oz[lane] = origin.get_z();
                                refl_pkt.dx[lane] = rdir.get_x();
                                refl_pkt.dy[lane] = rdir.get_y();
                                refl_pkt.dz[lane] = rdir.get_z();
                                refl_pkt.ix[lane] = rinv.get_x();
                                refl_pkt.iy[lane] = rinv.get_y();
                                refl_pkt.iz[lane] = rinv.get_z();
                            }
                        }
                        if use_soft_shadows {
                            if depth > 52.0 {
                                out_gi[lane] = out_gi[lane]
                                    .add(frame_context.sun.get_sky_horizon().scale(0.18));
                                out_ao[lane] = 0.88;
                            } else {
                                let quad: [(Vec3, Vec3); 4] = if gi_cache[0].0 == tid {
                                    gi_cache[0].1
                                } else if gi_cache[1].0 == tid {
                                    gi_cache[1].1
                                } else if gi_cache[2].0 == tid {
                                    gi_cache[2].1
                                } else if gi_cache[3].0 == tid {
                                    gi_cache[3].1
                                } else {
                                    let computed: [(Vec3, Vec3); 4] =
                                        Self::compute_gi_ray_quad(tri.shade_n, gi_ring_offset);
                                    gi_cache[gi_cache_cursor] = (tid, computed);
                                    gi_cache_cursor = (gi_cache_cursor + 1) & 3;
                                    computed
                                };
                                let (gdir, ginv): (Vec3, Vec3) = quad[pattern];
                                gi_dir_4[lane] = gdir;
                                gi_mask |= bit;
                                total_rays += 1;
                                gi_pkt.ox[lane] = origin.get_x();
                                gi_pkt.oy[lane] = origin.get_y();
                                gi_pkt.oz[lane] = origin.get_z();
                                gi_pkt.dx[lane] = gdir.get_x();
                                gi_pkt.dy[lane] = gdir.get_y();
                                gi_pkt.dz[lane] = gdir.get_z();
                                gi_pkt.ix[lane] = ginv.get_x();
                                gi_pkt.iy[lane] = ginv.get_y();
                                gi_pkt.iz[lane] = ginv.get_z();
                            }
                        }
                    }
                    if shadow_mask != 0 {
                        let occ: u8 = World3D::trace_any_shadow_packet4_with_instances(
                            inputs.static_bvh,
                            inputs.dyn_instances,
                            inputs.local_bvhs,
                            &sh_pkt,
                            shadow_mask,
                            (0.05, 140.0),
                            (&mut static_shadow_cache, &mut dyn_shadow_cache),
                        );
                        let mut matrix_elems: u8 = occ;
                        while matrix_elems != 0 {
                            let lane: usize = matrix_elems.trailing_zeros() as usize;
                            matrix_elems &= matrix_elems - 1;
                            out_shadow[lane] = 0.22;
                        }
                    }
                    if refl_mask != 0 {
                        let refl_hits: [Option<(f32, Vec3, PbrMaterial)>; 4] = if refl_mask
                            .count_ones()
                            >= 2
                        {
                            World3D::trace_closest_packet4_with_instances(
                                inputs.static_bvh,
                                inputs.dyn_instances,
                                inputs.local_bvhs,
                                &refl_pkt,
                                refl_mask,
                                (0.08, 100.0),
                            )
                        } else {
                            let lane: usize = refl_mask.trailing_zeros() as usize;
                            let rdir: Vec3 = refl_dir_4[lane];
                            let rinv: Vec3 =
                                Vec3::new(refl_pkt.ix[lane], refl_pkt.iy[lane], refl_pkt.iz[lane]);
                            let mut single: [Option<(f32, Vec3, PbrMaterial)>; 4] = [None; 4];
                            single[lane] = World3D::trace_closest_with_instances(
                                inputs.static_bvh,
                                inputs.dyn_instances,
                                inputs.local_bvhs,
                                (origin_4[lane], rdir, rinv),
                                (0.08, 100.0),
                            );
                            single
                        };
                        let mut rm: u8 = refl_mask;
                        while rm != 0 {
                            let lane: usize = rm.trailing_zeros() as usize;
                            rm &= rm - 1;
                            let rdir: Vec3 = refl_dir_4[lane];
                            out_refl[lane] = match refl_hits[lane] {
                                Some((hit_t, hit_n, hit_mat)) => {
                                    let mut hit_rad: Vec3 = Self::shade_surface_hit(
                                        hit_n,
                                        hit_mat,
                                        &frame_context.sun,
                                        use_soft_shadows,
                                    );
                                    if multi_bounce_refl
                                        && hit_t < 30.0
                                        && depth_4[lane] < 32.0
                                        && hit_mat.get_reflectivity() > 0.55
                                    {
                                        let p2: Vec3 = origin_4[lane]
                                            .add(rdir.scale(hit_t))
                                            .add(hit_n.scale(0.08));
                                        let r2: Vec3 = rdir.reflect(hit_n).normalize();
                                        let inv_r2: Vec3 = Ray3D::safe_inv_vec(r2);
                                        total_rays += 1;
                                        let bounce2: Vec3 =
                                            match World3D::trace_closest_with_instances(
                                                inputs.static_bvh,
                                                inputs.dyn_instances,
                                                inputs.local_bvhs,
                                                (p2, r2, inv_r2),
                                                (0.08, 56.0),
                                            ) {
                                                Some((_, n2, m2)) => Self::shade_surface_hit(
                                                    n2,
                                                    m2,
                                                    &frame_context.sun,
                                                    false,
                                                ),
                                                None => Self::sample_sky(r2, &frame_context.sun),
                                            };
                                        hit_rad = hit_rad.lerp(
                                            bounce2,
                                            (hit_mat.get_reflectivity() * 0.45).clamp(0.0, 0.5),
                                        );
                                    }
                                    hit_rad
                                }
                                None => Self::sample_sky(rdir, &frame_context.sun),
                            };
                        }
                    }
                    if gi_mask != 0 {
                        let gi_hits: [Option<(f32, Vec3, PbrMaterial)>; 4] =
                            if gi_mask.count_ones() >= 2 {
                                World3D::trace_closest_packet4_with_instances(
                                    inputs.static_bvh,
                                    inputs.dyn_instances,
                                    inputs.local_bvhs,
                                    &gi_pkt,
                                    gi_mask,
                                    (0.06, 20.0),
                                )
                            } else {
                                let lane: usize = gi_mask.trailing_zeros() as usize;
                                let gdir: Vec3 = gi_dir_4[lane];
                                let ginv: Vec3 =
                                    Vec3::new(gi_pkt.ix[lane], gi_pkt.iy[lane], gi_pkt.iz[lane]);
                                let mut single: [Option<(f32, Vec3, PbrMaterial)>; 4] = [None; 4];
                                single[lane] = World3D::trace_closest_with_instances(
                                    inputs.static_bvh,
                                    inputs.dyn_instances,
                                    inputs.local_bvhs,
                                    (origin_4[lane], gdir, ginv),
                                    (0.06, 20.0),
                                );
                                single
                            };
                        let mut gm: u8 = gi_mask;
                        while gm != 0 {
                            let lane: usize = gm.trailing_zeros() as usize;
                            gm &= gm - 1;
                            let gdir: Vec3 = gi_dir_4[lane];
                            match gi_hits[lane] {
                                Some((dist, hit_n, hit_mat)) => {
                                    let mut bounce: Vec3 = Self::shade_surface_hit(
                                        hit_n,
                                        hit_mat,
                                        &frame_context.sun,
                                        true,
                                    );
                                    if let Some(cache) = inputs.lumen_cache {
                                        let hit_pos: Vec3 = origin_4[lane].add(gdir.scale(dist));
                                        if let Some((cached_irrad, _, _)) = cache.lookup(
                                            hit_pos,
                                            hit_n,
                                            frame_context.camera_position,
                                        ) {
                                            bounce = bounce.add(
                                                hit_mat
                                                    .get_base_color()
                                                    .mul(cached_irrad.scale(0.55)),
                                            );
                                        }
                                    }
                                    let falloff: f32 = (1.0 - dist / 20.0).clamp(0.14, 1.0);
                                    out_gi[lane] = out_gi[lane].add(bounce.scale(0.36 * falloff));
                                    out_ao[lane] = 0.42 + 0.58 * (dist / 14.0).clamp(0.0, 1.0);
                                }
                                None => {
                                    out_gi[lane] = out_gi[lane].add(
                                        Self::sample_sky(gdir, &frame_context.sun).scale(0.20),
                                    );
                                    out_ao[lane] = 1.0;
                                }
                            }
                        }
                    }
                    let mut vm: u8 = valid_mask;
                    while vm != 0 {
                        let lane: usize = vm.trailing_zeros() as usize;
                        vm &= vm - 1;
                        let _: (usize, Vec3) = (tid_4[lane], ray_vec_4[lane]);
                        // SAFETY: Probe index `p_idx_4[lane]` lies within this tile's strictly disjoint probe rectangle.
                        unsafe {
                            probe_ptrs.write_valid(
                                p_idx_4[lane],
                                (out_shadow[lane], out_ao[lane], depth_4[lane]),
                                (out_refl[lane], out_gi[lane], normal_4[lane]),
                            );
                            probe_ptrs.write_world_pos(p_idx_4[lane], world_p_4[lane]);
                        }
                    }
                    gx_base += 2;
                }
                gy_base += 2;
            }
        }
        (total_rays, reproj_hits)
    }

    /// Populates a single L1-stack SoA probe row `dst` (`gw <= 512`) for probe row `gy` with zero heap allocations, optionally skipping GI/AO 3x3 bilateral filtering when GI holds smooth analytic local lighting.
    ///
    /// # Arguments
    ///
    /// - `&RtProbeGridSoa` - Full raw probe SoA grid written by Barrier 1.
    /// - `usize` - Coarse probe grid width `gw <= 512`.
    /// - `usize` - Coarse probe grid height `gh`.
    /// - `usize` - Target probe row index `gy`.
    /// - `(bool, bool)` - `(denoise_shadow_refl, denoise_gi_ao)` bilateral flags.
    /// - `&mut RtProbeRowStack` - Destination L1-stack single-row SoA buffer.
    fn populate_probe_row_stack(
        raw: &RtProbeGridSoa,
        gw: usize,
        gh: usize,
        gy: usize,
        denoise_flags: (bool, bool),
        dst: &mut RtProbeRowStack,
    ) {
        let (denoise, denoise_gi): (bool, bool) = denoise_flags;
        let row_start: usize = gy * gw;
        let row_end: usize = row_start + gw;
        if !denoise {
            dst.shadow[..gw].copy_from_slice(&raw.shadow[row_start..row_end]);
            dst.refl_r[..gw].copy_from_slice(&raw.refl_r[row_start..row_end]);
            dst.refl_g[..gw].copy_from_slice(&raw.refl_g[row_start..row_end]);
            dst.refl_b[..gw].copy_from_slice(&raw.refl_b[row_start..row_end]);
            dst.gi_r[..gw].copy_from_slice(&raw.gi_r[row_start..row_end]);
            dst.gi_g[..gw].copy_from_slice(&raw.gi_g[row_start..row_end]);
            dst.gi_b[..gw].copy_from_slice(&raw.gi_b[row_start..row_end]);
            dst.ao[..gw].copy_from_slice(&raw.ao[row_start..row_end]);
            dst.depth[..gw].copy_from_slice(&raw.depth[row_start..row_end]);
            dst.nx[..gw].copy_from_slice(&raw.nx[row_start..row_end]);
            dst.ny[..gw].copy_from_slice(&raw.ny[row_start..row_end]);
            dst.nz[..gw].copy_from_slice(&raw.nz[row_start..row_end]);
            dst.valid[..gw].copy_from_slice(&raw.valid[row_start..row_end]);
            return;
        }
        let y0: usize = gy.saturating_sub(1);
        let y1: usize = (gy + 1).min(gh - 1);
        let raw_valid: &[u8] = raw.valid.as_slice();
        let raw_depth: &[f32] = raw.depth.as_slice();
        let raw_nx: &[f32] = raw.nx.as_slice();
        let raw_ny: &[f32] = raw.ny.as_slice();
        let raw_nz: &[f32] = raw.nz.as_slice();
        let raw_shadow: &[f32] = raw.shadow.as_slice();
        let raw_rr: &[f32] = raw.refl_r.as_slice();
        let raw_rg: &[f32] = raw.refl_g.as_slice();
        let raw_rb: &[f32] = raw.refl_b.as_slice();
        if !denoise_gi {
            dst.gi_r[..gw].copy_from_slice(&raw.gi_r[row_start..row_end]);
            dst.gi_g[..gw].copy_from_slice(&raw.gi_g[row_start..row_end]);
            dst.gi_b[..gw].copy_from_slice(&raw.gi_b[row_start..row_end]);
            dst.ao[..gw].copy_from_slice(&raw.ao[row_start..row_end]);
            for gx in 0..gw {
                let idx: usize = row_start + gx;
                if raw_valid[idx] == 0 {
                    dst.valid[gx] = 0;
                    continue;
                }
                let c_depth: f32 = raw_depth[idx];
                let c_nx: f32 = raw_nx[idx];
                let c_ny: f32 = raw_ny[idx];
                let c_nz: f32 = raw_nz[idx];
                let x0: usize = gx.saturating_sub(1);
                let x1: usize = (gx + 1).min(gw - 1);
                let depth_tol: f32 = c_depth.mul_add(0.22, 0.75);
                let inv_depth_tol: f32 = 1.0 / depth_tol;
                let mut w_sum: f32 = 0.0;
                let mut s_sum: f32 = 0.0;
                let mut rr_sum: f32 = 0.0;
                let mut rg_sum: f32 = 0.0;
                let mut rb_sum: f32 = 0.0;
                for ny in y0..=y1 {
                    let row_off: usize = ny * gw;
                    let row_wt_diag: f32 = if ny == gy { 1.0 } else { 0.6 };
                    let row_wt_center: f32 = if ny == gy { 1.8 } else { 1.0 };
                    for nx in x0..=x1 {
                        let nb_i: usize = row_off + nx;
                        if raw_valid[nb_i] == 0 {
                            continue;
                        }
                        let ndot: f32 = c_nx.mul_add(
                            raw_nx[nb_i],
                            c_ny.mul_add(raw_ny[nb_i], c_nz * raw_nz[nb_i]),
                        );
                        if ndot < 0.75 {
                            continue;
                        }
                        let d_diff: f32 = (c_depth - raw_depth[nb_i]).abs();
                        if d_diff > depth_tol {
                            continue;
                        }
                        let spatial: f32 = if nx == gx { row_wt_center } else { row_wt_diag };
                        let width_val: f32 = spatial * (1.0 - d_diff * inv_depth_tol);
                        w_sum += width_val;
                        s_sum = raw_shadow[nb_i].mul_add(width_val, s_sum);
                        rr_sum = raw_rr[nb_i].mul_add(width_val, rr_sum);
                        rg_sum = raw_rg[nb_i].mul_add(width_val, rg_sum);
                        rb_sum = raw_rb[nb_i].mul_add(width_val, rb_sum);
                    }
                }
                dst.valid[gx] = 1;
                dst.depth[gx] = c_depth;
                dst.nx[gx] = c_nx;
                dst.ny[gx] = c_ny;
                dst.nz[gx] = c_nz;
                if w_sum > 1e-4 {
                    let inv_w: f32 = 1.0 / w_sum;
                    dst.shadow[gx] = s_sum * inv_w;
                    dst.refl_r[gx] = rr_sum * inv_w;
                    dst.refl_g[gx] = rg_sum * inv_w;
                    dst.refl_b[gx] = rb_sum * inv_w;
                } else {
                    dst.shadow[gx] = raw_shadow[idx];
                    dst.refl_r[gx] = raw_rr[idx];
                    dst.refl_g[gx] = raw_rg[idx];
                    dst.refl_b[gx] = raw_rb[idx];
                }
            }
            return;
        }
        let raw_gr: &[f32] = raw.gi_r.as_slice();
        let raw_gg: &[f32] = raw.gi_g.as_slice();
        let raw_gb: &[f32] = raw.gi_b.as_slice();
        let raw_ao: &[f32] = raw.ao.as_slice();
        for gx in 0..gw {
            let idx: usize = row_start + gx;
            if raw_valid[idx] == 0 {
                dst.valid[gx] = 0;
                continue;
            }
            let c_depth: f32 = raw_depth[idx];
            let c_nx: f32 = raw_nx[idx];
            let c_ny: f32 = raw_ny[idx];
            let c_nz: f32 = raw_nz[idx];
            let x0: usize = gx.saturating_sub(1);
            let x1: usize = (gx + 1).min(gw - 1);
            let depth_tol: f32 = c_depth.mul_add(0.22, 0.75);
            let inv_depth_tol: f32 = 1.0 / depth_tol;
            let mut w_sum: f32 = 0.0;
            let mut s_sum: f32 = 0.0;
            let mut rr_sum: f32 = 0.0;
            let mut rg_sum: f32 = 0.0;
            let mut rb_sum: f32 = 0.0;
            let mut gi_r: f32 = 0.0;
            let mut gi_g: f32 = 0.0;
            let mut gi_b: f32 = 0.0;
            let mut ao_sum: f32 = 0.0;
            for ny in y0..=y1 {
                let row_off: usize = ny * gw;
                let row_wt_diag: f32 = if ny == gy { 1.0 } else { 0.6 };
                let row_wt_center: f32 = if ny == gy { 1.8 } else { 1.0 };
                for nx in x0..=x1 {
                    let nb_i: usize = row_off + nx;
                    if raw_valid[nb_i] == 0 {
                        continue;
                    }
                    let ndot: f32 = c_nx.mul_add(
                        raw_nx[nb_i],
                        c_ny.mul_add(raw_ny[nb_i], c_nz * raw_nz[nb_i]),
                    );
                    if ndot < 0.75 {
                        continue;
                    }
                    let d_diff: f32 = (c_depth - raw_depth[nb_i]).abs();
                    if d_diff > depth_tol {
                        continue;
                    }
                    let spatial: f32 = if nx == gx { row_wt_center } else { row_wt_diag };
                    let width_val: f32 = spatial * (1.0 - d_diff * inv_depth_tol);
                    w_sum += width_val;
                    s_sum = raw_shadow[nb_i].mul_add(width_val, s_sum);
                    rr_sum = raw_rr[nb_i].mul_add(width_val, rr_sum);
                    rg_sum = raw_rg[nb_i].mul_add(width_val, rg_sum);
                    rb_sum = raw_rb[nb_i].mul_add(width_val, rb_sum);
                    gi_r = raw_gr[nb_i].mul_add(width_val, gi_r);
                    gi_g = raw_gg[nb_i].mul_add(width_val, gi_g);
                    gi_b = raw_gb[nb_i].mul_add(width_val, gi_b);
                    ao_sum = raw_ao[nb_i].mul_add(width_val, ao_sum);
                }
            }
            dst.valid[gx] = 1;
            dst.depth[gx] = c_depth;
            dst.nx[gx] = c_nx;
            dst.ny[gx] = c_ny;
            dst.nz[gx] = c_nz;
            if w_sum > 1e-4 {
                let inv_w: f32 = 1.0 / w_sum;
                dst.shadow[gx] = s_sum * inv_w;
                dst.refl_r[gx] = rr_sum * inv_w;
                dst.refl_g[gx] = rg_sum * inv_w;
                dst.refl_b[gx] = rb_sum * inv_w;
                dst.gi_r[gx] = gi_r * inv_w;
                dst.gi_g[gx] = gi_g * inv_w;
                dst.gi_b[gx] = gi_b * inv_w;
                dst.ao[gx] = ao_sum * inv_w;
            } else {
                dst.shadow[gx] = raw_shadow[idx];
                dst.refl_r[gx] = raw_rr[idx];
                dst.refl_g[gx] = raw_rg[idx];
                dst.refl_b[gx] = raw_rb[idx];
                dst.gi_r[gx] = raw_gr[idx];
                dst.gi_g[gx] = raw_gg[idx];
                dst.gi_b[gx] = raw_gb[idx];
                dst.ao[gx] = raw_ao[idx];
            }
        }
    }

    /// Fallback full-grid bilateral denoiser for ultra-wide viewports (`gw > 256`, e.g. 4K).
    ///
    /// # Arguments
    ///
    /// - `&RtProbeGridSoa` - Raw input SoA probe grid.
    /// - `usize` - Coarse grid width `gw`.
    /// - `usize` - Coarse grid height `gh`.
    /// - `&mut RtProbeGridSoa` - Pre-allocated denoised output SoA grid.
    fn denoise_wide_grid(raw: &RtProbeGridSoa, gw: usize, gh: usize, dst: &mut RtProbeGridSoa) {
        dst.resize(gw * gh);
        let dst_ptrs: RtProbeGridMutPtrs = dst.mut_ptrs();
        let grain: usize = (gh / 24).clamp(2, 8);
        parallel_for_ranges(gh, grain, |gy0: usize, gy1: usize| {
            let raw_valid: &[u8] = raw.valid.as_slice();
            let raw_depth: &[f32] = raw.depth.as_slice();
            let raw_nx: &[f32] = raw.nx.as_slice();
            let raw_ny: &[f32] = raw.ny.as_slice();
            let raw_nz: &[f32] = raw.nz.as_slice();
            let raw_shadow: &[f32] = raw.shadow.as_slice();
            let raw_rr: &[f32] = raw.refl_r.as_slice();
            let raw_rg: &[f32] = raw.refl_g.as_slice();
            let raw_rb: &[f32] = raw.refl_b.as_slice();
            let raw_gr: &[f32] = raw.gi_r.as_slice();
            let raw_gg: &[f32] = raw.gi_g.as_slice();
            let raw_gb: &[f32] = raw.gi_b.as_slice();
            let raw_ao: &[f32] = raw.ao.as_slice();
            for gy in gy0..gy1 {
                let row_start: usize = gy * gw;
                let y0: usize = gy.saturating_sub(1);
                let y1: usize = (gy + 1).min(gh - 1);
                for gx in 0..gw {
                    let idx: usize = row_start + gx;
                    if raw_valid[idx] == 0 {
                        // SAFETY: `parallel_for_ranges` yields strictly disjoint rows `[gy0..gy1)`.
                        unsafe {
                            dst_ptrs.write_invalid(idx);
                        }
                        continue;
                    }
                    let c_depth: f32 = raw_depth[idx];
                    let c_nx: f32 = raw_nx[idx];
                    let c_ny: f32 = raw_ny[idx];
                    let c_nz: f32 = raw_nz[idx];
                    let x0: usize = gx.saturating_sub(1);
                    let x1: usize = (gx + 1).min(gw - 1);
                    let depth_tol: f32 = c_depth.mul_add(0.22, 0.75);
                    let inv_depth_tol: f32 = 1.0 / depth_tol;
                    let mut w_sum: f32 = 0.0;
                    let mut s_sum: f32 = 0.0;
                    let mut rr_sum: f32 = 0.0;
                    let mut rg_sum: f32 = 0.0;
                    let mut rb_sum: f32 = 0.0;
                    let mut gi_r: f32 = 0.0;
                    let mut gi_g: f32 = 0.0;
                    let mut gi_b: f32 = 0.0;
                    let mut ao_sum: f32 = 0.0;
                    for ny in y0..=y1 {
                        let row_off: usize = ny * gw;
                        let same_y: bool = ny == gy;
                        for nx in x0..=x1 {
                            let nb_i: usize = row_off + nx;
                            if raw_valid[nb_i] == 0 {
                                continue;
                            }
                            let ndot: f32 = c_nx.mul_add(
                                raw_nx[nb_i],
                                c_ny.mul_add(raw_ny[nb_i], c_nz * raw_nz[nb_i]),
                            );
                            if ndot < 0.75 {
                                continue;
                            }
                            let d_diff: f32 = (c_depth - raw_depth[nb_i]).abs();
                            if d_diff > depth_tol {
                                continue;
                            }
                            let spatial: f32 = if nx == gx && same_y {
                                1.8
                            } else if nx == gx || same_y {
                                1.0
                            } else {
                                0.6
                            };
                            let width_val: f32 = spatial * (1.0 - d_diff * inv_depth_tol);
                            w_sum += width_val;
                            s_sum = raw_shadow[nb_i].mul_add(width_val, s_sum);
                            rr_sum = raw_rr[nb_i].mul_add(width_val, rr_sum);
                            rg_sum = raw_rg[nb_i].mul_add(width_val, rg_sum);
                            rb_sum = raw_rb[nb_i].mul_add(width_val, rb_sum);
                            gi_r = raw_gr[nb_i].mul_add(width_val, gi_r);
                            gi_g = raw_gg[nb_i].mul_add(width_val, gi_g);
                            gi_b = raw_gb[nb_i].mul_add(width_val, gi_b);
                            ao_sum = raw_ao[nb_i].mul_add(width_val, ao_sum);
                        }
                    }
                    let (sh, rr, rg, rb, gr, gg, gb, ao): (f32, f32, f32, f32, f32, f32, f32, f32) =
                        if w_sum > 1e-4 {
                            let inv_w: f32 = 1.0 / w_sum;
                            (
                                s_sum * inv_w,
                                rr_sum * inv_w,
                                rg_sum * inv_w,
                                rb_sum * inv_w,
                                gi_r * inv_w,
                                gi_g * inv_w,
                                gi_b * inv_w,
                                ao_sum * inv_w,
                            )
                        } else {
                            (
                                raw_shadow[idx],
                                raw_rr[idx],
                                raw_rg[idx],
                                raw_rb[idx],
                                raw_gr[idx],
                                raw_gg[idx],
                                raw_gb[idx],
                                raw_ao[idx],
                            )
                        };
                    // SAFETY: `idx` belongs exclusively to disjoint row `gy` in `[gy0..gy1)`.
                    unsafe {
                        dst_ptrs.write_valid(
                            idx,
                            (sh, ao, c_depth),
                            (
                                Vec3::new(rr, rg, rb),
                                Vec3::new(gr, gg, gb),
                                Vec3::new(c_nx, c_ny, c_nz),
                            ),
                        );
                    }
                }
            }
        });
    }

    /// Evaluates a symmetric 5-tap SIMD Gaussian bloom kernel (`0.08, 0.22, 0.40, 0.22, 0.08`) on 16-byte-aligned `[f32; 4]` RGB0 taps.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Tap at offset `-2`.
    /// - `[f32; 4]` - Tap at offset `-1`.
    /// - `[f32; 4]` - Center tap `0`.
    /// - `[f32; 4]` - Tap at offset `+1`.
    /// - `[f32; 4]` - Tap at offset `+2`.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Filtered linear HDR bloom RGB0 vector.
    #[inline(always)]
    #[must_use]
    fn blur_bloom_tap5(
        c0: [f32; 4],
        c1: [f32; 4],
        c2: [f32; 4],
        c3: [f32; 4],
        c4: [f32; 4],
    ) -> [f32; 4] {
        #[cfg(target_arch = "aarch64")]
        {
            let mut out: [f32; 4] = [0.0; 4];
            // SAFETY: Stack `[f32; 4]` arrays are valid 16-byte values; NEON is mandatory on `aarch64`.
            unsafe {
                let s04: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vld1q_f32(c0.as_ptr()),
                    core::arch::aarch64::vld1q_f32(c4.as_ptr()),
                );
                let s13: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vld1q_f32(c1.as_ptr()),
                    core::arch::aarch64::vld1q_f32(c3.as_ptr()),
                );
                let v2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                    core::arch::aarch64::vld1q_f32(c2.as_ptr()),
                    core::arch::aarch64::vdupq_n_f32(0.40),
                );
                let acc: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vfmaq_f32(v2, s13, core::arch::aarch64::vdupq_n_f32(0.22)),
                    s04,
                    core::arch::aarch64::vdupq_n_f32(0.08),
                );
                core::arch::aarch64::vst1q_f32(out.as_mut_ptr(), acc);
            }
            out
        }
        #[cfg(target_arch = "x86_64")]
        {
            let mut out: [f32; 4] = [0.0; 4];
            // SAFETY: Stack `[f32; 4]` arrays are valid 16-byte values; SSE2 is mandatory on `x86_64`.
            unsafe {
                let s04: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_loadu_ps(c0.as_ptr()),
                    core::arch::x86_64::_mm_loadu_ps(c4.as_ptr()),
                );
                let s13: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_loadu_ps(c1.as_ptr()),
                    core::arch::x86_64::_mm_loadu_ps(c3.as_ptr()),
                );
                let v2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                    core::arch::x86_64::_mm_loadu_ps(c2.as_ptr()),
                    core::arch::x86_64::_mm_set1_ps(0.40),
                );
                let acc: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        v2,
                        core::arch::x86_64::_mm_mul_ps(s13, core::arch::x86_64::_mm_set1_ps(0.22)),
                    ),
                    core::arch::x86_64::_mm_mul_ps(s04, core::arch::x86_64::_mm_set1_ps(0.08)),
                );
                core::arch::x86_64::_mm_storeu_ps(out.as_mut_ptr(), acc);
            }
            out
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            let mut out: [f32; 4] = [0.0; 4];
            // SAFETY: Stack `[f32; 4]` arrays are valid 16-byte values; `simd128` is enabled on `wasm32`.
            unsafe {
                let s04: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::v128_load(c0.as_ptr().cast()),
                    core::arch::wasm32::v128_load(c4.as_ptr().cast()),
                );
                let s13: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::v128_load(c1.as_ptr().cast()),
                    core::arch::wasm32::v128_load(c3.as_ptr().cast()),
                );
                let v2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                    core::arch::wasm32::v128_load(c2.as_ptr().cast()),
                    core::arch::wasm32::f32x4_splat(0.40),
                );
                let acc: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        v2,
                        core::arch::wasm32::f32x4_mul(s13, core::arch::wasm32::f32x4_splat(0.22)),
                    ),
                    core::arch::wasm32::f32x4_mul(s04, core::arch::wasm32::f32x4_splat(0.08)),
                );
                core::arch::wasm32::v128_store(out.as_mut_ptr().cast(), acc);
            }
            out
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            [
                (c0[0] + c4[0]).mul_add(0.08, (c1[0] + c3[0]).mul_add(0.22, c2[0] * 0.40)),
                (c0[1] + c4[1]).mul_add(0.08, (c1[1] + c3[1]).mul_add(0.22, c2[1] * 0.40)),
                (c0[2] + c4[2]).mul_add(0.08, (c1[2] + c3[2]).mul_add(0.22, c2[2] * 0.40)),
                0.0,
            ]
        }
    }

    /// Runs the horizontal 5-tap Gaussian bloom blur plus wide anamorphic horizontal neon streak taps over a band of active rows.
    ///
    /// # Arguments
    ///
    /// - `usize` - Quarter-res bloom width `bw` (`>= 3`).
    /// - `&[[f32; 4]]` - Full source bloom buffer.
    /// - `usize` - Inclusive starting row `y_start`.
    /// - `&mut [[f32; 4]]` - Disjoint mutable output row band.
    fn blur_bloom_horiz_band(
        border_width: usize,
        src: &[[f32; 4]],
        y_start: usize,
        dst_band: &mut [[f32; 4]],
    ) {
        let band_rows: usize = dst_band.len() / border_width;
        let max_x: usize = border_width - 1;
        for local_y in 0..band_rows {
            let src_row_off: usize = (y_start + local_y) * border_width;
            let dst_row_off: usize = local_y * border_width;
            let src_row: &[[f32; 4]] = &src[src_row_off..(src_row_off + border_width)];
            let dst_row: &mut [[f32; 4]] = &mut dst_band[dst_row_off..(dst_row_off + border_width)];
            if border_width >= 17 {
                for pos_x in 0..8_usize {
                    let core: [f32; 4] = Self::blur_bloom_tap5(
                        src_row[pos_x.saturating_sub(2)],
                        src_row[pos_x.saturating_sub(1)],
                        src_row[pos_x],
                        src_row[(pos_x + 1).min(max_x)],
                        src_row[(pos_x + 2).min(max_x)],
                    );
                    let m4: [f32; 4] = src_row[pos_x.saturating_sub(4)];
                    let p4: [f32; 4] = src_row[(pos_x + 4).min(max_x)];
                    let m8: [f32; 4] = src_row[pos_x.saturating_sub(8)];
                    let p8: [f32; 4] = src_row[(pos_x + 8).min(max_x)];
                    dst_row[pos_x] = [
                        (m4[0] + p4[0]).mul_add(0.10, (m8[0] + p8[0]).mul_add(0.04, core[0])),
                        (m4[1] + p4[1]).mul_add(0.12, (m8[1] + p8[1]).mul_add(0.05, core[1])),
                        (m4[2] + p4[2]).mul_add(0.17, (m8[2] + p8[2]).mul_add(0.08, core[2])),
                        0.0,
                    ];
                }
                for pos_x in 8..(border_width - 8) {
                    let core: [f32; 4] = Self::blur_bloom_tap5(
                        src_row[pos_x - 2],
                        src_row[pos_x - 1],
                        src_row[pos_x],
                        src_row[pos_x + 1],
                        src_row[pos_x + 2],
                    );
                    let m4: [f32; 4] = src_row[pos_x - 4];
                    let p4: [f32; 4] = src_row[pos_x + 4];
                    let m8: [f32; 4] = src_row[pos_x - 8];
                    let p8: [f32; 4] = src_row[pos_x + 8];
                    dst_row[pos_x] = [
                        (m4[0] + p4[0]).mul_add(0.10, (m8[0] + p8[0]).mul_add(0.04, core[0])),
                        (m4[1] + p4[1]).mul_add(0.12, (m8[1] + p8[1]).mul_add(0.05, core[1])),
                        (m4[2] + p4[2]).mul_add(0.17, (m8[2] + p8[2]).mul_add(0.08, core[2])),
                        0.0,
                    ];
                }
                for pos_x in (border_width - 8)..border_width {
                    let core: [f32; 4] = Self::blur_bloom_tap5(
                        src_row[pos_x.saturating_sub(2)],
                        src_row[pos_x.saturating_sub(1)],
                        src_row[pos_x],
                        src_row[(pos_x + 1).min(max_x)],
                        src_row[(pos_x + 2).min(max_x)],
                    );
                    let m4: [f32; 4] = src_row[pos_x.saturating_sub(4)];
                    let p4: [f32; 4] = src_row[(pos_x + 4).min(max_x)];
                    let m8: [f32; 4] = src_row[pos_x.saturating_sub(8)];
                    let p8: [f32; 4] = src_row[(pos_x + 8).min(max_x)];
                    dst_row[pos_x] = [
                        (m4[0] + p4[0]).mul_add(0.10, (m8[0] + p8[0]).mul_add(0.04, core[0])),
                        (m4[1] + p4[1]).mul_add(0.12, (m8[1] + p8[1]).mul_add(0.05, core[1])),
                        (m4[2] + p4[2]).mul_add(0.17, (m8[2] + p8[2]).mul_add(0.08, core[2])),
                        0.0,
                    ];
                }
            } else {
                for pos_x in 0..border_width {
                    dst_row[pos_x] = Self::blur_bloom_tap5(
                        src_row[pos_x.saturating_sub(2)],
                        src_row[pos_x.saturating_sub(1)],
                        src_row[pos_x],
                        src_row[(pos_x + 1).min(max_x)],
                        src_row[(pos_x + 2).min(max_x)],
                    );
                }
            }
        }
    }

    /// Runs the vertical 5-tap bloom blur pass over a band of rows with row-hoisted slices.
    ///
    /// # Arguments
    ///
    /// - `usize` - Quarter-res bloom width `bw`.
    /// - `usize` - Quarter-res bloom height `bh`.
    /// - `&[[f32; 4]]` - Full horizontally blurred bloom buffer.
    /// - `usize` - Inclusive starting row `y_start`.
    /// - `&mut [[f32; 4]]` - Disjoint mutable output row band.
    fn blur_bloom_vert_band(
        border_width: usize,
        bh: usize,
        src: &[[f32; 4]],
        y_start: usize,
        dst_band: &mut [[f32; 4]],
    ) {
        let band_rows: usize = dst_band.len() / border_width;
        let max_y: usize = bh - 1;
        for local_y in 0..band_rows {
            let coord_y: usize = y_start + local_y;
            let o0: usize = coord_y.saturating_sub(2) * border_width;
            let o1: usize = coord_y.saturating_sub(1) * border_width;
            let o2: usize = coord_y * border_width;
            let o3: usize = (coord_y + 1).min(max_y) * border_width;
            let o4: usize = (coord_y + 2).min(max_y) * border_width;
            let r0: &[[f32; 4]] = &src[o0..(o0 + border_width)];
            let r1: &[[f32; 4]] = &src[o1..(o1 + border_width)];
            let r2: &[[f32; 4]] = &src[o2..(o2 + border_width)];
            let r3: &[[f32; 4]] = &src[o3..(o3 + border_width)];
            let r4: &[[f32; 4]] = &src[o4..(o4 + border_width)];
            let dst_off: usize = local_y * border_width;
            let dst_row: &mut [[f32; 4]] = &mut dst_band[dst_off..(dst_off + border_width)];
            for pos_x in 0..border_width {
                dst_row[pos_x] =
                    Self::blur_bloom_tap5(r0[pos_x], r1[pos_x], r2[pos_x], r3[pos_x], r4[pos_x]);
            }
        }
    }

    /// Tests whether row `by` is marked active in the 576-bit `bloom_row_bits` mask (or falls past 576 rows).
    ///
    /// # Arguments
    ///
    /// - `&[u64; 9]` - Snapshot of non-zero bloom row bitmask.
    /// - `usize` - Quarter-res bloom row index `by`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when row `by` may contain non-zero HDR bloom radiance.
    #[inline(always)]
    #[must_use]
    fn bloom_row_is_active(bits: &[u64; 9], by: usize) -> bool {
        let word: usize = by >> 6;
        if word >= bits.len() {
            return true;
        }
        (bits[word] & (1_u64 << (by & 63))) != 0
    }

    /// Runs a sparse-row SIMD 5-tap separable Gaussian bloom blur fused with `bloom_tile_active` generation, skipping empty rows completely.
    ///
    /// # Arguments
    ///
    /// - `usize` - Quarter-res bloom width.
    /// - `usize` - Quarter-res bloom height.
    /// - `&mut [[f32; 4]]` - Input bloom buffer (receives final blurred output).
    /// - `&mut [[f32; 4]]` - Intermediate horizontal scratch buffer.
    /// - `&mut [u8]` - Output tile-activity mask (`len >= bw * bh`).
    /// - `&[u64; 9]` - Active input row bitmask populated during Barrier 2.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one bloom tile requires compositing in Barrier 3.
    #[must_use]
    fn blur_bloom_and_mask(
        border_width: usize,
        bh: usize,
        buf_a: &mut [[f32; 4]],
        buf_b: &mut [[f32; 4]],
        tile_active: &mut [u8],
        row_bits: &[u64; 9],
    ) -> bool {
        let min_len: usize = border_width * bh;
        if border_width < 3
            || bh < 3
            || buf_a.len() < min_len
            || buf_b.len() < min_len
            || tile_active.len() < min_len
        {
            return false;
        }
        if min_len >= 96_000 && bh >= 64 {
            let grain: usize = (bh / 16).clamp(8, 24);
            let src_a: &[[f32; 4]] = &buf_a[..min_len];
            let dst_b_base: usize = buf_b.as_mut_ptr() as usize;
            parallel_for_ranges(bh, grain, |y0: usize, y1: usize| {
                // SAFETY: `parallel_for_ranges` partitions `0..bh` into disjoint row bands within `buf_b[..min_len]`.
                let out_band: &mut [[f32; 4]] = unsafe {
                    from_raw_parts_mut(
                        (dst_b_base as *mut [f32; 4]).add(y0 * border_width),
                        (y1 - y0) * border_width,
                    )
                };
                Self::blur_bloom_horiz_band(border_width, src_a, y0, out_band);
            });
            let src_b: &[[f32; 4]] = &buf_b[..min_len];
            let dst_a_base: usize = buf_a.as_mut_ptr() as usize;
            parallel_for_ranges(bh, grain, |y0: usize, y1: usize| {
                // SAFETY: `parallel_for_ranges` partitions `0..bh` into disjoint row bands within `buf_a[..min_len]`.
                let out_band: &mut [[f32; 4]] = unsafe {
                    from_raw_parts_mut(
                        (dst_a_base as *mut [f32; 4]).add(y0 * border_width),
                        (y1 - y0) * border_width,
                    )
                };
                Self::blur_bloom_vert_band(border_width, bh, src_b, y0, out_band);
            });
            return Self::build_bloom_tile_mask(border_width, bh, &buf_a[..min_len], tile_active);
        }
        let max_y: usize = bh - 1;
        let max_x: usize = border_width - 1;
        for coord_y in 0..bh {
            let r_off: usize = coord_y * border_width;
            if Self::bloom_row_is_active(row_bits, coord_y) {
                Self::blur_bloom_horiz_band(
                    border_width,
                    &buf_a[..min_len],
                    coord_y,
                    &mut buf_b[r_off..(r_off + border_width)],
                );
            } else {
                let near_active: bool =
                    Self::bloom_row_is_active(row_bits, coord_y.saturating_sub(2))
                        || Self::bloom_row_is_active(row_bits, coord_y.saturating_sub(1))
                        || Self::bloom_row_is_active(row_bits, (coord_y + 1).min(max_y))
                        || Self::bloom_row_is_active(row_bits, (coord_y + 2).min(max_y));
                if near_active {
                    buf_b[r_off..(r_off + border_width)].fill([0.0; 4]);
                }
            }
        }
        let mut any_active: bool = false;
        let mut row_cell_hot: [u8; 1024] = [0; 1024];
        let mut prev_cell_hot: [u8; 1024] = [0; 1024];
        let use_fused_mask: bool = border_width <= 1024;
        for sample_y in 0..bh {
            let y_m2: usize = sample_y.saturating_sub(2);
            let y_m1: usize = sample_y.saturating_sub(1);
            let y_p1: usize = (sample_y + 1).min(max_y);
            let y_p2: usize = (sample_y + 2).min(max_y);
            let vert_active: bool = Self::bloom_row_is_active(row_bits, y_m2)
                || Self::bloom_row_is_active(row_bits, y_m1)
                || Self::bloom_row_is_active(row_bits, sample_y)
                || Self::bloom_row_is_active(row_bits, y_p1)
                || Self::bloom_row_is_active(row_bits, y_p2);
            let dst_off: usize = sample_y * border_width;
            if !vert_active {
                let adj_active: bool = sample_y > 0
                    && (Self::bloom_row_is_active(row_bits, sample_y.saturating_sub(3))
                        || Self::bloom_row_is_active(row_bits, y_m2)
                        || Self::bloom_row_is_active(row_bits, y_m1));
                if adj_active || !use_fused_mask {
                    buf_a[dst_off..(dst_off + border_width)].fill([0.0; 4]);
                }
                if use_fused_mask {
                    row_cell_hot[..border_width].fill(0);
                }
            } else {
                let r0: &[[f32; 4]] =
                    &buf_b[(y_m2 * border_width)..(y_m2 * border_width + border_width)];
                let r1: &[[f32; 4]] =
                    &buf_b[(y_m1 * border_width)..(y_m1 * border_width + border_width)];
                let r2: &[[f32; 4]] =
                    &buf_b[(sample_y * border_width)..(sample_y * border_width + border_width)];
                let r3: &[[f32; 4]] =
                    &buf_b[(y_p1 * border_width)..(y_p1 * border_width + border_width)];
                let r4: &[[f32; 4]] =
                    &buf_b[(y_p2 * border_width)..(y_p2 * border_width + border_width)];
                let dst_row: &mut [[f32; 4]] = &mut buf_a[dst_off..(dst_off + border_width)];
                for pos_x in 0..border_width {
                    let item_val: [f32; 4] = Self::blur_bloom_tap5(
                        r0[pos_x], r1[pos_x], r2[pos_x], r3[pos_x], r4[pos_x],
                    );
                    dst_row[pos_x] = item_val;
                    if use_fused_mask {
                        let hot: bool = item_val[0].max(item_val[1]).max(item_val[2]) >= 0.015;
                        row_cell_hot[pos_x] = u8::from(hot);
                    }
                }
            }
            if use_fused_mask && sample_y > 0 {
                let prev_off: usize = (sample_y - 1) * border_width;
                let mask_row: &mut [u8] = &mut tile_active[prev_off..(prev_off + border_width)];
                for bx in 0..border_width {
                    let bx1: usize = (bx + 1).min(max_x);
                    let active: u8 = prev_cell_hot[bx]
                        | prev_cell_hot[bx1]
                        | row_cell_hot[bx]
                        | row_cell_hot[bx1];
                    mask_row[bx] = active;
                    if active != 0 {
                        any_active = true;
                    }
                }
            }
            if use_fused_mask {
                prev_cell_hot[..border_width].copy_from_slice(&row_cell_hot[..border_width]);
            }
        }
        if use_fused_mask {
            let last_off: usize = max_y * border_width;
            let mask_row: &mut [u8] = &mut tile_active[last_off..(last_off + border_width)];
            for bx in 0..border_width {
                let bx1: usize = (bx + 1).min(max_x);
                let active: u8 = prev_cell_hot[bx] | prev_cell_hot[bx1];
                mask_row[bx] = active;
                if active != 0 {
                    any_active = true;
                }
            }
            any_active
        } else {
            Self::build_bloom_tile_mask(border_width, bh, &buf_a[..min_len], tile_active)
        }
    }

    /// Computes 4-lane reciprocal square root `1 / sqrt(max(v, 1e-12))` via SSE2/scalar Newton-Raphson refinement.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Four non-negative squared lengths.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - 23-bit accurate reciprocal square roots.
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg(not(target_arch = "x86_64"))]
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    #[inline(always)]
    #[must_use]
    fn rsqrt_4x(item_val: [f32; 4]) -> [f32; 4] {
        [
            1.0 / item_val[0].max(1e-12).sqrt(),
            1.0 / item_val[1].max(1e-12).sqrt(),
            1.0 / item_val[2].max(1e-12).sqrt(),
            1.0 / item_val[3].max(1e-12).sqrt(),
        ]
    }

    /// Computes 4-lane reciprocal `1.0 / max(v, 1e-6)` using NEON/SSE2/WASM SIMD128 vector division.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Four denominator values.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Four reciprocals.
    #[inline(always)]
    #[must_use]
    fn recip_4x(item_val: [f32; 4]) -> [f32; 4] {
        #[cfg(target_arch = "aarch64")]
        {
            let mut out: [f32; 4] = [0.0; 4];
            // SAFETY: Stack `[f32; 4]` arrays are valid 16-byte values; NEON is mandatory on `aarch64`.
            unsafe {
                let pos_x: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vld1q_f32(item_val.as_ptr()),
                    core::arch::aarch64::vdupq_n_f32(1e-6),
                );
                let inv: core::arch::aarch64::float32x4_t = Self::neon_rcp_4x(pos_x);
                core::arch::aarch64::vst1q_f32(out.as_mut_ptr(), inv);
            }
            out
        }
        #[cfg(target_arch = "x86_64")]
        {
            let mut out: [f32; 4] = [0.0; 4];
            // SAFETY: Stack `[f32; 4]` arrays are valid 16-byte values; SSE2 is mandatory on `x86_64`.
            unsafe {
                let coord_x: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                    core::arch::x86_64::_mm_loadu_ps(item_val.as_ptr()),
                    core::arch::x86_64::_mm_set1_ps(1e-6),
                );
                let inv: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_div_ps(core::arch::x86_64::_mm_set1_ps(1.0), coord_x);
                core::arch::x86_64::_mm_storeu_ps(out.as_mut_ptr(), inv);
            }
            out
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            let mut out: [f32; 4] = [0.0; 4];
            // SAFETY: Stack `[f32; 4]` arrays are valid 16-byte values; `simd128` is enabled on `wasm32`.
            unsafe {
                let sample_x: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                    core::arch::wasm32::v128_load(item_val.as_ptr().cast()),
                    core::arch::wasm32::f32x4_splat(1e-6),
                );
                let inv: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_div(core::arch::wasm32::f32x4_splat(1.0), sample_x);
                core::arch::wasm32::v128_store(out.as_mut_ptr().cast(), inv);
            }
            out
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            [
                1.0 / item_val[0].max(1e-6),
                1.0 / item_val[1].max(1e-6),
                1.0 / item_val[2].max(1e-6),
                1.0 / item_val[3].max(1e-6),
            ]
        }
    }

    /// Computes horizontal sum across all 4 SSE2 `f32` lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128` - Four-lane vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Sum of all four lanes.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub(crate) unsafe fn sse_hsum_4x(item_val: core::arch::x86_64::__m128) -> f32 {
        // SAFETY: Caller guarantees `x86_64` SSE2 execution context.
        unsafe {
            let hi: core::arch::x86_64::__m128 =
                core::arch::x86_64::_mm_movehl_ps(item_val, item_val);
            let s1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(item_val, hi);
            let s2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ss(
                s1,
                core::arch::x86_64::_mm_shuffle_ps::<0x55>(s1, s1),
            );
            core::arch::x86_64::_mm_cvtss_f32(s2)
        }
    }

    /// Computes horizontal minimum across all 4 SSE2 `f32` lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128` - Four-lane vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Minimum lane value.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub(crate) unsafe fn sse_hmin_4x(item_val: core::arch::x86_64::__m128) -> f32 {
        // SAFETY: Caller guarantees `x86_64` SSE2 execution context.
        unsafe {
            let hi: core::arch::x86_64::__m128 =
                core::arch::x86_64::_mm_movehl_ps(item_val, item_val);
            let m1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(item_val, hi);
            let m2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ss(
                m1,
                core::arch::x86_64::_mm_shuffle_ps::<0x55>(m1, m1),
            );
            core::arch::x86_64::_mm_cvtss_f32(m2)
        }
    }

    /// Computes horizontal maximum across all 4 SSE2 `f32` lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128` - Four-lane vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum lane value.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    pub(crate) unsafe fn sse_hmax_4x(item_val: core::arch::x86_64::__m128) -> f32 {
        // SAFETY: Caller guarantees `x86_64` SSE2 execution context.
        unsafe {
            let hi: core::arch::x86_64::__m128 =
                core::arch::x86_64::_mm_movehl_ps(item_val, item_val);
            let m1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(item_val, hi);
            let m2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ss(
                m1,
                core::arch::x86_64::_mm_shuffle_ps::<0x55>(m1, m1),
            );
            core::arch::x86_64::_mm_cvtss_f32(m2)
        }
    }

    /// Evaluates clamped cubic Hermite smoothstep `t*t*(3 - 2*t)` across 4 SSE2 lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128` - Unclamped parameter vector.
    ///
    /// # Returns
    ///
    /// - `core::arch::x86_64::__m128` - Smoothstepped `[0, 1]` vector.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    unsafe fn sse_smoothstep_4x(
        blend_factor: core::arch::x86_64::__m128,
    ) -> core::arch::x86_64::__m128 {
        // SAFETY: Caller guarantees `x86_64` SSE2 execution context.
        unsafe {
            let tc: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                core::arch::x86_64::_mm_max_ps(blend_factor, core::arch::x86_64::_mm_setzero_ps()),
                core::arch::x86_64::_mm_set1_ps(1.0),
            );
            core::arch::x86_64::_mm_mul_ps(
                core::arch::x86_64::_mm_mul_ps(tc, tc),
                core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_set1_ps(3.0),
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(2.0), tc),
                ),
            )
        }
    }

    /// Evaluates linear interpolation `a + (b - a) * t` across 4 SSE2 lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128` - Start vector `a`.
    /// - `core::arch::x86_64::__m128` - End vector `b`.
    /// - `core::arch::x86_64::__m128` - Blend factor `t`.
    ///
    /// # Returns
    ///
    /// - `core::arch::x86_64::__m128` - Interpolated vector.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    unsafe fn sse_lerp_4x(
        alpha_val: core::arch::x86_64::__m128,
        blue_val: core::arch::x86_64::__m128,
        blend_factor: core::arch::x86_64::__m128,
    ) -> core::arch::x86_64::__m128 {
        // SAFETY: Caller guarantees `x86_64` SSE2 execution context.
        unsafe {
            core::arch::x86_64::_mm_add_ps(
                alpha_val,
                core::arch::x86_64::_mm_mul_ps(
                    core::arch::x86_64::_mm_sub_ps(blue_val, alpha_val),
                    blend_factor,
                ),
            )
        }
    }

    /// Selects lanes from `a` where `mask` is all-ones and from `b` otherwise using SSE2 bit ops.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128` - Comparison bitmask.
    /// - `core::arch::x86_64::__m128` - True-branch vector.
    /// - `core::arch::x86_64::__m128` - False-branch vector.
    ///
    /// # Returns
    ///
    /// - `core::arch::x86_64::__m128` - Selected vector.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    unsafe fn sse_select_4x(
        mask: core::arch::x86_64::__m128,
        alpha_val: core::arch::x86_64::__m128,
        blue_val: core::arch::x86_64::__m128,
    ) -> core::arch::x86_64::__m128 {
        // SAFETY: Caller guarantees `x86_64` SSE2 execution context.
        unsafe {
            core::arch::x86_64::_mm_or_ps(
                core::arch::x86_64::_mm_and_ps(mask, alpha_val),
                core::arch::x86_64::_mm_andnot_ps(mask, blue_val),
            )
        }
    }

    /// Computes 4-lane floor for finite world coordinates (`|x| < 2^23`) using SSE2 integer truncation.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128` - Four-lane finite float vector.
    ///
    /// # Returns
    ///
    /// - `core::arch::x86_64::__m128` - Floored float vector.
    #[cfg(target_arch = "x86_64")]
    #[inline(always)]
    unsafe fn sse_floor_4x(pos_x: core::arch::x86_64::__m128) -> core::arch::x86_64::__m128 {
        // SAFETY: Caller guarantees `x86_64` SSE2 execution context and finite inputs.
        unsafe {
            let blend_factor: core::arch::x86_64::__m128 =
                core::arch::x86_64::_mm_cvtepi32_ps(core::arch::x86_64::_mm_cvttps_epi32(pos_x));
            let dec: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                core::arch::x86_64::_mm_cmplt_ps(pos_x, blend_factor),
                core::arch::x86_64::_mm_set1_ps(1.0),
            );
            core::arch::x86_64::_mm_sub_ps(blend_factor, dec)
        }
    }

    /// Computes horizontal sum across all 4 WebAssembly SIMD128 `f32` lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::wasm32::v128` - Four-lane `f32x4` vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Sum of all four lanes.
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    #[inline(always)]
    pub(crate) fn wasm_hsum_4x(item_val: core::arch::wasm32::v128) -> f32 {
        (core::arch::wasm32::f32x4_extract_lane::<0>(item_val)
            + core::arch::wasm32::f32x4_extract_lane::<1>(item_val))
            + (core::arch::wasm32::f32x4_extract_lane::<2>(item_val)
                + core::arch::wasm32::f32x4_extract_lane::<3>(item_val))
    }

    /// Computes horizontal minimum across all 4 WebAssembly SIMD128 `f32` lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::wasm32::v128` - Four-lane `f32x4` vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Minimum lane value.
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    #[inline(always)]
    pub(crate) fn wasm_hmin_4x(item_val: core::arch::wasm32::v128) -> f32 {
        core::arch::wasm32::f32x4_extract_lane::<0>(item_val)
            .min(core::arch::wasm32::f32x4_extract_lane::<1>(item_val))
            .min(
                core::arch::wasm32::f32x4_extract_lane::<2>(item_val)
                    .min(core::arch::wasm32::f32x4_extract_lane::<3>(item_val)),
            )
    }

    /// Computes horizontal maximum across all 4 WebAssembly SIMD128 `f32` lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::wasm32::v128` - Four-lane `f32x4` vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum lane value.
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    #[inline(always)]
    pub(crate) fn wasm_hmax_4x(item_val: core::arch::wasm32::v128) -> f32 {
        core::arch::wasm32::f32x4_extract_lane::<0>(item_val)
            .max(core::arch::wasm32::f32x4_extract_lane::<1>(item_val))
            .max(
                core::arch::wasm32::f32x4_extract_lane::<2>(item_val)
                    .max(core::arch::wasm32::f32x4_extract_lane::<3>(item_val)),
            )
    }

    /// Evaluates clamped cubic Hermite smoothstep `t*t*(3 - 2*t)` across 4 WebAssembly SIMD128 lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::wasm32::v128` - Unclamped parameter vector.
    ///
    /// # Returns
    ///
    /// - `core::arch::wasm32::v128` - Smoothstepped `[0, 1]` vector.
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    #[inline(always)]
    fn wasm_smoothstep_4x(blend_factor: core::arch::wasm32::v128) -> core::arch::wasm32::v128 {
        let tc: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
            core::arch::wasm32::f32x4_pmax(blend_factor, core::arch::wasm32::f32x4_splat(0.0)),
            core::arch::wasm32::f32x4_splat(1.0),
        );
        core::arch::wasm32::f32x4_mul(
            core::arch::wasm32::f32x4_mul(tc, tc),
            core::arch::wasm32::f32x4_sub(
                core::arch::wasm32::f32x4_splat(3.0),
                core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(2.0), tc),
            ),
        )
    }

    /// Evaluates linear interpolation `a + (b - a) * t` across 4 WebAssembly SIMD128 lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::wasm32::v128` - Start vector `a`.
    /// - `core::arch::wasm32::v128` - End vector `b`.
    /// - `core::arch::wasm32::v128` - Blend factor `t`.
    ///
    /// # Returns
    ///
    /// - `core::arch::wasm32::v128` - Interpolated vector.
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    #[inline(always)]
    fn wasm_lerp_4x(
        alpha_val: core::arch::wasm32::v128,
        blue_val: core::arch::wasm32::v128,
        blend_factor: core::arch::wasm32::v128,
    ) -> core::arch::wasm32::v128 {
        core::arch::wasm32::f32x4_add(
            alpha_val,
            core::arch::wasm32::f32x4_mul(
                core::arch::wasm32::f32x4_sub(blue_val, alpha_val),
                blend_factor,
            ),
        )
    }

    /// Evaluates clamped cubic Hermite smoothstep `t*t*(3 - 2*t)` across 4 NEON lanes without closures.
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::float32x4_t` - Input unclamped parameter vector.
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::float32x4_t` - Smoothstepped `[0, 1]` vector.
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    unsafe fn neon_smoothstep_4x(
        blend_factor: core::arch::aarch64::float32x4_t,
    ) -> core::arch::aarch64::float32x4_t {
        // SAFETY: Caller guarantees ARM64 NEON execution context.
        unsafe {
            let tc: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(blend_factor, core::arch::aarch64::vdupq_n_f32(0.0)),
                core::arch::aarch64::vdupq_n_f32(1.0),
            );
            core::arch::aarch64::vmulq_f32(
                core::arch::aarch64::vmulq_f32(tc, tc),
                core::arch::aarch64::vfmsq_f32(
                    core::arch::aarch64::vdupq_n_f32(3.0),
                    core::arch::aarch64::vdupq_n_f32(2.0),
                    tc,
                ),
            )
        }
    }

    /// Evaluates linear interpolation `a + (b - a) * t` across 4 NEON lanes.
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::float32x4_t` - Start vector `a`.
    /// - `core::arch::aarch64::float32x4_t` - End vector `b`.
    /// - `core::arch::aarch64::float32x4_t` - Blend factor `t`.
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::float32x4_t` - Interpolated vector.
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    unsafe fn neon_lerp_4x(
        alpha_val: core::arch::aarch64::float32x4_t,
        blue_val: core::arch::aarch64::float32x4_t,
        blend_factor: core::arch::aarch64::float32x4_t,
    ) -> core::arch::aarch64::float32x4_t {
        // SAFETY: Caller guarantees ARM64 NEON execution context.
        unsafe {
            core::arch::aarch64::vfmaq_f32(
                alpha_val,
                core::arch::aarch64::vsubq_f32(blue_val, alpha_val),
                blend_factor,
            )
        }
    }

    /// Evaluates a pipelined 4-wide reciprocal `1.0 / x` via NEON estimate plus one Newton-Raphson refinement (~22-bit precision, eliminating divider stalls).
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::float32x4_t` - Strictly positive denominator vector `x`.
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::float32x4_t` - Refined 4-wide reciprocal `1.0 / x`.
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    pub(crate) unsafe fn neon_rcp_4x(
        pos_x: core::arch::aarch64::float32x4_t,
    ) -> core::arch::aarch64::float32x4_t {
        // SAFETY: Caller guarantees ARM64 NEON execution context and positive `x`.
        unsafe {
            let est: core::arch::aarch64::float32x4_t = core::arch::aarch64::vrecpeq_f32(pos_x);
            core::arch::aarch64::vmulq_f32(est, core::arch::aarch64::vrecpsq_f32(pos_x, est))
        }
    }

    /// Const-specialized vectorized 4-pixel Cook-Torrance GGX PBR, procedural surface detail (`0=Plain`, `1=Road`, `2=Facade`), reflection, volumetric fog, and ACES tonemap kernel reading from L1 `RunScratch32` at `off`.
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Shared per-frame camera, sun, and fog configuration.
    /// - `&GShadeTri` - Precomputed triangle PBR record shared by the run.
    /// - `(Vec3, Vec3)` - Starting unnormalized primary ray and horizontal ray step `(raw_ray, ray_dx)`.
    /// - `(&RunScratch32, usize)` - L1-hot run scratch and 4-pixel-aligned lane offset `off <= 28`.
    /// - `SpanShadeOut<'_>` - Writable 16-byte RGBA, 4-byte luma, and optional HDR bloom slot.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the optional bloom slot received non-zero HDR excess radiance.
    #[inline(always)]
    fn shade_span_4x_specialized<const DETAIL: u8>(
        frame_context: &DeferredFrameContext,
        tri: &GShadeTri,
        rays: (Vec3, Vec3),
        src_run: (&RunScratch32, usize),
        dst: SpanShadeOut<'_>,
    ) -> bool {
        let (raw_ray, ray_dx): (Vec3, Vec3) = rays;
        let (run, off): (&RunScratch32, usize) = src_run;
        let SpanShadeOut {
            rgba: c_dst,
            luma: l_dst,
            bloom: bloom_slot,
        } = dst;
        let sun_dir: Vec3 = frame_context.sun.get_direction();
        let sun_col: Vec3 = frame_context.sun.get_color();
        let sky_horizon: Vec3 = frame_context.sun.get_sky_horizon();
        let sn: Vec3 = tri.shade_n;
        let mut exp_r_arr: [f32; 4] = [0.0; 4];
        let mut exp_g_arr: [f32; 4] = [0.0; 4];
        let mut exp_b_arr: [f32; 4] = [0.0; 4];
        #[cfg(target_arch = "aarch64")]
        {
            // SAFETY: Stack `[f32; 4]` and 16-byte-aligned `RunScratch32` (`off <= 28`) are valid; NEON is mandatory on `aarch64`.
            unsafe {
                let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
                let one: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
                let two: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(2.0);
                let lane_idx_arr: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
                let lane_idx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(lane_idx_arr.as_ptr());
                let rx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(raw_ray.get_x()),
                    core::arch::aarch64::vdupq_n_f32(ray_dx.get_x()),
                    lane_idx,
                );
                let ry: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(raw_ray.get_y()),
                    core::arch::aarch64::vdupq_n_f32(ray_dx.get_y()),
                    lane_idx,
                );
                let rz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(raw_ray.get_z()),
                    core::arch::aarch64::vdupq_n_f32(ray_dx.get_z()),
                    lane_idx,
                );
                let len_sq: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vmulq_f32(rz, rz),
                            ry,
                            ry,
                        ),
                        rx,
                        rx,
                    ),
                    core::arch::aarch64::vdupq_n_f32(1e-12),
                );
                let mut inv_l: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vrsqrteq_f32(len_sq);
                inv_l = core::arch::aarch64::vmulq_f32(
                    inv_l,
                    core::arch::aarch64::vrsqrtsq_f32(
                        core::arch::aarch64::vmulq_f32(len_sq, inv_l),
                        inv_l,
                    ),
                );
                let ndv_num: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(-sn.dot(raw_ray)),
                    core::arch::aarch64::vdupq_n_f32(-sn.dot(ray_dx)),
                    lane_idx,
                );
                let ndv_raw: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(ndv_num, inv_l);
                let ndv: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                    core::arch::aarch64::vmaxq_f32(ndv_raw, core::arch::aarch64::vdupq_n_f32(0.02)),
                    one,
                );
                let f_om: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vsubq_f32(one, ndv);
                let f_om2: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(f_om, f_om);
                let fresnel_t: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                    core::arch::aarch64::vmulq_f32(f_om2, f_om2),
                    f_om,
                );
                let vdl_num: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(-sun_dir.dot(raw_ray)),
                    core::arch::aarch64::vdupq_n_f32(-sun_dir.dot(ray_dx)),
                    lane_idx,
                );
                let vdl: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(vdl_num, inv_l);
                let sh_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(run.shadow.as_ptr().add(off));
                let (spec_r, spec_g, spec_b): (
                    core::arch::aarch64::float32x4_t,
                    core::arch::aarch64::float32x4_t,
                    core::arch::aarch64::float32x4_t,
                ) = if tri.n_dot_l > 0.0 {
                    let ndl_v: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vdupq_n_f32(tri.n_dot_l);
                    let ndh_u: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                        core::arch::aarch64::vaddq_f32(ndl_v, ndv_raw),
                        zero,
                    );
                    let h_lsq: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                        core::arch::aarch64::vfmaq_f32(two, two, vdl),
                        core::arch::aarch64::vdupq_n_f32(1e-6),
                    );
                    let ndh_sq: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vmulq_f32(ndh_u, ndh_u),
                        Self::neon_rcp_4x(h_lsq),
                    );
                    let ggx_den: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        one,
                        ndh_sq,
                        core::arch::aarch64::vdupq_n_f32(tri.alpha2 - 1.0),
                    );
                    let ggx_term: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vdupq_n_f32(1e-4),
                        core::arch::aarch64::vmulq_f32(ggx_den, ggx_den),
                        core::arch::aarch64::vdupq_n_f32(PI),
                    );
                    let vis_den: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vdupq_n_f32(0.08),
                        ndv,
                        core::arch::aarch64::vdupq_n_f32(tri.n_dot_l.max(0.06)),
                    );
                    let spec_num: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vdupq_n_f32(0.25 * tri.alpha2 * tri.n_dot_l),
                        sh_v,
                    );
                    let spec_s: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                        core::arch::aarch64::vmulq_f32(
                            spec_num,
                            Self::neon_rcp_4x(core::arch::aarch64::vmulq_f32(ggx_term, vis_den)),
                        ),
                        core::arch::aarch64::vdupq_n_f32(4.5),
                    );
                    let fr_r: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vdupq_n_f32(tri.f0.get_x()),
                        core::arch::aarch64::vdupq_n_f32(1.0 - tri.f0.get_x()),
                        fresnel_t,
                    );
                    let fr_g: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vdupq_n_f32(tri.f0.get_y()),
                        core::arch::aarch64::vdupq_n_f32(1.0 - tri.f0.get_y()),
                        fresnel_t,
                    );
                    let fr_b: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vdupq_n_f32(tri.f0.get_z()),
                        core::arch::aarch64::vdupq_n_f32(1.0 - tri.f0.get_z()),
                        fresnel_t,
                    );
                    (
                        core::arch::aarch64::vmulq_f32(
                            fr_r,
                            core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vdupq_n_f32(sun_col.get_x()),
                                spec_s,
                            ),
                        ),
                        core::arch::aarch64::vmulq_f32(
                            fr_g,
                            core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vdupq_n_f32(sun_col.get_y()),
                                spec_s,
                            ),
                        ),
                        core::arch::aarch64::vmulq_f32(
                            fr_b,
                            core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vdupq_n_f32(sun_col.get_z()),
                                spec_s,
                            ),
                        ),
                    )
                } else {
                    (zero, zero, zero)
                };
                let d_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(run.depths.as_ptr().add(off));
                let wpy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(frame_context.camera_position.get_y()),
                    ry,
                    d_v,
                );
                let mut sb_r: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(tri.mat_base.get_x());
                let mut sb_g: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(tri.mat_base.get_y());
                let mut sb_b: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(tri.mat_base.get_z());
                let mut em_r: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(tri.mat_emissive.get_x());
                let mut em_g: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(tri.mat_emissive.get_y());
                let mut em_b: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(tri.mat_emissive.get_z());
                let mut s_refl: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(tri.mat_refl);
                if DETAIL == 2 {
                    let m_y: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcgtq_f32(wpy, core::arch::aarch64::vdupq_n_f32(2.4));
                    if core::arch::aarch64::vmaxvq_u32(m_y) != 0 {
                        let wpx_sz: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_f32(
                                d_v,
                                core::arch::aarch64::vdupq_n_f32(frame_context.inv_height * 1.85),
                            );
                        let sy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                            wpy,
                            core::arch::aarch64::vdupq_n_f32(0.32),
                        );
                        let sy_fl: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vrndmq_f32(sy);
                        let fy_win: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vsubq_f32(sy, sy_fl);
                        let aa_lo: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vdupq_n_f32(0.02);
                        let aa_hi: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vdupq_n_f32(0.34);
                        let aa_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                            core::arch::aarch64::vmaxq_f32(
                                core::arch::aarch64::vmulq_f32(
                                    wpx_sz,
                                    core::arch::aarch64::vdupq_n_f32(0.32),
                                ),
                                aa_lo,
                            ),
                            aa_hi,
                        );
                        let half: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vdupq_n_f32(0.5);
                        let inv_2aa_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_f32(half, Self::neon_rcp_4x(aa_v));
                        let s_tv0: core::arch::aarch64::float32x4_t =
                            Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vsubq_f32(
                                    fy_win,
                                    core::arch::aarch64::vsubq_f32(
                                        core::arch::aarch64::vdupq_n_f32(0.20),
                                        aa_v,
                                    ),
                                ),
                                inv_2aa_v,
                            ));
                        let s_tv1: core::arch::aarch64::float32x4_t =
                            Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vsubq_f32(
                                    fy_win,
                                    core::arch::aarch64::vsubq_f32(
                                        core::arch::aarch64::vdupq_n_f32(0.82),
                                        aa_v,
                                    ),
                                ),
                                inv_2aa_v,
                            ));
                        let pane_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_f32(
                                s_tv0,
                                core::arch::aarch64::vsubq_f32(one, s_tv1),
                            );
                        if core::arch::aarch64::vmaxvq_f32(core::arch::aarch64::vbslq_f32(
                            m_y, pane_v, zero,
                        )) <= 0.01
                        {
                            let scale_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vbslq_f32(
                                    m_y,
                                    core::arch::aarch64::vdupq_n_f32(0.84),
                                    one,
                                );
                            sb_r = core::arch::aarch64::vmulq_f32(sb_r, scale_v);
                            sb_g = core::arch::aarch64::vmulq_f32(sb_g, scale_v);
                            sb_b = core::arch::aarch64::vmulq_f32(sb_b, scale_v);
                        } else {
                            let u_coord: core::arch::aarch64::float32x4_t =
                                if sn.get_x().abs() > 0.5 {
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(
                                            frame_context.camera_position.get_z(),
                                        ),
                                        rz,
                                        d_v,
                                    )
                                } else {
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(
                                            frame_context.camera_position.get_x(),
                                        ),
                                        rx,
                                        d_v,
                                    )
                                };
                            let su: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmulq_f32(
                                    u_coord,
                                    core::arch::aarch64::vdupq_n_f32(0.45),
                                );
                            let su_fl: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vrndmq_f32(su);
                            let fx_win: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vsubq_f32(su, su_fl);
                            let aa_u: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vminq_f32(
                                    core::arch::aarch64::vmaxq_f32(
                                        core::arch::aarch64::vmulq_f32(
                                            wpx_sz,
                                            core::arch::aarch64::vdupq_n_f32(0.45),
                                        ),
                                        aa_lo,
                                    ),
                                    aa_hi,
                                );
                            let inv_2aa_u: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmulq_f32(half, Self::neon_rcp_4x(aa_u));
                            let s_tu0: core::arch::aarch64::float32x4_t =
                                Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                    core::arch::aarch64::vsubq_f32(
                                        fx_win,
                                        core::arch::aarch64::vsubq_f32(
                                            core::arch::aarch64::vdupq_n_f32(0.16),
                                            aa_u,
                                        ),
                                    ),
                                    inv_2aa_u,
                                ));
                            let s_tu1: core::arch::aarch64::float32x4_t =
                                Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                    core::arch::aarch64::vsubq_f32(
                                        fx_win,
                                        core::arch::aarch64::vsubq_f32(
                                            core::arch::aarch64::vdupq_n_f32(0.84),
                                            aa_u,
                                        ),
                                    ),
                                    inv_2aa_u,
                                ));
                            let pane_u: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmulq_f32(
                                    s_tu0,
                                    core::arch::aarch64::vsubq_f32(one, s_tu1),
                                );
                            let dist_fade: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vsubq_f32(
                                    one,
                                    Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                        core::arch::aarch64::vsubq_f32(
                                            d_v,
                                            core::arch::aarch64::vdupq_n_f32(48.0),
                                        ),
                                        core::arch::aarch64::vdupq_n_f32(1.0 / 77.0),
                                    )),
                                );
                            let pane_w: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vbslq_f32(
                                    m_y,
                                    core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vmulq_f32(
                                                core::arch::aarch64::vmulq_f32(pane_u, pane_v),
                                                dist_fade,
                                            ),
                                            zero,
                                        ),
                                        one,
                                    ),
                                    zero,
                                );
                            if core::arch::aarch64::vmaxvq_f32(pane_w) <= 0.01 {
                                let scale_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vbslq_f32(
                                        m_y,
                                        core::arch::aarch64::vdupq_n_f32(0.84),
                                        one,
                                    );
                                sb_r = core::arch::aarch64::vmulq_f32(sb_r, scale_v);
                                sb_g = core::arch::aarch64::vmulq_f32(sb_g, scale_v);
                                sb_b = core::arch::aarch64::vmulq_f32(sb_b, scale_v);
                            } else {
                                let mut pw_a: [f32; 4] = [0.0; 4];
                                let mut cx_a: [i32; 4] = [0; 4];
                                let mut cy_a: [i32; 4] = [0; 4];
                                let mut my_a: [u32; 4] = [0; 4];
                                core::arch::aarch64::vst1q_f32(pw_a.as_mut_ptr(), pane_w);
                                core::arch::aarch64::vst1q_s32(
                                    cx_a.as_mut_ptr(),
                                    core::arch::aarch64::vcvtq_s32_f32(su_fl),
                                );
                                core::arch::aarch64::vst1q_s32(
                                    cy_a.as_mut_ptr(),
                                    core::arch::aarch64::vcvtq_s32_f32(sy_fl),
                                );
                                core::arch::aarch64::vst1q_u32(my_a.as_mut_ptr(), m_y);
                                let mut bs_a: [f32; 4] = [0.0; 4];
                                let mut er_a: [f32; 4] = [0.0; 4];
                                let mut eg_a: [f32; 4] = [0.0; 4];
                                let mut eb_a: [f32; 4] = [0.0; 4];
                                let mut ra_a: [f32; 4] = [0.0; 4];
                                for lane in 0..4 {
                                    if my_a[lane] == 0 {
                                        bs_a[lane] = 1.0;
                                        continue;
                                    }
                                    let pw: f32 = pw_a[lane];
                                    if pw > 0.01 {
                                        let h_bits: u32 = ((cx_a[lane].wrapping_mul(73_856_093))
                                            ^ (cy_a[lane].wrapping_mul(19_349_663)))
                                            as u32;
                                        let bucket: u32 = h_bits % 11;
                                        if bucket == 0 {
                                            bs_a[lane] = 0.16_f32.mul_add(pw, 0.84);
                                            er_a[lane] = 1.15 * pw;
                                            eg_a[lane] = 0.92 * pw;
                                            eb_a[lane] = 0.48 * pw;
                                        } else if bucket == 1 {
                                            bs_a[lane] = 0.16_f32.mul_add(pw, 0.84);
                                            er_a[lane] = 0.32 * pw;
                                            eg_a[lane] = 0.85 * pw;
                                            eb_a[lane] = 1.25 * pw;
                                        } else {
                                            bs_a[lane] = (-0.22_f32).mul_add(pw, 0.84);
                                            ra_a[lane] = 0.22 * pw;
                                        }
                                    } else {
                                        bs_a[lane] = 0.84;
                                    }
                                }
                                let bs_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vld1q_f32(bs_a.as_ptr());
                                sb_r = core::arch::aarch64::vmulq_f32(sb_r, bs_v);
                                sb_g = core::arch::aarch64::vmulq_f32(sb_g, bs_v);
                                sb_b = core::arch::aarch64::vmulq_f32(sb_b, bs_v);
                                em_r = core::arch::aarch64::vaddq_f32(
                                    em_r,
                                    core::arch::aarch64::vld1q_f32(er_a.as_ptr()),
                                );
                                em_g = core::arch::aarch64::vaddq_f32(
                                    em_g,
                                    core::arch::aarch64::vld1q_f32(eg_a.as_ptr()),
                                );
                                em_b = core::arch::aarch64::vaddq_f32(
                                    em_b,
                                    core::arch::aarch64::vld1q_f32(eb_a.as_ptr()),
                                );
                                s_refl = core::arch::aarch64::vminq_f32(
                                    core::arch::aarch64::vaddq_f32(
                                        s_refl,
                                        core::arch::aarch64::vld1q_f32(ra_a.as_ptr()),
                                    ),
                                    core::arch::aarch64::vdupq_n_f32(0.95),
                                );
                            }
                        }
                    }
                } else if DETAIL == 1 {
                    let m_r: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcltq_f32(
                        core::arch::aarch64::vabsq_f32(wpy),
                        core::arch::aarch64::vdupq_n_f32(0.15),
                    );
                    if core::arch::aarch64::vmaxvq_u32(m_r) != 0 {
                        let wpx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vdupq_n_f32(frame_context.camera_position.get_x()),
                            rx,
                            d_v,
                        );
                        let wpz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vdupq_n_f32(frame_context.camera_position.get_z()),
                            rz,
                            d_v,
                        );
                        let abs_x: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vabsq_f32(wpx);
                        let edge_aa: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vminq_f32(
                                core::arch::aarch64::vmaxq_f32(
                                    core::arch::aarch64::vmulq_f32(
                                        d_v,
                                        core::arch::aarch64::vdupq_n_f32(
                                            frame_context.inv_height * 1.85 * 1.4,
                                        ),
                                    ),
                                    core::arch::aarch64::vdupq_n_f32(0.05),
                                ),
                                core::arch::aarch64::vdupq_n_f32(0.42),
                            );
                        let inv_2edge: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vdupq_n_f32(0.5),
                                Self::neon_rcp_4x(edge_aa),
                            );
                        let curb_w: core::arch::aarch64::float32x4_t =
                            Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vsubq_f32(
                                    abs_x,
                                    core::arch::aarch64::vsubq_f32(
                                        core::arch::aarch64::vdupq_n_f32(9.9),
                                        edge_aa,
                                    ),
                                ),
                                inv_2edge,
                            ));
                        let walk_w: core::arch::aarch64::float32x4_t =
                            Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vsubq_f32(
                                    abs_x,
                                    core::arch::aarch64::vsubq_f32(
                                        core::arch::aarch64::vdupq_n_f32(10.6),
                                        edge_aa,
                                    ),
                                ),
                                inv_2edge,
                            ));
                        let micro_fade: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vsubq_f32(
                                one,
                                Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                    core::arch::aarch64::vsubq_f32(
                                        d_v,
                                        core::arch::aarch64::vdupq_n_f32(18.0),
                                    ),
                                    core::arch::aarch64::vdupq_n_f32(1.0 / 40.0),
                                )),
                            );
                        let k31: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vdupq_n_f32(3.1);
                        let ix: core::arch::aarch64::int32x4_t =
                            core::arch::aarch64::vcvtmq_s32_f32(core::arch::aarch64::vmulq_f32(
                                wpx, k31,
                            ));
                        let iz: core::arch::aarch64::int32x4_t =
                            core::arch::aarch64::vcvtmq_s32_f32(core::arch::aarch64::vmulq_f32(
                                wpz, k31,
                            ));
                        let micro: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vcvtq_f32_s32(core::arch::aarch64::vandq_s32(
                                core::arch::aarch64::veorq_s32(ix, iz),
                                core::arch::aarch64::vdupq_n_s32(3),
                            ));
                        let om_curb: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vsubq_f32(one, curb_w);
                        let om_walk: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vsubq_f32(one, walk_w);
                        let two_f: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vdupq_n_f32(2.0);
                        let u1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vmulq_f32(
                                wpx,
                                core::arch::aarch64::vdupq_n_f32(0.14),
                            ),
                            wpz,
                            core::arch::aarch64::vdupq_n_f32(0.09),
                        );
                        let v1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vmulq_f32(
                                wpx,
                                core::arch::aarch64::vdupq_n_f32(-0.07),
                            ),
                            wpz,
                            core::arch::aarch64::vdupq_n_f32(0.13),
                        );
                        let u2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vmulq_f32(
                                wpx,
                                core::arch::aarch64::vdupq_n_f32(0.27),
                            ),
                            wpz,
                            core::arch::aarch64::vdupq_n_f32(-0.19),
                        );
                        let f1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                            one,
                            core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                                core::arch::aarch64::vmulq_f32(
                                    core::arch::aarch64::vsubq_f32(
                                        u1,
                                        core::arch::aarch64::vrndmq_f32(u1),
                                    ),
                                    two_f,
                                ),
                                one,
                            )),
                        );
                        let f2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                            one,
                            core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                                core::arch::aarch64::vmulq_f32(
                                    core::arch::aarch64::vsubq_f32(
                                        v1,
                                        core::arch::aarch64::vrndmq_f32(v1),
                                    ),
                                    two_f,
                                ),
                                one,
                            )),
                        );
                        let f3: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                            one,
                            core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                                core::arch::aarch64::vmulq_f32(
                                    core::arch::aarch64::vsubq_f32(
                                        u2,
                                        core::arch::aarch64::vrndmq_f32(u2),
                                    ),
                                    two_f,
                                ),
                                one,
                            )),
                        );
                        let puddle_raw: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_f32(
                                    core::arch::aarch64::vmulq_f32(f1, f2),
                                    core::arch::aarch64::vdupq_n_f32(0.78),
                                ),
                                f3,
                                core::arch::aarch64::vdupq_n_f32(0.34),
                            );
                        let puddle_fade: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vsubq_f32(
                                one,
                                Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                    core::arch::aarch64::vsubq_f32(
                                        d_v,
                                        core::arch::aarch64::vdupq_n_f32(40.0),
                                    ),
                                    core::arch::aarch64::vdupq_n_f32(1.0 / 60.0),
                                )),
                            );
                        let puddle: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vmulq_f32(
                                    Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                        core::arch::aarch64::vsubq_f32(
                                            puddle_raw,
                                            core::arch::aarch64::vdupq_n_f32(0.66),
                                        ),
                                        core::arch::aarch64::vdupq_n_f32(6.0),
                                    )),
                                    om_curb,
                                ),
                                puddle_fade,
                            );
                        let shoulder_dist: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                                abs_x,
                                core::arch::aarch64::vdupq_n_f32(8.95),
                            ));
                        let shoulder_w: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vsubq_f32(
                                    one,
                                    Self::neon_smoothstep_4x(core::arch::aarch64::vmulq_f32(
                                        core::arch::aarch64::vsubq_f32(
                                            shoulder_dist,
                                            core::arch::aarch64::vdupq_n_f32(0.10),
                                        ),
                                        inv_2edge,
                                    )),
                                ),
                                om_curb,
                            );
                        let dry_mask: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vsubq_f32(one, puddle);
                        let wet_albedo: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vfmsq_f32(
                                one,
                                puddle,
                                core::arch::aarch64::vdupq_n_f32(0.10),
                            );
                        let r_scale: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_f32(
                                core::arch::aarch64::vfmaq_f32(
                                    one,
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(-0.045),
                                        micro,
                                        core::arch::aarch64::vdupq_n_f32(0.03),
                                    ),
                                    core::arch::aarch64::vmulq_f32(micro_fade, dry_mask),
                                ),
                                wet_albedo,
                            );
                        let road_r: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                            core::arch::aarch64::vmulq_f32(sb_r, r_scale),
                            core::arch::aarch64::vdupq_n_f32(0.78),
                            shoulder_w,
                        );
                        let road_g: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                            core::arch::aarch64::vmulq_f32(sb_g, r_scale),
                            core::arch::aarch64::vdupq_n_f32(0.80),
                            shoulder_w,
                        );
                        let road_b: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                            core::arch::aarch64::vmulq_f32(sb_b, r_scale),
                            core::arch::aarch64::vdupq_n_f32(0.84),
                            shoulder_w,
                        );
                        let nr: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                            Self::neon_lerp_4x(
                                road_r,
                                core::arch::aarch64::vdupq_n_f32(0.55),
                                curb_w,
                            ),
                            core::arch::aarch64::vdupq_n_f32(0.26),
                            walk_w,
                        );
                        let ng: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                            Self::neon_lerp_4x(
                                road_g,
                                core::arch::aarch64::vdupq_n_f32(0.57),
                                curb_w,
                            ),
                            core::arch::aarch64::vdupq_n_f32(0.28),
                            walk_w,
                        );
                        let nb: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                            Self::neon_lerp_4x(
                                road_b,
                                core::arch::aarch64::vdupq_n_f32(0.60),
                                curb_w,
                            ),
                            core::arch::aarch64::vdupq_n_f32(0.32),
                            walk_w,
                        );
                        let road_refl: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                            core::arch::aarch64::vmulq_f32(
                                s_refl,
                                core::arch::aarch64::vdupq_n_f32(0.82),
                            ),
                            core::arch::aarch64::vdupq_n_f32(0.72),
                            puddle,
                        );
                        let n_refl: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vfmaq_f32(
                                    core::arch::aarch64::vmulq_f32(road_refl, om_curb),
                                    core::arch::aarch64::vmulq_f32(curb_w, om_walk),
                                    core::arch::aarch64::vdupq_n_f32(0.18),
                                ),
                                walk_w,
                                core::arch::aarch64::vdupq_n_f32(0.12),
                            );
                        sb_r = core::arch::aarch64::vbslq_f32(m_r, nr, sb_r);
                        sb_g = core::arch::aarch64::vbslq_f32(m_r, ng, sb_g);
                        sb_b = core::arch::aarch64::vbslq_f32(m_r, nb, sb_b);
                        s_refl = core::arch::aarch64::vbslq_f32(m_r, n_refl, s_refl);
                    }
                }
                let kd_scale: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vdupq_n_f32(tri.diffuse_scale),
                        core::arch::aarch64::vfmsq_f32(
                            one,
                            fresnel_t,
                            core::arch::aarch64::vdupq_n_f32(0.55),
                        ),
                    ),
                    core::arch::aarch64::vdupq_n_f32(0.08),
                );
                let dir_s: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vdupq_n_f32(tri.n_dot_l),
                        sh_v,
                    ),
                    kd_scale,
                );
                let ao_s: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                    core::arch::aarch64::vld1q_f32(run.ao.as_ptr().add(off)),
                    core::arch::aarch64::vdupq_n_f32(0.44),
                );
                let lit_r: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vld1q_f32(run.gi_r.as_ptr().add(off)),
                        core::arch::aarch64::vdupq_n_f32(tri.ambient_sky.get_x()),
                        ao_s,
                    ),
                    core::arch::aarch64::vdupq_n_f32(sun_col.get_x()),
                    dir_s,
                );
                let lit_g: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vld1q_f32(run.gi_g.as_ptr().add(off)),
                        core::arch::aarch64::vdupq_n_f32(tri.ambient_sky.get_y()),
                        ao_s,
                    ),
                    core::arch::aarch64::vdupq_n_f32(sun_col.get_y()),
                    dir_s,
                );
                let lit_b: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vld1q_f32(run.gi_b.as_ptr().add(off)),
                        core::arch::aarch64::vdupq_n_f32(tri.ambient_sky.get_z()),
                        ao_s,
                    ),
                    core::arch::aarch64::vdupq_n_f32(sun_col.get_z()),
                    dir_s,
                );
                let mut rad_r: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vfmaq_f32(spec_r, sb_r, lit_r),
                    em_r,
                );
                let mut rad_g: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vfmaq_f32(spec_g, sb_g, lit_g),
                    em_g,
                );
                let mut rad_b: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vfmaq_f32(spec_b, sb_b, lit_b),
                    em_b,
                );
                if tri.do_refl {
                    let refl_f: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                        core::arch::aarch64::vmaxq_f32(
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vdupq_n_f32(0.18 + tri.metallic * 0.25),
                                fresnel_t,
                                core::arch::aarch64::vdupq_n_f32(0.82),
                            ),
                            core::arch::aarch64::vdupq_n_f32(0.18),
                        ),
                        core::arch::aarch64::vdupq_n_f32(0.95),
                    );
                    let refl_b: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                        core::arch::aarch64::vmaxq_f32(
                            core::arch::aarch64::vmulq_f32(s_refl, refl_f),
                            zero,
                        ),
                        core::arch::aarch64::vdupq_n_f32(0.82),
                    );
                    let rr_v: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vld1q_f32(run.refl_r.as_ptr().add(off));
                    let rg_v: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vld1q_f32(run.refl_g.as_ptr().add(off));
                    let rb_v: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vld1q_f32(run.refl_b.as_ptr().add(off));
                    rad_r = Self::neon_lerp_4x(rad_r, rr_v, refl_b);
                    rad_g = Self::neon_lerp_4x(rad_g, rg_v, refl_b);
                    rad_b = Self::neon_lerp_4x(rad_b, rb_v, refl_b);
                }
                if frame_context.fog_on {
                    let pos_y: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vmaxq_f32(wpy, zero);
                    let h_att: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                        Self::neon_rcp_4x(core::arch::aarch64::vfmaq_f32(
                            one,
                            pos_y,
                            core::arch::aarch64::vdupq_n_f32(0.045),
                        )),
                        core::arch::aarch64::vdupq_n_f32(0.32),
                    );
                    let fd: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vmulq_f32(
                            d_v,
                            core::arch::aarch64::vdupq_n_f32(frame_context.inv_fog_distance),
                        ),
                        h_att,
                    );
                    let fog_t: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                        core::arch::aarch64::vmaxq_f32(
                            core::arch::aarch64::vmulq_f32(
                                fd,
                                Self::neon_rcp_4x(core::arch::aarch64::vaddq_f32(one, fd)),
                            ),
                            zero,
                        ),
                        core::arch::aarch64::vdupq_n_f32(0.85),
                    );
                    let sun_align: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vmaxq_f32(core::arch::aarch64::vnegq_f32(vdl), zero);
                    let sa2: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vmulq_f32(sun_align, sun_align);
                    let shaft55: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vmulq_f32(
                            core::arch::aarch64::vmulq_f32(sa2, sa2),
                            fog_t,
                        ),
                        core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vdupq_n_f32(0.35 * 0.55),
                            sh_v,
                            core::arch::aarch64::vdupq_n_f32(0.65 * 0.55),
                        ),
                    );
                    let fog_r: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vdupq_n_f32(sky_horizon.get_x()),
                        core::arch::aarch64::vdupq_n_f32(sun_col.get_x()),
                        shaft55,
                    );
                    let fog_g: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vdupq_n_f32(sky_horizon.get_y()),
                        core::arch::aarch64::vdupq_n_f32(sun_col.get_y()),
                        shaft55,
                    );
                    let fog_b: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vdupq_n_f32(sky_horizon.get_z()),
                        core::arch::aarch64::vdupq_n_f32(sun_col.get_z()),
                        shaft55,
                    );
                    rad_r = Self::neon_lerp_4x(rad_r, fog_r, fog_t);
                    rad_g = Self::neon_lerp_4x(rad_g, fog_g, fog_t);
                    rad_b = Self::neon_lerp_4x(rad_b, fog_b, fog_t);
                }
                let exp_s: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(frame_context.exposure_scale);
                core::arch::aarch64::vst1q_f32(
                    exp_r_arr.as_mut_ptr(),
                    core::arch::aarch64::vmulq_f32(rad_r, exp_s),
                );
                core::arch::aarch64::vst1q_f32(
                    exp_g_arr.as_mut_ptr(),
                    core::arch::aarch64::vmulq_f32(rad_g, exp_s),
                );
                core::arch::aarch64::vst1q_f32(
                    exp_b_arr.as_mut_ptr(),
                    core::arch::aarch64::vmulq_f32(rad_b, exp_s),
                );
            }
        }
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: Stack `[f32; 4]` and 16-byte-aligned `RunScratch32` (`off <= 28`) are valid; SSE2 is mandatory on `x86_64`.
            unsafe {
                let zero: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_setzero_ps();
                let one: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(1.0);
                let two: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(2.0);
                let abs_mask: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(-0.0);
                let lane_idx_arr: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
                let lane_idx: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(lane_idx_arr.as_ptr());
                let rx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_set1_ps(raw_ray.get_x()),
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(ray_dx.get_x()),
                        lane_idx,
                    ),
                );
                let ry: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_set1_ps(raw_ray.get_y()),
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(ray_dx.get_y()),
                        lane_idx,
                    ),
                );
                let rz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_set1_ps(raw_ray.get_z()),
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(ray_dx.get_z()),
                        lane_idx,
                    ),
                );
                let len_sq: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_mul_ps(rx, rx),
                            core::arch::x86_64::_mm_mul_ps(ry, ry),
                        ),
                        core::arch::x86_64::_mm_mul_ps(rz, rz),
                    ),
                    core::arch::x86_64::_mm_set1_ps(1e-12),
                );
                let est: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_rsqrt_ps(len_sq);
                let inv_l: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(0.5), est),
                    core::arch::x86_64::_mm_sub_ps(
                        core::arch::x86_64::_mm_set1_ps(3.0),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_mul_ps(len_sq, est),
                            est,
                        ),
                    ),
                );
                let ndv_num: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_set1_ps(-sn.dot(raw_ray)),
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(-sn.dot(ray_dx)),
                        lane_idx,
                    ),
                );
                let ndv_raw: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_mul_ps(ndv_num, inv_l);
                let ndv: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                    core::arch::x86_64::_mm_max_ps(ndv_raw, core::arch::x86_64::_mm_set1_ps(0.02)),
                    one,
                );
                let f_om: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(one, ndv);
                let f_om2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(f_om, f_om);
                let fresnel_t: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                    core::arch::x86_64::_mm_mul_ps(f_om2, f_om2),
                    f_om,
                );
                let vdl_num: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_set1_ps(-sun_dir.dot(raw_ray)),
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(-sun_dir.dot(ray_dx)),
                        lane_idx,
                    ),
                );
                let vdl: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_mul_ps(vdl_num, inv_l);
                let sh_v: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(run.shadow.as_ptr().add(off));
                let (spec_r, spec_g, spec_b): (
                    core::arch::x86_64::__m128,
                    core::arch::x86_64::__m128,
                    core::arch::x86_64::__m128,
                ) = if tri.n_dot_l > 0.0 {
                    let ndl_v: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_set1_ps(tri.n_dot_l);
                    let ndh_u: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                        core::arch::x86_64::_mm_add_ps(ndl_v, ndv_raw),
                        zero,
                    );
                    let h_lsq: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                        core::arch::x86_64::_mm_add_ps(
                            two,
                            core::arch::x86_64::_mm_mul_ps(two, vdl),
                        ),
                        core::arch::x86_64::_mm_set1_ps(1e-6),
                    );
                    let ndh_sq: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_div_ps(
                        core::arch::x86_64::_mm_mul_ps(ndh_u, ndh_u),
                        h_lsq,
                    );
                    let ggx_den: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        one,
                        core::arch::x86_64::_mm_mul_ps(
                            ndh_sq,
                            core::arch::x86_64::_mm_set1_ps(tri.alpha2 - 1.0),
                        ),
                    );
                    let ggx_term: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(1e-4),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_mul_ps(ggx_den, ggx_den),
                            core::arch::x86_64::_mm_set1_ps(PI),
                        ),
                    );
                    let vis_den: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(0.08),
                        core::arch::x86_64::_mm_mul_ps(
                            ndv,
                            core::arch::x86_64::_mm_set1_ps(tri.n_dot_l.max(0.06)),
                        ),
                    );
                    let spec_num: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(0.25 * tri.alpha2 * tri.n_dot_l),
                        sh_v,
                    );
                    let spec_s: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                        core::arch::x86_64::_mm_div_ps(
                            spec_num,
                            core::arch::x86_64::_mm_mul_ps(ggx_term, vis_den),
                        ),
                        core::arch::x86_64::_mm_set1_ps(4.5),
                    );
                    let fr_r: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(tri.f0.get_x()),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(1.0 - tri.f0.get_x()),
                            fresnel_t,
                        ),
                    );
                    let fr_g: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(tri.f0.get_y()),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(1.0 - tri.f0.get_y()),
                            fresnel_t,
                        ),
                    );
                    let fr_b: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(tri.f0.get_z()),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(1.0 - tri.f0.get_z()),
                            fresnel_t,
                        ),
                    );
                    (
                        core::arch::x86_64::_mm_mul_ps(
                            fr_r,
                            core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_set1_ps(sun_col.get_x()),
                                spec_s,
                            ),
                        ),
                        core::arch::x86_64::_mm_mul_ps(
                            fr_g,
                            core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_set1_ps(sun_col.get_y()),
                                spec_s,
                            ),
                        ),
                        core::arch::x86_64::_mm_mul_ps(
                            fr_b,
                            core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_set1_ps(sun_col.get_z()),
                                spec_s,
                            ),
                        ),
                    )
                } else {
                    (zero, zero, zero)
                };
                let d_v: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(run.depths.as_ptr().add(off));
                let wpy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_set1_ps(frame_context.camera_position.get_y()),
                    core::arch::x86_64::_mm_mul_ps(ry, d_v),
                );
                let mut sb_r: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(tri.mat_base.get_x());
                let mut sb_g: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(tri.mat_base.get_y());
                let mut sb_b: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(tri.mat_base.get_z());
                let mut em_r: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(tri.mat_emissive.get_x());
                let mut em_g: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(tri.mat_emissive.get_y());
                let mut em_b: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(tri.mat_emissive.get_z());
                let mut s_refl: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(tri.mat_refl);
                if DETAIL == 2 {
                    let m_y: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_cmpgt_ps(wpy, core::arch::x86_64::_mm_set1_ps(2.4));
                    if core::arch::x86_64::_mm_movemask_ps(m_y) != 0 {
                        let wpx_sz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                            d_v,
                            core::arch::x86_64::_mm_set1_ps(frame_context.inv_height * 1.85),
                        );
                        let sy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                            wpy,
                            core::arch::x86_64::_mm_set1_ps(0.32),
                        );
                        let sy_fl: core::arch::x86_64::__m128 = Self::sse_floor_4x(sy);
                        let fy_win: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_sub_ps(sy, sy_fl);
                        let aa_lo: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_set1_ps(0.02);
                        let aa_hi: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_set1_ps(0.34);
                        let aa_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                            core::arch::x86_64::_mm_max_ps(
                                core::arch::x86_64::_mm_mul_ps(
                                    wpx_sz,
                                    core::arch::x86_64::_mm_set1_ps(0.32),
                                ),
                                aa_lo,
                            ),
                            aa_hi,
                        );
                        let half: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(0.5);
                        let inv_2aa_v: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_div_ps(half, aa_v);
                        let s_tv0: core::arch::x86_64::__m128 =
                            Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_sub_ps(
                                    fy_win,
                                    core::arch::x86_64::_mm_sub_ps(
                                        core::arch::x86_64::_mm_set1_ps(0.20),
                                        aa_v,
                                    ),
                                ),
                                inv_2aa_v,
                            ));
                        let s_tv1: core::arch::x86_64::__m128 =
                            Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_sub_ps(
                                    fy_win,
                                    core::arch::x86_64::_mm_sub_ps(
                                        core::arch::x86_64::_mm_set1_ps(0.82),
                                        aa_v,
                                    ),
                                ),
                                inv_2aa_v,
                            ));
                        let pane_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                            s_tv0,
                            core::arch::x86_64::_mm_sub_ps(one, s_tv1),
                        );
                        if Self::sse_hmax_4x(core::arch::x86_64::_mm_and_ps(m_y, pane_v)) <= 0.01 {
                            let scale_v: core::arch::x86_64::__m128 = Self::sse_select_4x(
                                m_y,
                                core::arch::x86_64::_mm_set1_ps(0.84),
                                one,
                            );
                            sb_r = core::arch::x86_64::_mm_mul_ps(sb_r, scale_v);
                            sb_g = core::arch::x86_64::_mm_mul_ps(sb_g, scale_v);
                            sb_b = core::arch::x86_64::_mm_mul_ps(sb_b, scale_v);
                        } else {
                            let u_coord: core::arch::x86_64::__m128 = if sn.get_x().abs() > 0.5 {
                                core::arch::x86_64::_mm_add_ps(
                                    core::arch::x86_64::_mm_set1_ps(
                                        frame_context.camera_position.get_z(),
                                    ),
                                    core::arch::x86_64::_mm_mul_ps(rz, d_v),
                                )
                            } else {
                                core::arch::x86_64::_mm_add_ps(
                                    core::arch::x86_64::_mm_set1_ps(
                                        frame_context.camera_position.get_x(),
                                    ),
                                    core::arch::x86_64::_mm_mul_ps(rx, d_v),
                                )
                            };
                            let su: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                                u_coord,
                                core::arch::x86_64::_mm_set1_ps(0.45),
                            );
                            let su_fl: core::arch::x86_64::__m128 = Self::sse_floor_4x(su);
                            let fx_win: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_sub_ps(su, su_fl);
                            let aa_u: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                                core::arch::x86_64::_mm_max_ps(
                                    core::arch::x86_64::_mm_mul_ps(
                                        wpx_sz,
                                        core::arch::x86_64::_mm_set1_ps(0.45),
                                    ),
                                    aa_lo,
                                ),
                                aa_hi,
                            );
                            let inv_2aa_u: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_div_ps(half, aa_u);
                            let s_tu0: core::arch::x86_64::__m128 =
                                Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                    core::arch::x86_64::_mm_sub_ps(
                                        fx_win,
                                        core::arch::x86_64::_mm_sub_ps(
                                            core::arch::x86_64::_mm_set1_ps(0.16),
                                            aa_u,
                                        ),
                                    ),
                                    inv_2aa_u,
                                ));
                            let s_tu1: core::arch::x86_64::__m128 =
                                Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                    core::arch::x86_64::_mm_sub_ps(
                                        fx_win,
                                        core::arch::x86_64::_mm_sub_ps(
                                            core::arch::x86_64::_mm_set1_ps(0.84),
                                            aa_u,
                                        ),
                                    ),
                                    inv_2aa_u,
                                ));
                            let pane_u: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                                s_tu0,
                                core::arch::x86_64::_mm_sub_ps(one, s_tu1),
                            );
                            let dist_fade: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_sub_ps(
                                    one,
                                    Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                        core::arch::x86_64::_mm_sub_ps(
                                            d_v,
                                            core::arch::x86_64::_mm_set1_ps(48.0),
                                        ),
                                        core::arch::x86_64::_mm_set1_ps(1.0 / 77.0),
                                    )),
                                );
                            let pane_w: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                                m_y,
                                core::arch::x86_64::_mm_min_ps(
                                    core::arch::x86_64::_mm_max_ps(
                                        core::arch::x86_64::_mm_mul_ps(
                                            core::arch::x86_64::_mm_mul_ps(pane_u, pane_v),
                                            dist_fade,
                                        ),
                                        zero,
                                    ),
                                    one,
                                ),
                            );
                            if Self::sse_hmax_4x(pane_w) <= 0.01 {
                                let scale_v: core::arch::x86_64::__m128 = Self::sse_select_4x(
                                    m_y,
                                    core::arch::x86_64::_mm_set1_ps(0.84),
                                    one,
                                );
                                sb_r = core::arch::x86_64::_mm_mul_ps(sb_r, scale_v);
                                sb_g = core::arch::x86_64::_mm_mul_ps(sb_g, scale_v);
                                sb_b = core::arch::x86_64::_mm_mul_ps(sb_b, scale_v);
                            } else {
                                let mut pw_a: [f32; 4] = [0.0; 4];
                                let mut cx_a: [i32; 4] = [0; 4];
                                let mut cy_a: [i32; 4] = [0; 4];
                                let my_mask: i32 = core::arch::x86_64::_mm_movemask_ps(m_y);
                                core::arch::x86_64::_mm_storeu_ps(pw_a.as_mut_ptr(), pane_w);
                                core::arch::x86_64::_mm_storeu_si128(
                                    cx_a.as_mut_ptr().cast::<core::arch::x86_64::__m128i>(),
                                    core::arch::x86_64::_mm_cvttps_epi32(su_fl),
                                );
                                core::arch::x86_64::_mm_storeu_si128(
                                    cy_a.as_mut_ptr().cast::<core::arch::x86_64::__m128i>(),
                                    core::arch::x86_64::_mm_cvttps_epi32(sy_fl),
                                );
                                let mut bs_a: [f32; 4] = [0.0; 4];
                                let mut er_a: [f32; 4] = [0.0; 4];
                                let mut eg_a: [f32; 4] = [0.0; 4];
                                let mut eb_a: [f32; 4] = [0.0; 4];
                                let mut ra_a: [f32; 4] = [0.0; 4];
                                for lane in 0..4 {
                                    if (my_mask & (1 << lane)) == 0 {
                                        bs_a[lane] = 1.0;
                                        continue;
                                    }
                                    let pw: f32 = pw_a[lane];
                                    if pw > 0.01 {
                                        let h_bits: u32 = ((cx_a[lane].wrapping_mul(73_856_093))
                                            ^ (cy_a[lane].wrapping_mul(19_349_663)))
                                            as u32;
                                        let bucket: u32 = h_bits % 11;
                                        if bucket == 0 {
                                            bs_a[lane] = 0.16_f32.mul_add(pw, 0.84);
                                            er_a[lane] = 1.15 * pw;
                                            eg_a[lane] = 0.92 * pw;
                                            eb_a[lane] = 0.48 * pw;
                                        } else if bucket == 1 {
                                            bs_a[lane] = 0.16_f32.mul_add(pw, 0.84);
                                            er_a[lane] = 0.32 * pw;
                                            eg_a[lane] = 0.85 * pw;
                                            eb_a[lane] = 1.25 * pw;
                                        } else {
                                            bs_a[lane] = (-0.22_f32).mul_add(pw, 0.84);
                                            ra_a[lane] = 0.22 * pw;
                                        }
                                    } else {
                                        bs_a[lane] = 0.84;
                                    }
                                }
                                let bs_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_loadu_ps(bs_a.as_ptr());
                                sb_r = core::arch::x86_64::_mm_mul_ps(sb_r, bs_v);
                                sb_g = core::arch::x86_64::_mm_mul_ps(sb_g, bs_v);
                                sb_b = core::arch::x86_64::_mm_mul_ps(sb_b, bs_v);
                                em_r = core::arch::x86_64::_mm_add_ps(
                                    em_r,
                                    core::arch::x86_64::_mm_loadu_ps(er_a.as_ptr()),
                                );
                                em_g = core::arch::x86_64::_mm_add_ps(
                                    em_g,
                                    core::arch::x86_64::_mm_loadu_ps(eg_a.as_ptr()),
                                );
                                em_b = core::arch::x86_64::_mm_add_ps(
                                    em_b,
                                    core::arch::x86_64::_mm_loadu_ps(eb_a.as_ptr()),
                                );
                                s_refl = core::arch::x86_64::_mm_min_ps(
                                    core::arch::x86_64::_mm_add_ps(
                                        s_refl,
                                        core::arch::x86_64::_mm_loadu_ps(ra_a.as_ptr()),
                                    ),
                                    core::arch::x86_64::_mm_set1_ps(0.95),
                                );
                            }
                        }
                    }
                } else if DETAIL == 1 {
                    let m_r: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmplt_ps(
                        core::arch::x86_64::_mm_andnot_ps(abs_mask, wpy),
                        core::arch::x86_64::_mm_set1_ps(0.15),
                    );
                    if core::arch::x86_64::_mm_movemask_ps(m_r) != 0 {
                        let wpx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_set1_ps(frame_context.camera_position.get_x()),
                            core::arch::x86_64::_mm_mul_ps(rx, d_v),
                        );
                        let wpz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_set1_ps(frame_context.camera_position.get_z()),
                            core::arch::x86_64::_mm_mul_ps(rz, d_v),
                        );
                        let abs_x: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_andnot_ps(abs_mask, wpx);
                        let edge_aa: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                            core::arch::x86_64::_mm_max_ps(
                                core::arch::x86_64::_mm_mul_ps(
                                    d_v,
                                    core::arch::x86_64::_mm_set1_ps(
                                        frame_context.inv_height * 1.85 * 1.4,
                                    ),
                                ),
                                core::arch::x86_64::_mm_set1_ps(0.05),
                            ),
                            core::arch::x86_64::_mm_set1_ps(0.42),
                        );
                        let inv_2edge: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_div_ps(
                            core::arch::x86_64::_mm_set1_ps(0.5),
                            edge_aa,
                        );
                        let curb_w: core::arch::x86_64::__m128 =
                            Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_sub_ps(
                                    abs_x,
                                    core::arch::x86_64::_mm_sub_ps(
                                        core::arch::x86_64::_mm_set1_ps(9.9),
                                        edge_aa,
                                    ),
                                ),
                                inv_2edge,
                            ));
                        let walk_w: core::arch::x86_64::__m128 =
                            Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_sub_ps(
                                    abs_x,
                                    core::arch::x86_64::_mm_sub_ps(
                                        core::arch::x86_64::_mm_set1_ps(10.6),
                                        edge_aa,
                                    ),
                                ),
                                inv_2edge,
                            ));
                        let micro_fade: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                            one,
                            Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_sub_ps(
                                    d_v,
                                    core::arch::x86_64::_mm_set1_ps(18.0),
                                ),
                                core::arch::x86_64::_mm_set1_ps(1.0 / 40.0),
                            )),
                        );
                        let k31: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(3.1);
                        let ix: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_cvttps_epi32(
                            Self::sse_floor_4x(core::arch::x86_64::_mm_mul_ps(wpx, k31)),
                        );
                        let iz: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_cvttps_epi32(
                            Self::sse_floor_4x(core::arch::x86_64::_mm_mul_ps(wpz, k31)),
                        );
                        let micro: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_cvtepi32_ps(core::arch::x86_64::_mm_and_si128(
                                core::arch::x86_64::_mm_xor_si128(ix, iz),
                                core::arch::x86_64::_mm_set1_epi32(3),
                            ));
                        let om_curb: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_sub_ps(one, curb_w);
                        let om_walk: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_sub_ps(one, walk_w);
                        let two_f: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_set1_ps(2.0);
                        let u1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_mul_ps(
                                wpx,
                                core::arch::x86_64::_mm_set1_ps(0.14),
                            ),
                            core::arch::x86_64::_mm_mul_ps(
                                wpz,
                                core::arch::x86_64::_mm_set1_ps(0.09),
                            ),
                        );
                        let v1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_mul_ps(
                                wpx,
                                core::arch::x86_64::_mm_set1_ps(-0.07),
                            ),
                            core::arch::x86_64::_mm_mul_ps(
                                wpz,
                                core::arch::x86_64::_mm_set1_ps(0.13),
                            ),
                        );
                        let u2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_mul_ps(
                                wpx,
                                core::arch::x86_64::_mm_set1_ps(0.27),
                            ),
                            core::arch::x86_64::_mm_mul_ps(
                                wpz,
                                core::arch::x86_64::_mm_set1_ps(-0.19),
                            ),
                        );
                        let f1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                            one,
                            core::arch::x86_64::_mm_andnot_ps(
                                abs_mask,
                                core::arch::x86_64::_mm_sub_ps(
                                    core::arch::x86_64::_mm_mul_ps(
                                        core::arch::x86_64::_mm_sub_ps(u1, Self::sse_floor_4x(u1)),
                                        two_f,
                                    ),
                                    one,
                                ),
                            ),
                        );
                        let f2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                            one,
                            core::arch::x86_64::_mm_andnot_ps(
                                abs_mask,
                                core::arch::x86_64::_mm_sub_ps(
                                    core::arch::x86_64::_mm_mul_ps(
                                        core::arch::x86_64::_mm_sub_ps(v1, Self::sse_floor_4x(v1)),
                                        two_f,
                                    ),
                                    one,
                                ),
                            ),
                        );
                        let f3: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                            one,
                            core::arch::x86_64::_mm_andnot_ps(
                                abs_mask,
                                core::arch::x86_64::_mm_sub_ps(
                                    core::arch::x86_64::_mm_mul_ps(
                                        core::arch::x86_64::_mm_sub_ps(u2, Self::sse_floor_4x(u2)),
                                        two_f,
                                    ),
                                    one,
                                ),
                            ),
                        );
                        let puddle_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_mul_ps(
                                core::arch::x86_64::_mm_mul_ps(f1, f2),
                                core::arch::x86_64::_mm_set1_ps(0.78),
                            ),
                            core::arch::x86_64::_mm_mul_ps(
                                f3,
                                core::arch::x86_64::_mm_set1_ps(0.34),
                            ),
                        );
                        let puddle_fade: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_sub_ps(
                                one,
                                Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                    core::arch::x86_64::_mm_sub_ps(
                                        d_v,
                                        core::arch::x86_64::_mm_set1_ps(40.0),
                                    ),
                                    core::arch::x86_64::_mm_set1_ps(1.0 / 60.0),
                                )),
                            );
                        let puddle: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_mul_ps(
                                Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                    core::arch::x86_64::_mm_sub_ps(
                                        puddle_raw,
                                        core::arch::x86_64::_mm_set1_ps(0.66),
                                    ),
                                    core::arch::x86_64::_mm_set1_ps(6.0),
                                )),
                                om_curb,
                            ),
                            puddle_fade,
                        );
                        let shoulder_dist: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_andnot_ps(
                                abs_mask,
                                core::arch::x86_64::_mm_sub_ps(
                                    abs_x,
                                    core::arch::x86_64::_mm_set1_ps(8.95),
                                ),
                            );
                        let shoulder_w: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_sub_ps(
                                one,
                                Self::sse_smoothstep_4x(core::arch::x86_64::_mm_mul_ps(
                                    core::arch::x86_64::_mm_sub_ps(
                                        shoulder_dist,
                                        core::arch::x86_64::_mm_set1_ps(0.10),
                                    ),
                                    inv_2edge,
                                )),
                            ),
                            om_curb,
                        );
                        let dry_mask: core::arch::x86_64::__m128 =
                            core::arch::x86_64::_mm_sub_ps(one, puddle);
                        let wet_albedo: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                            one,
                            core::arch::x86_64::_mm_mul_ps(
                                puddle,
                                core::arch::x86_64::_mm_set1_ps(0.10),
                            ),
                        );
                        let r_scale: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_add_ps(
                                one,
                                core::arch::x86_64::_mm_mul_ps(
                                    core::arch::x86_64::_mm_add_ps(
                                        core::arch::x86_64::_mm_set1_ps(-0.045),
                                        core::arch::x86_64::_mm_mul_ps(
                                            micro,
                                            core::arch::x86_64::_mm_set1_ps(0.03),
                                        ),
                                    ),
                                    core::arch::x86_64::_mm_mul_ps(micro_fade, dry_mask),
                                ),
                            ),
                            wet_albedo,
                        );
                        let road_r: core::arch::x86_64::__m128 = Self::sse_lerp_4x(
                            core::arch::x86_64::_mm_mul_ps(sb_r, r_scale),
                            core::arch::x86_64::_mm_set1_ps(0.78),
                            shoulder_w,
                        );
                        let road_g: core::arch::x86_64::__m128 = Self::sse_lerp_4x(
                            core::arch::x86_64::_mm_mul_ps(sb_g, r_scale),
                            core::arch::x86_64::_mm_set1_ps(0.80),
                            shoulder_w,
                        );
                        let road_b: core::arch::x86_64::__m128 = Self::sse_lerp_4x(
                            core::arch::x86_64::_mm_mul_ps(sb_b, r_scale),
                            core::arch::x86_64::_mm_set1_ps(0.84),
                            shoulder_w,
                        );
                        let nr: core::arch::x86_64::__m128 = Self::sse_lerp_4x(
                            Self::sse_lerp_4x(
                                road_r,
                                core::arch::x86_64::_mm_set1_ps(0.55),
                                curb_w,
                            ),
                            core::arch::x86_64::_mm_set1_ps(0.26),
                            walk_w,
                        );
                        let ng: core::arch::x86_64::__m128 = Self::sse_lerp_4x(
                            Self::sse_lerp_4x(
                                road_g,
                                core::arch::x86_64::_mm_set1_ps(0.57),
                                curb_w,
                            ),
                            core::arch::x86_64::_mm_set1_ps(0.28),
                            walk_w,
                        );
                        let nb: core::arch::x86_64::__m128 = Self::sse_lerp_4x(
                            Self::sse_lerp_4x(
                                road_b,
                                core::arch::x86_64::_mm_set1_ps(0.60),
                                curb_w,
                            ),
                            core::arch::x86_64::_mm_set1_ps(0.32),
                            walk_w,
                        );
                        let road_refl: core::arch::x86_64::__m128 = Self::sse_lerp_4x(
                            core::arch::x86_64::_mm_mul_ps(
                                s_refl,
                                core::arch::x86_64::_mm_set1_ps(0.82),
                            ),
                            core::arch::x86_64::_mm_set1_ps(0.72),
                            puddle,
                        );
                        let n_refl: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_add_ps(
                                core::arch::x86_64::_mm_mul_ps(road_refl, om_curb),
                                core::arch::x86_64::_mm_mul_ps(
                                    core::arch::x86_64::_mm_mul_ps(curb_w, om_walk),
                                    core::arch::x86_64::_mm_set1_ps(0.18),
                                ),
                            ),
                            core::arch::x86_64::_mm_mul_ps(
                                walk_w,
                                core::arch::x86_64::_mm_set1_ps(0.12),
                            ),
                        );
                        sb_r = Self::sse_select_4x(m_r, nr, sb_r);
                        sb_g = Self::sse_select_4x(m_r, ng, sb_g);
                        sb_b = Self::sse_select_4x(m_r, nb, sb_b);
                        s_refl = Self::sse_select_4x(m_r, n_refl, s_refl);
                    }
                }
                let kd_scale: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(tri.diffuse_scale),
                        core::arch::x86_64::_mm_sub_ps(
                            one,
                            core::arch::x86_64::_mm_mul_ps(
                                fresnel_t,
                                core::arch::x86_64::_mm_set1_ps(0.55),
                            ),
                        ),
                    ),
                    core::arch::x86_64::_mm_set1_ps(0.08),
                );
                let dir_s: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(tri.n_dot_l),
                        sh_v,
                    ),
                    kd_scale,
                );
                let ao_s: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                    core::arch::x86_64::_mm_loadu_ps(run.ao.as_ptr().add(off)),
                    core::arch::x86_64::_mm_set1_ps(0.44),
                );
                let lit_r: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_loadu_ps(run.gi_r.as_ptr().add(off)),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(tri.ambient_sky.get_x()),
                            ao_s,
                        ),
                    ),
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(sun_col.get_x()),
                        dir_s,
                    ),
                );
                let lit_g: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_loadu_ps(run.gi_g.as_ptr().add(off)),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(tri.ambient_sky.get_y()),
                            ao_s,
                        ),
                    ),
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(sun_col.get_y()),
                        dir_s,
                    ),
                );
                let lit_b: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_loadu_ps(run.gi_b.as_ptr().add(off)),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(tri.ambient_sky.get_z()),
                            ao_s,
                        ),
                    ),
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_set1_ps(sun_col.get_z()),
                        dir_s,
                    ),
                );
                let mut rad_r: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        spec_r,
                        core::arch::x86_64::_mm_mul_ps(sb_r, lit_r),
                    ),
                    em_r,
                );
                let mut rad_g: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        spec_g,
                        core::arch::x86_64::_mm_mul_ps(sb_g, lit_g),
                    ),
                    em_g,
                );
                let mut rad_b: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        spec_b,
                        core::arch::x86_64::_mm_mul_ps(sb_b, lit_b),
                    ),
                    em_b,
                );
                if tri.do_refl {
                    let refl_f: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                        core::arch::x86_64::_mm_max_ps(
                            core::arch::x86_64::_mm_add_ps(
                                core::arch::x86_64::_mm_set1_ps(0.18 + tri.metallic * 0.25),
                                core::arch::x86_64::_mm_mul_ps(
                                    fresnel_t,
                                    core::arch::x86_64::_mm_set1_ps(0.82),
                                ),
                            ),
                            core::arch::x86_64::_mm_set1_ps(0.18),
                        ),
                        core::arch::x86_64::_mm_set1_ps(0.95),
                    );
                    let refl_b: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                        core::arch::x86_64::_mm_max_ps(
                            core::arch::x86_64::_mm_mul_ps(s_refl, refl_f),
                            zero,
                        ),
                        core::arch::x86_64::_mm_set1_ps(0.82),
                    );
                    let rr_v: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_loadu_ps(run.refl_r.as_ptr().add(off));
                    let rg_v: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_loadu_ps(run.refl_g.as_ptr().add(off));
                    let rb_v: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_loadu_ps(run.refl_b.as_ptr().add(off));
                    rad_r = Self::sse_lerp_4x(rad_r, rr_v, refl_b);
                    rad_g = Self::sse_lerp_4x(rad_g, rg_v, refl_b);
                    rad_b = Self::sse_lerp_4x(rad_b, rb_v, refl_b);
                }
                if frame_context.fog_on {
                    let pos_y: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_max_ps(wpy, zero);
                    let h_att: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                        core::arch::x86_64::_mm_div_ps(
                            one,
                            core::arch::x86_64::_mm_add_ps(
                                one,
                                core::arch::x86_64::_mm_mul_ps(
                                    pos_y,
                                    core::arch::x86_64::_mm_set1_ps(0.045),
                                ),
                            ),
                        ),
                        core::arch::x86_64::_mm_set1_ps(0.32),
                    );
                    let fd: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_mul_ps(
                            d_v,
                            core::arch::x86_64::_mm_set1_ps(frame_context.inv_fog_distance),
                        ),
                        h_att,
                    );
                    let fog_t: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                        core::arch::x86_64::_mm_max_ps(
                            core::arch::x86_64::_mm_div_ps(
                                fd,
                                core::arch::x86_64::_mm_add_ps(one, fd),
                            ),
                            zero,
                        ),
                        core::arch::x86_64::_mm_set1_ps(0.85),
                    );
                    let sun_align: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                        core::arch::x86_64::_mm_xor_ps(vdl, abs_mask),
                        zero,
                    );
                    let sa2: core::arch::x86_64::__m128 =
                        core::arch::x86_64::_mm_mul_ps(sun_align, sun_align);
                    let shaft55: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_mul_ps(sa2, sa2),
                            fog_t,
                        ),
                        core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_set1_ps(0.35 * 0.55),
                            core::arch::x86_64::_mm_mul_ps(
                                sh_v,
                                core::arch::x86_64::_mm_set1_ps(0.65 * 0.55),
                            ),
                        ),
                    );
                    let fog_r: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(sky_horizon.get_x()),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(sun_col.get_x()),
                            shaft55,
                        ),
                    );
                    let fog_g: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(sky_horizon.get_y()),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(sun_col.get_y()),
                            shaft55,
                        ),
                    );
                    let fog_b: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(sky_horizon.get_z()),
                        core::arch::x86_64::_mm_mul_ps(
                            core::arch::x86_64::_mm_set1_ps(sun_col.get_z()),
                            shaft55,
                        ),
                    );
                    rad_r = Self::sse_lerp_4x(rad_r, fog_r, fog_t);
                    rad_g = Self::sse_lerp_4x(rad_g, fog_g, fog_t);
                    rad_b = Self::sse_lerp_4x(rad_b, fog_b, fog_t);
                }
                let exp_s: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(frame_context.exposure_scale);
                core::arch::x86_64::_mm_storeu_ps(
                    exp_r_arr.as_mut_ptr(),
                    core::arch::x86_64::_mm_mul_ps(rad_r, exp_s),
                );
                core::arch::x86_64::_mm_storeu_ps(
                    exp_g_arr.as_mut_ptr(),
                    core::arch::x86_64::_mm_mul_ps(rad_g, exp_s),
                );
                core::arch::x86_64::_mm_storeu_ps(
                    exp_b_arr.as_mut_ptr(),
                    core::arch::x86_64::_mm_mul_ps(rad_b, exp_s),
                );
            }
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            // SAFETY: Stack `[f32; 4]` and 16-byte-aligned `RunScratch32` (`off <= 28`) are valid; `simd128` is enabled on `wasm32`.
            unsafe {
                let zero: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.0);
                let one: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(1.0);
                let two: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(2.0);
                let lane_idx_arr: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
                let lane_idx: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(lane_idx_arr.as_ptr().cast());
                let rx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_splat(raw_ray.get_x()),
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(ray_dx.get_x()),
                        lane_idx,
                    ),
                );
                let ry: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_splat(raw_ray.get_y()),
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(ray_dx.get_y()),
                        lane_idx,
                    ),
                );
                let rz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_splat(raw_ray.get_z()),
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(ray_dx.get_z()),
                        lane_idx,
                    ),
                );
                let len_sq: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_mul(rx, rx),
                            core::arch::wasm32::f32x4_mul(ry, ry),
                        ),
                        core::arch::wasm32::f32x4_mul(rz, rz),
                    ),
                    core::arch::wasm32::f32x4_splat(1e-12),
                );
                let inv_l: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_div(one, core::arch::wasm32::f32x4_sqrt(len_sq));
                let ndv_num: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_splat(-sn.dot(raw_ray)),
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(-sn.dot(ray_dx)),
                        lane_idx,
                    ),
                );
                let ndv_raw: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_mul(ndv_num, inv_l);
                let ndv: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                    core::arch::wasm32::f32x4_pmax(ndv_raw, core::arch::wasm32::f32x4_splat(0.02)),
                    one,
                );
                let f_om: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(one, ndv);
                let f_om2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(f_om, f_om);
                let fresnel_t: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                    core::arch::wasm32::f32x4_mul(f_om2, f_om2),
                    f_om,
                );
                let vdl_num: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_splat(-sun_dir.dot(raw_ray)),
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(-sun_dir.dot(ray_dx)),
                        lane_idx,
                    ),
                );
                let vdl: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(vdl_num, inv_l);
                let sh_v: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(run.shadow.as_ptr().add(off).cast());
                let (spec_r, spec_g, spec_b): (
                    core::arch::wasm32::v128,
                    core::arch::wasm32::v128,
                    core::arch::wasm32::v128,
                ) = if tri.n_dot_l > 0.0 {
                    let ndl_v: core::arch::wasm32::v128 =
                        core::arch::wasm32::f32x4_splat(tri.n_dot_l);
                    let ndh_u: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                        core::arch::wasm32::f32x4_add(ndl_v, ndv_raw),
                        zero,
                    );
                    let h_lsq: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                        core::arch::wasm32::f32x4_add(two, core::arch::wasm32::f32x4_mul(two, vdl)),
                        core::arch::wasm32::f32x4_splat(1e-6),
                    );
                    let ndh_sq: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_div(
                        core::arch::wasm32::f32x4_mul(ndh_u, ndh_u),
                        h_lsq,
                    );
                    let ggx_den: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        one,
                        core::arch::wasm32::f32x4_mul(
                            ndh_sq,
                            core::arch::wasm32::f32x4_splat(tri.alpha2 - 1.0),
                        ),
                    );
                    let ggx_term: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(1e-4),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_mul(ggx_den, ggx_den),
                            core::arch::wasm32::f32x4_splat(PI),
                        ),
                    );
                    let vis_den: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(0.08),
                        core::arch::wasm32::f32x4_mul(
                            ndv,
                            core::arch::wasm32::f32x4_splat(tri.n_dot_l.max(0.06)),
                        ),
                    );
                    let spec_num: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(0.25 * tri.alpha2 * tri.n_dot_l),
                        sh_v,
                    );
                    let spec_s: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                        core::arch::wasm32::f32x4_div(
                            spec_num,
                            core::arch::wasm32::f32x4_mul(ggx_term, vis_den),
                        ),
                        core::arch::wasm32::f32x4_splat(4.5),
                    );
                    let fr_r: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(tri.f0.get_x()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(1.0 - tri.f0.get_x()),
                            fresnel_t,
                        ),
                    );
                    let fr_g: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(tri.f0.get_y()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(1.0 - tri.f0.get_y()),
                            fresnel_t,
                        ),
                    );
                    let fr_b: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(tri.f0.get_z()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(1.0 - tri.f0.get_z()),
                            fresnel_t,
                        ),
                    );
                    (
                        core::arch::wasm32::f32x4_mul(
                            fr_r,
                            core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_splat(sun_col.get_x()),
                                spec_s,
                            ),
                        ),
                        core::arch::wasm32::f32x4_mul(
                            fr_g,
                            core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_splat(sun_col.get_y()),
                                spec_s,
                            ),
                        ),
                        core::arch::wasm32::f32x4_mul(
                            fr_b,
                            core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_splat(sun_col.get_z()),
                                spec_s,
                            ),
                        ),
                    )
                } else {
                    (zero, zero, zero)
                };
                let d_v: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(run.depths.as_ptr().add(off).cast());
                let wpy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_splat(frame_context.camera_position.get_y()),
                    core::arch::wasm32::f32x4_mul(ry, d_v),
                );
                let mut sb_r: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(tri.mat_base.get_x());
                let mut sb_g: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(tri.mat_base.get_y());
                let mut sb_b: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(tri.mat_base.get_z());
                let mut em_r: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(tri.mat_emissive.get_x());
                let mut em_g: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(tri.mat_emissive.get_y());
                let mut em_b: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(tri.mat_emissive.get_z());
                let mut s_refl: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(tri.mat_refl);
                if DETAIL == 2 {
                    let m_y: core::arch::wasm32::v128 =
                        core::arch::wasm32::f32x4_gt(wpy, core::arch::wasm32::f32x4_splat(2.4));
                    if core::arch::wasm32::v128_any_true(m_y) {
                        let wpx_sz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                            d_v,
                            core::arch::wasm32::f32x4_splat(frame_context.inv_height * 1.85),
                        );
                        let sy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                            wpy,
                            core::arch::wasm32::f32x4_splat(0.32),
                        );
                        let sy_fl: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_floor(sy);
                        let fy_win: core::arch::wasm32::v128 =
                            core::arch::wasm32::f32x4_sub(sy, sy_fl);
                        let aa_lo: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.02);
                        let aa_hi: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.34);
                        let aa_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                            core::arch::wasm32::f32x4_pmax(
                                core::arch::wasm32::f32x4_mul(
                                    wpx_sz,
                                    core::arch::wasm32::f32x4_splat(0.32),
                                ),
                                aa_lo,
                            ),
                            aa_hi,
                        );
                        let half: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.5);
                        let inv_2aa_v: core::arch::wasm32::v128 =
                            core::arch::wasm32::f32x4_div(half, aa_v);
                        let s_tv0: core::arch::wasm32::v128 =
                            Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_sub(
                                    fy_win,
                                    core::arch::wasm32::f32x4_sub(
                                        core::arch::wasm32::f32x4_splat(0.20),
                                        aa_v,
                                    ),
                                ),
                                inv_2aa_v,
                            ));
                        let s_tv1: core::arch::wasm32::v128 =
                            Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_sub(
                                    fy_win,
                                    core::arch::wasm32::f32x4_sub(
                                        core::arch::wasm32::f32x4_splat(0.82),
                                        aa_v,
                                    ),
                                ),
                                inv_2aa_v,
                            ));
                        let pane_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                            s_tv0,
                            core::arch::wasm32::f32x4_sub(one, s_tv1),
                        );
                        if Self::wasm_hmax_4x(core::arch::wasm32::v128_and(m_y, pane_v)) <= 0.01 {
                            let scale_v: core::arch::wasm32::v128 =
                                core::arch::wasm32::v128_bitselect(
                                    core::arch::wasm32::f32x4_splat(0.84),
                                    one,
                                    m_y,
                                );
                            sb_r = core::arch::wasm32::f32x4_mul(sb_r, scale_v);
                            sb_g = core::arch::wasm32::f32x4_mul(sb_g, scale_v);
                            sb_b = core::arch::wasm32::f32x4_mul(sb_b, scale_v);
                        } else {
                            let u_coord: core::arch::wasm32::v128 = if sn.get_x().abs() > 0.5 {
                                core::arch::wasm32::f32x4_add(
                                    core::arch::wasm32::f32x4_splat(
                                        frame_context.camera_position.get_z(),
                                    ),
                                    core::arch::wasm32::f32x4_mul(rz, d_v),
                                )
                            } else {
                                core::arch::wasm32::f32x4_add(
                                    core::arch::wasm32::f32x4_splat(
                                        frame_context.camera_position.get_x(),
                                    ),
                                    core::arch::wasm32::f32x4_mul(rx, d_v),
                                )
                            };
                            let su: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                                u_coord,
                                core::arch::wasm32::f32x4_splat(0.45),
                            );
                            let su_fl: core::arch::wasm32::v128 =
                                core::arch::wasm32::f32x4_floor(su);
                            let fx_win: core::arch::wasm32::v128 =
                                core::arch::wasm32::f32x4_sub(su, su_fl);
                            let aa_u: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                                core::arch::wasm32::f32x4_pmax(
                                    core::arch::wasm32::f32x4_mul(
                                        wpx_sz,
                                        core::arch::wasm32::f32x4_splat(0.45),
                                    ),
                                    aa_lo,
                                ),
                                aa_hi,
                            );
                            let inv_2aa_u: core::arch::wasm32::v128 =
                                core::arch::wasm32::f32x4_div(half, aa_u);
                            let s_tu0: core::arch::wasm32::v128 =
                                Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_sub(
                                        fx_win,
                                        core::arch::wasm32::f32x4_sub(
                                            core::arch::wasm32::f32x4_splat(0.16),
                                            aa_u,
                                        ),
                                    ),
                                    inv_2aa_u,
                                ));
                            let s_tu1: core::arch::wasm32::v128 =
                                Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_sub(
                                        fx_win,
                                        core::arch::wasm32::f32x4_sub(
                                            core::arch::wasm32::f32x4_splat(0.84),
                                            aa_u,
                                        ),
                                    ),
                                    inv_2aa_u,
                                ));
                            let pane_u: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                                s_tu0,
                                core::arch::wasm32::f32x4_sub(one, s_tu1),
                            );
                            let dist_fade: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                                one,
                                Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_sub(
                                        d_v,
                                        core::arch::wasm32::f32x4_splat(48.0),
                                    ),
                                    core::arch::wasm32::f32x4_splat(1.0 / 77.0),
                                )),
                            );
                            let pane_w: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                                m_y,
                                core::arch::wasm32::f32x4_pmin(
                                    core::arch::wasm32::f32x4_pmax(
                                        core::arch::wasm32::f32x4_mul(
                                            core::arch::wasm32::f32x4_mul(pane_u, pane_v),
                                            dist_fade,
                                        ),
                                        zero,
                                    ),
                                    one,
                                ),
                            );
                            if Self::wasm_hmax_4x(pane_w) <= 0.01 {
                                let scale_v: core::arch::wasm32::v128 =
                                    core::arch::wasm32::v128_bitselect(
                                        core::arch::wasm32::f32x4_splat(0.84),
                                        one,
                                        m_y,
                                    );
                                sb_r = core::arch::wasm32::f32x4_mul(sb_r, scale_v);
                                sb_g = core::arch::wasm32::f32x4_mul(sb_g, scale_v);
                                sb_b = core::arch::wasm32::f32x4_mul(sb_b, scale_v);
                            } else {
                                let mut pw_a: [f32; 4] = [0.0; 4];
                                let mut cx_a: [i32; 4] = [0; 4];
                                let mut cy_a: [i32; 4] = [0; 4];
                                let my_mask: u32 = core::arch::wasm32::i32x4_bitmask(m_y) as u32;
                                core::arch::wasm32::v128_store(pw_a.as_mut_ptr().cast(), pane_w);
                                core::arch::wasm32::v128_store(
                                    cx_a.as_mut_ptr().cast(),
                                    core::arch::wasm32::i32x4_trunc_sat_f32x4(su_fl),
                                );
                                core::arch::wasm32::v128_store(
                                    cy_a.as_mut_ptr().cast(),
                                    core::arch::wasm32::i32x4_trunc_sat_f32x4(sy_fl),
                                );
                                let mut bs_a: [f32; 4] = [0.0; 4];
                                let mut er_a: [f32; 4] = [0.0; 4];
                                let mut eg_a: [f32; 4] = [0.0; 4];
                                let mut eb_a: [f32; 4] = [0.0; 4];
                                let mut ra_a: [f32; 4] = [0.0; 4];
                                for lane in 0..4 {
                                    if (my_mask & (1_u32 << lane)) == 0 {
                                        bs_a[lane] = 1.0;
                                        continue;
                                    }
                                    let pw: f32 = pw_a[lane];
                                    if pw > 0.01 {
                                        let h_bits: u32 = ((cx_a[lane].wrapping_mul(73_856_093))
                                            ^ (cy_a[lane].wrapping_mul(19_349_663)))
                                            as u32;
                                        let bucket: u32 = h_bits % 11;
                                        if bucket == 0 {
                                            bs_a[lane] = 0.16_f32.mul_add(pw, 0.84);
                                            er_a[lane] = 1.15 * pw;
                                            eg_a[lane] = 0.92 * pw;
                                            eb_a[lane] = 0.48 * pw;
                                        } else if bucket == 1 {
                                            bs_a[lane] = 0.16_f32.mul_add(pw, 0.84);
                                            er_a[lane] = 0.32 * pw;
                                            eg_a[lane] = 0.85 * pw;
                                            eb_a[lane] = 1.25 * pw;
                                        } else {
                                            bs_a[lane] = (-0.22_f32).mul_add(pw, 0.84);
                                            ra_a[lane] = 0.22 * pw;
                                        }
                                    } else {
                                        bs_a[lane] = 0.84;
                                    }
                                }
                                let bs_v: core::arch::wasm32::v128 =
                                    core::arch::wasm32::v128_load(bs_a.as_ptr().cast());
                                sb_r = core::arch::wasm32::f32x4_mul(sb_r, bs_v);
                                sb_g = core::arch::wasm32::f32x4_mul(sb_g, bs_v);
                                sb_b = core::arch::wasm32::f32x4_mul(sb_b, bs_v);
                                em_r = core::arch::wasm32::f32x4_add(
                                    em_r,
                                    core::arch::wasm32::v128_load(er_a.as_ptr().cast()),
                                );
                                em_g = core::arch::wasm32::f32x4_add(
                                    em_g,
                                    core::arch::wasm32::v128_load(eg_a.as_ptr().cast()),
                                );
                                em_b = core::arch::wasm32::f32x4_add(
                                    em_b,
                                    core::arch::wasm32::v128_load(eb_a.as_ptr().cast()),
                                );
                                s_refl = core::arch::wasm32::f32x4_pmin(
                                    core::arch::wasm32::f32x4_add(
                                        s_refl,
                                        core::arch::wasm32::v128_load(ra_a.as_ptr().cast()),
                                    ),
                                    core::arch::wasm32::f32x4_splat(0.95),
                                );
                            }
                        }
                    }
                } else if DETAIL == 1 {
                    let m_r: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_lt(
                        core::arch::wasm32::f32x4_abs(wpy),
                        core::arch::wasm32::f32x4_splat(0.15),
                    );
                    if core::arch::wasm32::v128_any_true(m_r) {
                        let wpx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_splat(frame_context.camera_position.get_x()),
                            core::arch::wasm32::f32x4_mul(rx, d_v),
                        );
                        let wpz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_splat(frame_context.camera_position.get_z()),
                            core::arch::wasm32::f32x4_mul(rz, d_v),
                        );
                        let abs_x: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_abs(wpx);
                        let edge_aa: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                            core::arch::wasm32::f32x4_pmax(
                                core::arch::wasm32::f32x4_mul(
                                    d_v,
                                    core::arch::wasm32::f32x4_splat(
                                        frame_context.inv_height * 1.85 * 1.4,
                                    ),
                                ),
                                core::arch::wasm32::f32x4_splat(0.05),
                            ),
                            core::arch::wasm32::f32x4_splat(0.42),
                        );
                        let inv_2edge: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_div(
                            core::arch::wasm32::f32x4_splat(0.5),
                            edge_aa,
                        );
                        let curb_w: core::arch::wasm32::v128 =
                            Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_sub(
                                    abs_x,
                                    core::arch::wasm32::f32x4_sub(
                                        core::arch::wasm32::f32x4_splat(9.9),
                                        edge_aa,
                                    ),
                                ),
                                inv_2edge,
                            ));
                        let walk_w: core::arch::wasm32::v128 =
                            Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_sub(
                                    abs_x,
                                    core::arch::wasm32::f32x4_sub(
                                        core::arch::wasm32::f32x4_splat(10.6),
                                        edge_aa,
                                    ),
                                ),
                                inv_2edge,
                            ));
                        let micro_fade: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                            one,
                            Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_sub(
                                    d_v,
                                    core::arch::wasm32::f32x4_splat(18.0),
                                ),
                                core::arch::wasm32::f32x4_splat(1.0 / 40.0),
                            )),
                        );
                        let k31: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(3.1);
                        let ix: core::arch::wasm32::v128 =
                            core::arch::wasm32::i32x4_trunc_sat_f32x4(
                                core::arch::wasm32::f32x4_floor(core::arch::wasm32::f32x4_mul(
                                    wpx, k31,
                                )),
                            );
                        let iz: core::arch::wasm32::v128 =
                            core::arch::wasm32::i32x4_trunc_sat_f32x4(
                                core::arch::wasm32::f32x4_floor(core::arch::wasm32::f32x4_mul(
                                    wpz, k31,
                                )),
                            );
                        let micro: core::arch::wasm32::v128 =
                            core::arch::wasm32::f32x4_convert_i32x4(core::arch::wasm32::v128_and(
                                core::arch::wasm32::v128_xor(ix, iz),
                                core::arch::wasm32::i32x4_splat(3),
                            ));
                        let om_curb: core::arch::wasm32::v128 =
                            core::arch::wasm32::f32x4_sub(one, curb_w);
                        let om_walk: core::arch::wasm32::v128 =
                            core::arch::wasm32::f32x4_sub(one, walk_w);
                        let two_f: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(2.0);
                        let u1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_mul(
                                wpx,
                                core::arch::wasm32::f32x4_splat(0.14),
                            ),
                            core::arch::wasm32::f32x4_mul(
                                wpz,
                                core::arch::wasm32::f32x4_splat(0.09),
                            ),
                        );
                        let v1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_mul(
                                wpx,
                                core::arch::wasm32::f32x4_splat(-0.07),
                            ),
                            core::arch::wasm32::f32x4_mul(
                                wpz,
                                core::arch::wasm32::f32x4_splat(0.13),
                            ),
                        );
                        let u2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_mul(
                                wpx,
                                core::arch::wasm32::f32x4_splat(0.27),
                            ),
                            core::arch::wasm32::f32x4_mul(
                                wpz,
                                core::arch::wasm32::f32x4_splat(-0.19),
                            ),
                        );
                        let f1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                            one,
                            core::arch::wasm32::f32x4_abs(core::arch::wasm32::f32x4_sub(
                                core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_sub(
                                        u1,
                                        core::arch::wasm32::f32x4_floor(u1),
                                    ),
                                    two_f,
                                ),
                                one,
                            )),
                        );
                        let f2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                            one,
                            core::arch::wasm32::f32x4_abs(core::arch::wasm32::f32x4_sub(
                                core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_sub(
                                        v1,
                                        core::arch::wasm32::f32x4_floor(v1),
                                    ),
                                    two_f,
                                ),
                                one,
                            )),
                        );
                        let f3: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                            one,
                            core::arch::wasm32::f32x4_abs(core::arch::wasm32::f32x4_sub(
                                core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_sub(
                                        u2,
                                        core::arch::wasm32::f32x4_floor(u2),
                                    ),
                                    two_f,
                                ),
                                one,
                            )),
                        );
                        let puddle_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_mul(f1, f2),
                                core::arch::wasm32::f32x4_splat(0.78),
                            ),
                            core::arch::wasm32::f32x4_mul(
                                f3,
                                core::arch::wasm32::f32x4_splat(0.34),
                            ),
                        );
                        let puddle_fade: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                            one,
                            Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                core::arch::wasm32::f32x4_sub(
                                    d_v,
                                    core::arch::wasm32::f32x4_splat(40.0),
                                ),
                                core::arch::wasm32::f32x4_splat(1.0 / 60.0),
                            )),
                        );
                        let puddle: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_mul(
                                Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_sub(
                                        puddle_raw,
                                        core::arch::wasm32::f32x4_splat(0.66),
                                    ),
                                    core::arch::wasm32::f32x4_splat(6.0),
                                )),
                                om_curb,
                            ),
                            puddle_fade,
                        );
                        let shoulder_dist: core::arch::wasm32::v128 =
                            core::arch::wasm32::f32x4_abs(core::arch::wasm32::f32x4_sub(
                                abs_x,
                                core::arch::wasm32::f32x4_splat(8.95),
                            ));
                        let shoulder_w: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_sub(
                                one,
                                Self::wasm_smoothstep_4x(core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_sub(
                                        shoulder_dist,
                                        core::arch::wasm32::f32x4_splat(0.10),
                                    ),
                                    inv_2edge,
                                )),
                            ),
                            om_curb,
                        );
                        let dry_mask: core::arch::wasm32::v128 =
                            core::arch::wasm32::f32x4_sub(one, puddle);
                        let wet_albedo: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                            one,
                            core::arch::wasm32::f32x4_mul(
                                puddle,
                                core::arch::wasm32::f32x4_splat(0.10),
                            ),
                        );
                        let r_scale: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_add(
                                one,
                                core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_add(
                                        core::arch::wasm32::f32x4_splat(-0.045),
                                        core::arch::wasm32::f32x4_mul(
                                            micro,
                                            core::arch::wasm32::f32x4_splat(0.03),
                                        ),
                                    ),
                                    core::arch::wasm32::f32x4_mul(micro_fade, dry_mask),
                                ),
                            ),
                            wet_albedo,
                        );
                        let road_r: core::arch::wasm32::v128 = Self::wasm_lerp_4x(
                            core::arch::wasm32::f32x4_mul(sb_r, r_scale),
                            core::arch::wasm32::f32x4_splat(0.78),
                            shoulder_w,
                        );
                        let road_g: core::arch::wasm32::v128 = Self::wasm_lerp_4x(
                            core::arch::wasm32::f32x4_mul(sb_g, r_scale),
                            core::arch::wasm32::f32x4_splat(0.80),
                            shoulder_w,
                        );
                        let road_b: core::arch::wasm32::v128 = Self::wasm_lerp_4x(
                            core::arch::wasm32::f32x4_mul(sb_b, r_scale),
                            core::arch::wasm32::f32x4_splat(0.84),
                            shoulder_w,
                        );
                        let nr: core::arch::wasm32::v128 = Self::wasm_lerp_4x(
                            Self::wasm_lerp_4x(
                                road_r,
                                core::arch::wasm32::f32x4_splat(0.55),
                                curb_w,
                            ),
                            core::arch::wasm32::f32x4_splat(0.26),
                            walk_w,
                        );
                        let ng: core::arch::wasm32::v128 = Self::wasm_lerp_4x(
                            Self::wasm_lerp_4x(
                                road_g,
                                core::arch::wasm32::f32x4_splat(0.57),
                                curb_w,
                            ),
                            core::arch::wasm32::f32x4_splat(0.28),
                            walk_w,
                        );
                        let nb: core::arch::wasm32::v128 = Self::wasm_lerp_4x(
                            Self::wasm_lerp_4x(
                                road_b,
                                core::arch::wasm32::f32x4_splat(0.60),
                                curb_w,
                            ),
                            core::arch::wasm32::f32x4_splat(0.32),
                            walk_w,
                        );
                        let road_refl: core::arch::wasm32::v128 = Self::wasm_lerp_4x(
                            core::arch::wasm32::f32x4_mul(
                                s_refl,
                                core::arch::wasm32::f32x4_splat(0.82),
                            ),
                            core::arch::wasm32::f32x4_splat(0.72),
                            puddle,
                        );
                        let n_refl: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_add(
                                core::arch::wasm32::f32x4_mul(road_refl, om_curb),
                                core::arch::wasm32::f32x4_mul(
                                    core::arch::wasm32::f32x4_mul(curb_w, om_walk),
                                    core::arch::wasm32::f32x4_splat(0.18),
                                ),
                            ),
                            core::arch::wasm32::f32x4_mul(
                                walk_w,
                                core::arch::wasm32::f32x4_splat(0.12),
                            ),
                        );
                        sb_r = core::arch::wasm32::v128_bitselect(nr, sb_r, m_r);
                        sb_g = core::arch::wasm32::v128_bitselect(ng, sb_g, m_r);
                        sb_b = core::arch::wasm32::v128_bitselect(nb, sb_b, m_r);
                        s_refl = core::arch::wasm32::v128_bitselect(n_refl, s_refl, m_r);
                    }
                }
                let kd_scale: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(tri.diffuse_scale),
                        core::arch::wasm32::f32x4_sub(
                            one,
                            core::arch::wasm32::f32x4_mul(
                                fresnel_t,
                                core::arch::wasm32::f32x4_splat(0.55),
                            ),
                        ),
                    ),
                    core::arch::wasm32::f32x4_splat(0.08),
                );
                let dir_s: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(tri.n_dot_l),
                        sh_v,
                    ),
                    kd_scale,
                );
                let ao_s: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                    core::arch::wasm32::v128_load(run.ao.as_ptr().add(off).cast()),
                    core::arch::wasm32::f32x4_splat(0.44),
                );
                let lit_r: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::v128_load(run.gi_r.as_ptr().add(off).cast()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(tri.ambient_sky.get_x()),
                            ao_s,
                        ),
                    ),
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(sun_col.get_x()),
                        dir_s,
                    ),
                );
                let lit_g: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::v128_load(run.gi_g.as_ptr().add(off).cast()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(tri.ambient_sky.get_y()),
                            ao_s,
                        ),
                    ),
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(sun_col.get_y()),
                        dir_s,
                    ),
                );
                let lit_b: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::v128_load(run.gi_b.as_ptr().add(off).cast()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(tri.ambient_sky.get_z()),
                            ao_s,
                        ),
                    ),
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_splat(sun_col.get_z()),
                        dir_s,
                    ),
                );
                let mut rad_r: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        spec_r,
                        core::arch::wasm32::f32x4_mul(sb_r, lit_r),
                    ),
                    em_r,
                );
                let mut rad_g: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        spec_g,
                        core::arch::wasm32::f32x4_mul(sb_g, lit_g),
                    ),
                    em_g,
                );
                let mut rad_b: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        spec_b,
                        core::arch::wasm32::f32x4_mul(sb_b, lit_b),
                    ),
                    em_b,
                );
                if tri.do_refl {
                    let refl_f: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                        core::arch::wasm32::f32x4_pmax(
                            core::arch::wasm32::f32x4_add(
                                core::arch::wasm32::f32x4_splat(0.18 + tri.metallic * 0.25),
                                core::arch::wasm32::f32x4_mul(
                                    fresnel_t,
                                    core::arch::wasm32::f32x4_splat(0.82),
                                ),
                            ),
                            core::arch::wasm32::f32x4_splat(0.18),
                        ),
                        core::arch::wasm32::f32x4_splat(0.95),
                    );
                    let refl_b: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                        core::arch::wasm32::f32x4_pmax(
                            core::arch::wasm32::f32x4_mul(s_refl, refl_f),
                            zero,
                        ),
                        core::arch::wasm32::f32x4_splat(0.82),
                    );
                    let rr_v: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_load(run.refl_r.as_ptr().add(off).cast());
                    let rg_v: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_load(run.refl_g.as_ptr().add(off).cast());
                    let rb_v: core::arch::wasm32::v128 =
                        core::arch::wasm32::v128_load(run.refl_b.as_ptr().add(off).cast());
                    rad_r = Self::wasm_lerp_4x(rad_r, rr_v, refl_b);
                    rad_g = Self::wasm_lerp_4x(rad_g, rg_v, refl_b);
                    rad_b = Self::wasm_lerp_4x(rad_b, rb_v, refl_b);
                }
                if frame_context.fog_on {
                    let pos_y: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(wpy, zero);
                    let h_att: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                        core::arch::wasm32::f32x4_div(
                            one,
                            core::arch::wasm32::f32x4_add(
                                one,
                                core::arch::wasm32::f32x4_mul(
                                    pos_y,
                                    core::arch::wasm32::f32x4_splat(0.045),
                                ),
                            ),
                        ),
                        core::arch::wasm32::f32x4_splat(0.32),
                    );
                    let fd: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_mul(
                            d_v,
                            core::arch::wasm32::f32x4_splat(frame_context.inv_fog_distance),
                        ),
                        h_att,
                    );
                    let fog_t: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                        core::arch::wasm32::f32x4_pmax(
                            core::arch::wasm32::f32x4_div(
                                fd,
                                core::arch::wasm32::f32x4_add(one, fd),
                            ),
                            zero,
                        ),
                        core::arch::wasm32::f32x4_splat(0.85),
                    );
                    let sun_align: core::arch::wasm32::v128 =
                        core::arch::wasm32::f32x4_pmax(core::arch::wasm32::f32x4_neg(vdl), zero);
                    let sa2: core::arch::wasm32::v128 =
                        core::arch::wasm32::f32x4_mul(sun_align, sun_align);
                    let shaft55: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_mul(sa2, sa2),
                            fog_t,
                        ),
                        core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_splat(0.35 * 0.55),
                            core::arch::wasm32::f32x4_mul(
                                sh_v,
                                core::arch::wasm32::f32x4_splat(0.65 * 0.55),
                            ),
                        ),
                    );
                    let fog_r: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(sky_horizon.get_x()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(sun_col.get_x()),
                            shaft55,
                        ),
                    );
                    let fog_g: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(sky_horizon.get_y()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(sun_col.get_y()),
                            shaft55,
                        ),
                    );
                    let fog_b: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(sky_horizon.get_z()),
                        core::arch::wasm32::f32x4_mul(
                            core::arch::wasm32::f32x4_splat(sun_col.get_z()),
                            shaft55,
                        ),
                    );
                    rad_r = Self::wasm_lerp_4x(rad_r, fog_r, fog_t);
                    rad_g = Self::wasm_lerp_4x(rad_g, fog_g, fog_t);
                    rad_b = Self::wasm_lerp_4x(rad_b, fog_b, fog_t);
                }
                let exp_s: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_splat(frame_context.exposure_scale);
                core::arch::wasm32::v128_store(
                    exp_r_arr.as_mut_ptr().cast(),
                    core::arch::wasm32::f32x4_mul(rad_r, exp_s),
                );
                core::arch::wasm32::v128_store(
                    exp_g_arr.as_mut_ptr().cast(),
                    core::arch::wasm32::f32x4_mul(rad_g, exp_s),
                );
                core::arch::wasm32::v128_store(
                    exp_b_arr.as_mut_ptr().cast(),
                    core::arch::wasm32::f32x4_mul(rad_b, exp_s),
                );
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let rx: [f32; 4] = [
                raw_ray.get_x(),
                raw_ray.get_x() + ray_dx.get_x(),
                raw_ray.get_x() + ray_dx.get_x() * 2.0,
                raw_ray.get_x() + ray_dx.get_x() * 3.0,
            ];
            let ry: [f32; 4] = [
                raw_ray.get_y(),
                raw_ray.get_y() + ray_dx.get_y(),
                raw_ray.get_y() + ray_dx.get_y() * 2.0,
                raw_ray.get_y() + ray_dx.get_y() * 3.0,
            ];
            let rz: [f32; 4] = [
                raw_ray.get_z(),
                raw_ray.get_z() + ray_dx.get_z(),
                raw_ray.get_z() + ray_dx.get_z() * 2.0,
                raw_ray.get_z() + ray_dx.get_z() * 3.0,
            ];
            let len_sq: [f32; 4] = [
                rx[0].mul_add(rx[0], ry[0].mul_add(ry[0], rz[0] * rz[0])),
                rx[1].mul_add(rx[1], ry[1].mul_add(ry[1], rz[1] * rz[1])),
                rx[2].mul_add(rx[2], ry[2].mul_add(ry[2], rz[2] * rz[2])),
                rx[3].mul_add(rx[3], ry[3].mul_add(ry[3], rz[3] * rz[3])),
            ];
            let inv_len: [f32; 4] = Self::rsqrt_4x(len_sq);
            let cpx: f32 = frame_context.camera_position.get_x();
            let cpy: f32 = frame_context.camera_position.get_y();
            let cpz: f32 = frame_context.camera_position.get_z();
            let facade_u_is_z: bool = sn.get_x().abs() > 0.5;
            for lane in 0..4 {
                let s_i: usize = off + lane;
                let inv_l: f32 = inv_len[lane];
                let vtx: f32 = -rx[lane] * inv_l;
                let vty: f32 = -ry[lane] * inv_l;
                let vtz: f32 = -rz[lane] * inv_l;
                let ndv_raw: f32 = sn
                    .get_x()
                    .mul_add(vtx, sn.get_y().mul_add(vty, sn.get_z() * vtz));
                let ndv: f32 = ndv_raw.clamp(0.02, 1.0);
                let f_om: f32 = 1.0 - ndv;
                let f_om2: f32 = f_om * f_om;
                let fresnel_t: f32 = f_om2 * f_om2 * f_om;
                let vdl: f32 = sun_dir
                    .get_x()
                    .mul_add(vtx, sun_dir.get_y().mul_add(vty, sun_dir.get_z() * vtz));
                let spec_col: Vec3 = if tri.n_dot_l > 0.0 {
                    let ndh_unnorm: f32 = (tri.n_dot_l + ndv_raw).max(0.0);
                    let h_len_sq: f32 = 2.0_f32.mul_add(vdl, 2.0).max(1e-6);
                    let ndh_sq: f32 = (ndh_unnorm * ndh_unnorm) / h_len_sq;
                    let ggx_denom: f32 = ndh_sq.mul_add(tri.alpha2 - 1.0, 1.0);
                    let spec_num: f32 = (0.25 * tri.alpha2 * tri.n_dot_l) * run.shadow[s_i];
                    let ggx_term: f32 = (ggx_denom * ggx_denom).mul_add(PI, 1e-4);
                    let vis_den: f32 = ndv.mul_add(tri.n_dot_l.max(0.06), 0.08);
                    let spec_s: f32 = (spec_num / (ggx_term * vis_den)).min(4.5);
                    let fresnel_rgb: Vec3 =
                        tri.f0.add(Vec3::splat(1.0).sub(tri.f0).scale(fresnel_t));
                    fresnel_rgb.mul(sun_col.scale(spec_s))
                } else {
                    Vec3::zero()
                };
                let depth: f32 = run.depths[s_i];
                let wpx: f32 = rx[lane].mul_add(depth, cpx);
                let wpy: f32 = ry[lane].mul_add(depth, cpy);
                let wpz: f32 = rz[lane].mul_add(depth, cpz);
                let mut surf_base: Vec3 = tri.mat_base;
                let mut surf_emissive: Vec3 = tri.mat_emissive;
                let mut surf_refl: f32 = tri.mat_refl;
                if DETAIL == 2 && wpy > 2.4 {
                    let world_px_size: f32 = depth * frame_context.inv_height * 1.85;
                    let u_coord: f32 = if facade_u_is_z { wpz } else { wpx };
                    let su: f32 = u_coord * 0.45;
                    let su_fl: f32 = su.floor();
                    let fx_win: f32 = su - su_fl;
                    let sy: f32 = wpy * 0.32;
                    let sy_fl: f32 = sy.floor();
                    let fy_win: f32 = sy - sy_fl;
                    let aa_u: f32 = (world_px_size * 0.45).clamp(0.02, 0.34);
                    let aa_v: f32 = (world_px_size * 0.32).clamp(0.02, 0.34);
                    let inv_2aa_u: f32 = 0.5 / aa_u;
                    let inv_2aa_v: f32 = 0.5 / aa_v;
                    let tu0: f32 = ((fx_win - (0.16 - aa_u)) * inv_2aa_u).clamp(0.0, 1.0);
                    let tu1: f32 = ((fx_win - (0.84 - aa_u)) * inv_2aa_u).clamp(0.0, 1.0);
                    let tv0: f32 = ((fy_win - (0.20 - aa_v)) * inv_2aa_v).clamp(0.0, 1.0);
                    let tv1: f32 = ((fy_win - (0.82 - aa_v)) * inv_2aa_v).clamp(0.0, 1.0);
                    let pane_u: f32 =
                        (tu0 * tu0 * (3.0 - 2.0 * tu0)) * (1.0 - (tu1 * tu1 * (3.0 - 2.0 * tu1)));
                    let pane_v: f32 =
                        (tv0 * tv0 * (3.0 - 2.0 * tv0)) * (1.0 - (tv1 * tv1 * (3.0 - 2.0 * tv1)));
                    let td: f32 = ((depth - 48.0) * (1.0 / 77.0)).clamp(0.0, 1.0);
                    let dist_fade: f32 = 1.0 - (td * td * (3.0 - 2.0 * td));
                    let pane_w: f32 = (pane_u * pane_v * dist_fade).clamp(0.0, 1.0);
                    let wall_base: Vec3 = surf_base.scale(0.84);
                    if pane_w > 0.01 {
                        let cell_x: i32 = su_fl as i32;
                        let cell_y: i32 = sy_fl as i32;
                        let h_bits: u32 = ((cell_x.wrapping_mul(73_856_093))
                            ^ (cell_y.wrapping_mul(19_349_663)))
                            as u32;
                        let lit_bucket: u32 = h_bits % 11;
                        if lit_bucket == 0 {
                            surf_base = wall_base.lerp(surf_base, pane_w);
                            surf_emissive =
                                surf_emissive.add(Vec3::new(1.15, 0.92, 0.48).scale(pane_w));
                        } else if lit_bucket == 1 {
                            surf_base = wall_base.lerp(surf_base, pane_w);
                            surf_emissive =
                                surf_emissive.add(Vec3::new(0.32, 0.85, 1.25).scale(pane_w));
                        } else {
                            surf_base = wall_base.lerp(surf_base.scale(0.62), pane_w);
                            surf_refl = (surf_refl + 0.22 * pane_w).min(0.95);
                        }
                    } else {
                        surf_base = wall_base;
                    }
                } else if DETAIL == 1 && wpy.abs() < 0.15 {
                    let world_px_size: f32 = depth * frame_context.inv_height * 1.85;
                    let abs_x: f32 = wpx.abs();
                    let edge_aa: f32 = (world_px_size * 1.4).clamp(0.05, 0.42);
                    let inv_2edge: f32 = 0.5 / edge_aa;
                    let tc: f32 = ((abs_x - (9.9 - edge_aa)) * inv_2edge).clamp(0.0, 1.0);
                    let tw_v: f32 = ((abs_x - (10.6 - edge_aa)) * inv_2edge).clamp(0.0, 1.0);
                    let tm: f32 = ((depth - 18.0) * (1.0 / 40.0)).clamp(0.0, 1.0);
                    let curb_w: f32 = tc * tc * (3.0 - 2.0 * tc);
                    let walk_w: f32 = tw_v * tw_v * (3.0 - 2.0 * tw_v);
                    let micro_fade: f32 = 1.0 - (tm * tm * (3.0 - 2.0 * tm));
                    let om_curb: f32 = 1.0 - curb_w;
                    let u1: f32 = wpx.mul_add(0.14, wpz * 0.09);
                    let v1: f32 = wpx.mul_add(-0.07, wpz * 0.13);
                    let u2: f32 = wpx.mul_add(0.27, wpz * -0.19);
                    let f1: f32 = 1.0 - ((u1 - u1.floor()) * 2.0 - 1.0).abs();
                    let f2: f32 = 1.0 - ((v1 - v1.floor()) * 2.0 - 1.0).abs();
                    let f3: f32 = 1.0 - ((u2 - u2.floor()) * 2.0 - 1.0).abs();
                    let puddle_raw: f32 = (f1 * f2).mul_add(0.78, f3 * 0.34);
                    let tp_fade: f32 = ((depth - 40.0) * (1.0 / 60.0)).clamp(0.0, 1.0);
                    let puddle_fade: f32 = 1.0 - tp_fade * tp_fade * (3.0 - 2.0 * tp_fade);
                    let tp: f32 = ((puddle_raw - 0.66) * 6.0).clamp(0.0, 1.0);
                    let puddle: f32 = tp * tp * (3.0 - 2.0 * tp) * om_curb * puddle_fade;
                    let ts: f32 = (((abs_x - 8.95).abs() - 0.10) * inv_2edge).clamp(0.0, 1.0);
                    let shoulder_w: f32 = (1.0 - ts * ts * (3.0 - 2.0 * ts)) * om_curb;
                    let micro: f32 =
                        (((wpx * 3.1).floor() as i32 ^ (wpz * 3.1).floor() as i32) & 3) as f32;
                    let wet_scale: f32 = (1.0
                        + (micro * 0.03 - 0.045) * micro_fade * (1.0 - puddle))
                        * (1.0 - 0.10 * puddle);
                    let road_col: Vec3 = surf_base
                        .scale(wet_scale)
                        .lerp(Vec3::new(0.78, 0.80, 0.84), shoulder_w);
                    let curb_col: Vec3 = Vec3::new(0.55, 0.57, 0.60);
                    let walk_col: Vec3 = Vec3::new(0.26, 0.28, 0.32);
                    surf_base = road_col.lerp(curb_col, curb_w).lerp(walk_col, walk_w);
                    let road_refl: f32 = (surf_refl * 0.82) + (0.72 - surf_refl * 0.82) * puddle;
                    surf_refl =
                        road_refl * om_curb + 0.18 * curb_w * (1.0 - walk_w) + 0.12 * walk_w;
                }
                let kd_scale: f32 = (tri.diffuse_scale * (1.0 - fresnel_t * 0.55)).max(0.08);
                let direct: Vec3 = sun_col.scale(tri.n_dot_l * run.shadow[s_i] * kd_scale);
                let indirect: Vec3 = tri.ambient_sky.scale(0.44 * run.ao[s_i]).add(Vec3::new(
                    run.gi_r[s_i],
                    run.gi_g[s_i],
                    run.gi_b[s_i],
                ));
                let mut radiance: Vec3 = surf_base
                    .mul(direct.add(indirect))
                    .add(spec_col)
                    .add(surf_emissive);
                if tri.do_refl {
                    let refl_fresnel: f32 =
                        (0.18 + 0.82 * fresnel_t + tri.metallic * 0.25).clamp(0.18, 0.95);
                    let refl_blend: f32 = (surf_refl * refl_fresnel).clamp(0.0, 0.82);
                    radiance = radiance.lerp(
                        Vec3::new(run.refl_r[s_i], run.refl_g[s_i], run.refl_b[s_i]),
                        refl_blend,
                    );
                }
                if frame_context.fog_on {
                    let height_atten: f32 = if wpy > 0.0 {
                        (1.0 / (1.0 + wpy * 0.045)).max(0.32)
                    } else {
                        1.0
                    };
                    let fd: f32 = depth * frame_context.inv_fog_distance * height_atten;
                    let fog_t: f32 = (fd / (1.0 + fd)).clamp(0.0, 0.85);
                    let sun_align: f32 = (-vdl).max(0.0);
                    let sa2: f32 = sun_align * sun_align;
                    let shaft: f32 = sa2 * sa2 * fog_t * (0.35 + 0.65 * run.shadow[s_i]);
                    let fog_col: Vec3 = sky_horizon.add(sun_col.scale(shaft * 0.55));
                    radiance = radiance.lerp(fog_col, fog_t);
                }
                let exposed: Vec3 = radiance.scale(frame_context.exposure_scale);
                exp_r_arr[lane] = exposed.get_x();
                exp_g_arr[lane] = exposed.get_y();
                exp_b_arr[lane] = exposed.get_z();
            }
        }
        let (rgba_4, luma_4): ([[u8; 4]; 4], [u8; 4]) =
            Vec3::aces_rgba8_luma_4x(exp_r_arr, exp_g_arr, exp_b_arr);
        c_dst[0..4].copy_from_slice(&rgba_4[0]);
        c_dst[4..8].copy_from_slice(&rgba_4[1]);
        c_dst[8..12].copy_from_slice(&rgba_4[2]);
        c_dst[12..16].copy_from_slice(&rgba_4[3]);
        l_dst[0..4].copy_from_slice(&luma_4);
        if let Some((b_lane, b_cell)) = bloom_slot {
            let er: f32 = (exp_r_arr[b_lane] - 1.05).max(0.0);
            let eg: f32 = (exp_g_arr[b_lane] - 1.05).max(0.0);
            let eb: f32 = (exp_b_arr[b_lane] - 1.05).max(0.0);
            *b_cell = [er, eg, eb, 0.0];
            let rg_pos: bool = er > 0.0 || eg > 0.0;
            rg_pos || eb > 0.0
        } else {
            false
        }
    }

    /// Loops `shade_span_4x_specialized<DETAIL>` across up to 32 pixels of one triangle run with zero probe register pressure.
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Per-frame shading context.
    /// - `&GShadeTri` - Precomputed triangle PBR record.
    /// - `(usize, usize, Vec3, Vec3)` - `(px_start, count, start_raw_ray, ray_dx)`.
    /// - `&RunScratch32` - Pre-upsampled 32-pixel L1 probe & depth arrays.
    /// - `&mut RunRowOut<'_>` - Writable scanline color, luma, and bloom outputs.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any pixel in the chunk emitted non-zero HDR bloom.
    #[inline(always)]
    fn shade_run_32_loop<const DETAIL: u8>(
        frame_context: &DeferredFrameContext,
        tri: &GShadeTri,
        span: (usize, usize, Vec3, Vec3),
        run: &RunScratch32,
        out: &mut RunRowOut<'_>,
    ) -> bool {
        let (px_start, count, mut raw_ray, ray_dx): (usize, usize, Vec3, Vec3) = span;
        let write_bloom_row: bool = out.write_bloom;
        let bloom_row_off: usize = out.bloom_off;
        let ray_dx_4: Vec3 = ray_dx.scale(4.0);
        let b_lane: usize = (4 - (px_start & 3)) & 3;
        let mut any_bloom: bool = false;
        let mut off: usize = 0;
        while off < count {
            let cur_px: usize = px_start + off;
            let base_c: usize = cur_px * 4;
            let bloom_slot: Option<(usize, &mut [f32; 4])> = if write_bloom_row {
                let bidx: usize = bloom_row_off + ((cur_px + b_lane) >> 2);
                if bidx < out.bloom_band.len() {
                    Some((b_lane, &mut out.bloom_band[bidx]))
                } else {
                    None
                }
            } else {
                None
            };
            if Self::shade_span_4x_specialized::<DETAIL>(
                frame_context,
                tri,
                (raw_ray, ray_dx),
                (run, off),
                SpanShadeOut {
                    rgba: &mut out.color[base_c..(base_c + 16)],
                    luma: &mut out.luma[cur_px..(cur_px + 4)],
                    bloom: bloom_slot,
                },
            ) {
                any_bloom = true;
            }
            raw_ray = raw_ray.add(ray_dx_4);
            off += 4;
        }
        any_bloom
    }

    /// Outlined zero-spill leaf kernel for plain PBR triangles (`DETAIL = 0`).
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Per-frame shading context.
    /// - `&GShadeTri` - Triangle PBR record.
    /// - `(usize, usize, Vec3, Vec3)` - `(px_start, count, start_raw_ray, ray_dx)`.
    /// - `&RunScratch32` - L1-hot run scratch.
    /// - `&mut RunRowOut<'_>` - Writable scanline output slices.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when bloom radiance was emitted.
    #[inline(never)]
    fn shade_run_plain_32(
        frame_context: &DeferredFrameContext,
        tri: &GShadeTri,
        span: (usize, usize, Vec3, Vec3),
        run: &RunScratch32,
        out: &mut RunRowOut<'_>,
    ) -> bool {
        Self::shade_run_32_loop::<0>(frame_context, tri, span, run, out)
    }

    /// Outlined zero-spill leaf kernel for procedural asphalt road triangles (`DETAIL = 1`).
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Per-frame shading context.
    /// - `&GShadeTri` - Triangle PBR record.
    /// - `(usize, usize, Vec3, Vec3)` - `(px_start, count, start_raw_ray, ray_dx)`.
    /// - `&RunScratch32` - L1-hot run scratch.
    /// - `&mut RunRowOut<'_>` - Writable scanline output slices.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when bloom radiance was emitted.
    #[inline(never)]
    fn shade_run_road_32(
        frame_context: &DeferredFrameContext,
        tri: &GShadeTri,
        span: (usize, usize, Vec3, Vec3),
        run: &RunScratch32,
        out: &mut RunRowOut<'_>,
    ) -> bool {
        Self::shade_run_32_loop::<1>(frame_context, tri, span, run, out)
    }

    /// Outlined zero-spill leaf kernel for procedural architectural facade triangles (`DETAIL = 2`).
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Per-frame shading context.
    /// - `&GShadeTri` - Triangle PBR record.
    /// - `(usize, usize, Vec3, Vec3)` - `(px_start, count, start_raw_ray, ray_dx)`.
    /// - `&RunScratch32` - L1-hot run scratch.
    /// - `&mut RunRowOut<'_>` - Writable scanline output slices.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when bloom radiance was emitted.
    #[inline(never)]
    fn shade_run_facade_32(
        frame_context: &DeferredFrameContext,
        tri: &GShadeTri,
        span: (usize, usize, Vec3, Vec3),
        run: &RunScratch32,
        out: &mut RunRowOut<'_>,
    ) -> bool {
        Self::shade_run_32_loop::<2>(frame_context, tri, span, run, out)
    }

    /// Stage A probe-only leaf kernel upsampling up to 32 consecutive pixels of `tid` into L1-hot `RunScratch32` with zero PBR register pressure.
    ///
    /// # Arguments
    ///
    /// - `(&GShadeTri, u32, bool, bool)` - `(tri, tid, rt_active, gi_active)`.
    /// - `&ProbeBandContext<'_>` - Probe rows and horizontal bilinear stepping context.
    /// - `(&mut (usize, u32), &mut CachedProbeCell, &mut RunScratch32)` - Reusable cell and L1 scratch.
    /// - `(&[u32], &[f32], usize, usize)` - `(g_row, d_row, px_start, w)`.
    /// - `(&mut usize, &mut i32)` - `(gx_cur, sub_x)` updated for the upsampled count.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of validated pixels (`0, 4, 8, ..., 32`) populated into `RunScratch32`.
    #[inline(never)]
    fn upsample_run_probes_32(
        tri_info: (&GShadeTri, u32, bool, bool),
        probe_ctx: &ProbeBandContext<'_>,
        cache: (&mut (usize, u32), &mut CachedProbeCell, &mut RunScratch32),
        rows: (&[u32], &[f32], usize, usize),
        cursor: (&mut usize, &mut i32),
    ) -> usize {
        let (tri, tid, rt_active, gi_active): (&GShadeTri, u32, bool, bool) = tri_info;
        let ProbeBandContext {
            top_row: probe_r0,
            bottom_row: probe_r1,
            wy0,
            wy1,
            gw_max,
            step2_i32,
            fx_lut,
        } = *probe_ctx;
        let (cached_probe_key, cached_cell, run): (
            &mut (usize, u32),
            &mut CachedProbeCell,
            &mut RunScratch32,
        ) = cache;
        let (g_row, d_row, px_start, width_val): (&[u32], &[f32], usize, usize) = rows;
        let (gx_ref, sub_ref): (&mut usize, &mut i32) = cursor;
        let check_shadow_edge: bool = !gi_active && tri.n_dot_l > 0.02;
        let mut run_len: usize = 0;
        while run_len < 32 {
            let px: usize = px_start + run_len;
            if px + 4 > width_val
                || g_row[px] != tid
                || g_row[px + 1] != tid
                || g_row[px + 2] != tid
                || g_row[px + 3] != tid
            {
                break;
            }
            let depths: [f32; 4] =
                Self::recip_4x([d_row[px], d_row[px + 1], d_row[px + 2], d_row[px + 3]]);
            run.depths[run_len..(run_len + 4)].copy_from_slice(&depths);
            run_len += 4;
        }
        if run_len == 0 {
            return 0;
        }
        if !rt_active {
            let mut sub_out: i32 = *sub_ref + ((run_len as i32) * 2);
            let mut gx_out: usize = *gx_ref;
            while sub_out >= step2_i32 {
                sub_out -= step2_i32;
                gx_out += 1;
            }
            *gx_ref = gx_out;
            *sub_ref = sub_out;
            return run_len;
        }
        let mut gx_cur: usize = *gx_ref;
        let mut sub_x: i32 = *sub_ref;
        let mut item_index: usize = 0;
        'run: while item_index < run_len {
            if sub_x >= 0 && gx_cur < gw_max {
                let gx0: usize = gx_cur;
                let gx1: usize = gx_cur + 1;
                let probe_key: (usize, u32) = ((gx0 << 16) | gx1, tid);
                if *cached_probe_key != probe_key {
                    let prev_adj: bool =
                        gx0 > 0 && *cached_probe_key == ((((gx0 - 1) << 16) | gx0), tid);
                    *cached_probe_key = probe_key;
                    if prev_adj {
                        CachedProbeCell::shift_right_in_place(
                            cached_cell,
                            probe_r0,
                            probe_r1,
                            gx1,
                            tri.shade_n,
                            (tri.do_refl, gi_active),
                        );
                    } else {
                        CachedProbeCell::load_into(
                            cached_cell,
                            probe_r0,
                            probe_r1,
                            (gx0, gx1),
                            tri.shade_n,
                            (tri.do_refl, gi_active),
                        );
                    }
                }
                let rem_in_cell: usize = (((step2_i32 - 1 - sub_x) >> 1) as usize) + 1;
                let mut avail: usize = (run_len - item_index).min(rem_in_cell);
                let mut ran_4x: bool = false;
                while avail >= 4 {
                    let base_s: usize = sub_x as usize;
                    let fx_4: [f32; 4] = [
                        fx_lut[base_s.min(15)],
                        fx_lut[(base_s + 2).min(15)],
                        fx_lut[(base_s + 4).min(15)],
                        fx_lut[(base_s + 6).min(15)],
                    ];
                    if !CachedProbeCell::sample_4x_same_cell(
                        cached_cell,
                        fx_4,
                        (wy0, wy1),
                        (check_shadow_edge, tri.do_refl, gi_active),
                        (run, item_index),
                    ) {
                        break 'run;
                    }
                    item_index += 4;
                    sub_x += 8;
                    avail -= 4;
                    ran_4x = true;
                }
                if avail > 0 {
                    if ran_4x {
                        let back: usize = 4 - avail;
                        let off_back: usize = item_index - back;
                        let s_back: usize = (sub_x - (back as i32) * 2) as usize;
                        let fx_4: [f32; 4] = [
                            fx_lut[s_back.min(15)],
                            fx_lut[(s_back + 2).min(15)],
                            fx_lut[(s_back + 4).min(15)],
                            fx_lut[(s_back + 6).min(15)],
                        ];
                        if !CachedProbeCell::sample_4x_same_cell(
                            cached_cell,
                            fx_4,
                            (wy0, wy1),
                            (check_shadow_edge, tri.do_refl, gi_active),
                            (run, off_back),
                        ) {
                            break 'run;
                        }
                        item_index += avail;
                        sub_x += (avail as i32) * 2;
                    } else {
                        for _ in 0..avail {
                            let fx: f32 = fx_lut[(sub_x as usize).min(15)];
                            let wx0: f32 = 1.0 - fx;
                            let bws: [f32; 4] = [wx0 * wy0, fx * wy0, wx0 * wy1, fx * wy1];
                            let depth_i: f32 = run.depths[item_index];
                            let (vm, sh, s_min, s_max, rf, gi, ao): (
                                u32,
                                f32,
                                f32,
                                f32,
                                Vec3,
                                Vec3,
                                f32,
                            ) = CachedProbeCell::sample_1x(
                                cached_cell,
                                bws,
                                depth_i,
                                (tri.do_refl, gi_active),
                            );
                            let edge_max_d: f32 = if cfg!(target_arch = "wasm32") {
                                18.0
                            } else {
                                42.0
                            };
                            if vm == 0
                                || (check_shadow_edge
                                    && depth_i < edge_max_d
                                    && (s_max - s_min) > 0.12)
                            {
                                break 'run;
                            }
                            run.shadow[item_index] = sh;
                            if tri.do_refl {
                                run.refl_r[item_index] = rf.get_x();
                                run.refl_g[item_index] = rf.get_y();
                                run.refl_b[item_index] = rf.get_z();
                            }
                            if gi_active {
                                run.gi_r[item_index] = gi.get_x();
                                run.gi_g[item_index] = gi.get_y();
                                run.gi_b[item_index] = gi.get_z();
                                run.ao[item_index] = ao;
                            }
                            item_index += 1;
                            sub_x += 2;
                        }
                    }
                }
                if sub_x >= step2_i32 {
                    sub_x -= step2_i32;
                    gx_cur += 1;
                }
            } else {
                let (gx0, gx1): (usize, usize) = if sub_x <= 0 && gx_cur == 0 {
                    (0, gw_max.min(1))
                } else {
                    (gw_max, gw_max)
                };
                let probe_key: (usize, u32) = ((gx0 << 16) | gx1, tid);
                if *cached_probe_key != probe_key {
                    *cached_probe_key = probe_key;
                    CachedProbeCell::load_into(
                        cached_cell,
                        probe_r0,
                        probe_r1,
                        (gx0, gx1),
                        tri.shade_n,
                        (tri.do_refl, gi_active),
                    );
                }
                let bws: [f32; 4] = [wy0, 0.0, wy1, 0.0];
                let depth_i: f32 = run.depths[item_index];
                let (vm, sh, s_min, s_max, rf, gi, ao): (u32, f32, f32, f32, Vec3, Vec3, f32) =
                    CachedProbeCell::sample_1x(cached_cell, bws, depth_i, (tri.do_refl, gi_active));
                let edge_max_d: f32 = if cfg!(target_arch = "wasm32") {
                    18.0
                } else {
                    42.0
                };
                if vm == 0 || (check_shadow_edge && depth_i < edge_max_d && (s_max - s_min) > 0.12)
                {
                    break 'run;
                }
                run.shadow[item_index] = sh;
                if tri.do_refl {
                    run.refl_r[item_index] = rf.get_x();
                    run.refl_g[item_index] = rf.get_y();
                    run.refl_b[item_index] = rf.get_z();
                }
                if gi_active {
                    run.gi_r[item_index] = gi.get_x();
                    run.gi_g[item_index] = gi.get_y();
                    run.gi_b[item_index] = gi.get_z();
                    run.ao[item_index] = ao;
                }
                item_index += 1;
                sub_x += 2;
                if sub_x >= step2_i32 {
                    sub_x -= step2_i32;
                    gx_cur += 1;
                }
            }
        }
        let out_count: usize = item_index & !3;
        if out_count == item_index {
            *gx_ref = gx_cur;
            *sub_ref = sub_x;
        } else {
            let mut final_sub: i32 = *sub_ref + ((out_count as i32) * 2);
            let mut final_gx: usize = *gx_ref;
            while final_sub >= step2_i32 {
                final_sub -= step2_i32;
                final_gx += 1;
            }
            *gx_ref = final_gx;
            *sub_ref = final_sub;
        }
        out_count
    }

    /// Shades an entire contiguous horizontal run of 4-pixel spans belonging to triangle `tid` in 32-pixel L1-hot decoupled stages (`upsample_run_probes_32` + const-specialized leaf shader).
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Per-frame camera, sun, and fog configuration.
    /// - `(&GShadeTri, u32, bool, bool)` - `(tri, tid, rt_active, gi_active)`.
    /// - `&ProbeBandContext<'_>` - Probe rows and horizontal bilinear stepping context.
    /// - `(&mut (usize, u32), &mut CachedProbeCell, &mut RunScratch32)` - Reusable cell and 32-pixel L1 scratch.
    /// - `(&[u32], &[f32], RunRowOut<'_>)` - Scanline G-Buffer, depth, and writable output buffers.
    /// - `(&mut usize, &mut Vec3, Vec3, &mut usize, &mut i32)` - Scanline cursor `(px, raw_ray, ray_dx, gx_cur, sub_x)`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any 4-pixel span in the run emitted non-zero HDR bloom radiance.
    #[inline(always)]
    fn shade_tri_run_4x(
        frame_context: &DeferredFrameContext,
        tri_info: (&GShadeTri, u32, bool, bool),
        probe_ctx: &ProbeBandContext<'_>,
        cache: (&mut (usize, u32), &mut CachedProbeCell, &mut RunScratch32),
        rows: (&[u32], &[f32], RunRowOut<'_>),
        state: (&mut usize, &mut Vec3, Vec3, &mut usize, &mut i32),
    ) -> bool {
        let (tri, tid, _, _): (&GShadeTri, u32, bool, bool) = tri_info;
        let (cached_probe_key, cached_cell, run): (
            &mut (usize, u32),
            &mut CachedProbeCell,
            &mut RunScratch32,
        ) = cache;
        let (g_row, d_row, mut out_row): (&[u32], &[f32], RunRowOut<'_>) = rows;
        let (px_ref, raw_ray_ref, ray_dx, gx_ref, sub_ref): (
            &mut usize,
            &mut Vec3,
            Vec3,
            &mut usize,
            &mut i32,
        ) = state;
        let width_val: usize = frame_context.width;
        let sn: Vec3 = tri.shade_n;
        let detail_kind: u8 = if tri.surface_detail == SurfaceDetailMode::ArchitecturalFacade
            && sn.get_y().abs() < 0.25
            && tri.mat_emissive.length_sq() < 0.02
        {
            2
        } else if tri.surface_detail == SurfaceDetailMode::RoadSurface && sn.get_y() > 0.92 {
            1
        } else {
            0
        };
        let mut any_bloom: bool = false;
        loop {
            let px0: usize = *px_ref;
            let count: usize = Self::upsample_run_probes_32(
                tri_info,
                probe_ctx,
                (cached_probe_key, cached_cell, run),
                (g_row, d_row, px0, width_val),
                (gx_ref, sub_ref),
            );
            if count == 0 {
                break;
            }
            let hit: bool = match detail_kind {
                2 => Self::shade_run_facade_32(
                    frame_context,
                    tri,
                    (px0, count, *raw_ray_ref, ray_dx),
                    run,
                    &mut out_row,
                ),
                1 => Self::shade_run_road_32(
                    frame_context,
                    tri,
                    (px0, count, *raw_ray_ref, ray_dx),
                    run,
                    &mut out_row,
                ),
                _ => Self::shade_run_plain_32(
                    frame_context,
                    tri,
                    (px0, count, *raw_ray_ref, ray_dx),
                    run,
                    &mut out_row,
                ),
            };
            if hit {
                any_bloom = true;
            }
            *px_ref = px0 + count;
            *raw_ray_ref = raw_ray_ref.add(ray_dx.scale(count as f32));
            if count < 32 {
                break;
            }
        }
        let _: u32 = tid;
        any_bloom
    }

    /// Fused Barrier 2 worker running streaming 2-row L1 joint-bilateral probe denoise plus vectorized 4-pixel SIMD Cook-Torrance GGX PBR shading, SIMD ACES tonemap, and bloom extraction.
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Shared per-frame camera, sun, and RT settings.
    /// - `&ShadeBandInputs<'_>` - Read-only depth, G-Buffer IDs, shading records, raw SoA probes, static BVH, and dynamic instances.
    /// - `(usize, &mut [u8], &mut [u8], &mut [[f32; 4]])` - `(py_start, color band, luma band, bloom band)`.
    ///
    /// # Returns
    ///
    /// - `(usize, bool)` - `(edge_rays_traced, band_emitted_nonzero_bloom)`.
    fn shade_deferred_band(
        frame_context: &DeferredFrameContext,
        inputs: &ShadeBandInputs<'_>,
        outputs: (usize, &mut [u8], &mut [u8], &mut [[f32; 4]]),
    ) -> (usize, bool) {
        let depth_buf: &[f32] = inputs.depth_buf;
        let g_tri_idx: &[u32] = inputs.g_tri_idx;
        let shaded_tris: &[GShadeTri] = inputs.shaded_tris;
        let raw_probes: &RtProbeGridSoa = inputs.raw_probes;
        let (py_start, color_band, luma_band, bloom_band): (
            usize,
            &mut [u8],
            &mut [u8],
            &mut [[f32; 4]],
        ) = outputs;
        let width_val: usize = frame_context.width;
        let gw: usize = frame_context.grid_width;
        let gh: usize = frame_context.grid_height;
        let gw_max: usize = gw.saturating_sub(1);
        let gh_max: usize = gh.saturating_sub(1);
        let border_width: usize = frame_context.bloom_width;
        let rt_step: usize = frame_context.raytrace_step.max(1);
        let step_f: f32 = rt_step as f32;
        let inv_step: f32 = 1.0 / step_f;
        let step2_i32: i32 = (rt_step * 2) as i32;
        let init_sub_x: i32 = 1 - (rt_step as i32);
        let inv_step2: f32 = 0.5 * inv_step;
        let mut fx_lut: [f32; 16] = [0.0; 16];
        let lut_len: usize = (rt_step * 2).min(16);
        for (idx, slot) in fx_lut.iter_mut().take(lut_len).enumerate() {
            *slot = (idx as f32) * inv_step2;
        }
        let sun_dir: Vec3 = frame_context.sun.get_direction();
        let inv_sun: Vec3 = frame_context.inv_sun_dir;
        let sun_col: Vec3 = frame_context.sun.get_color();
        let sky_horizon: Vec3 = frame_context.sun.get_sky_horizon();
        let sky_zenith: Vec3 = frame_context.sun.get_sky_zenith();
        let rt_active: bool = frame_context.raytrace_mode != RayTracingMode::Off
            && frame_context.raytrace_step > 0
            && !raw_probes.is_empty();
        let gi_active: bool = (frame_context.raytrace_mode == RayTracingMode::FullPathTracedGi
            || frame_context.has_clustered_lights)
            && rt_active;
        let band_rows: usize = luma_band.len() / width_val.max(1);
        let ray_dx: Vec3 = frame_context
            .camera_right_scaled
            .scale(2.0 * frame_context.inv_width);
        let ray_dx_8: Vec3 = ray_dx.scale(8.0);
        let ndc_x0: f32 = frame_context.inv_width - 1.0;
        let mut edge_rays: usize = 0;
        let mut bloom_emitted: bool = false;
        let mut static_shadow_cache: u32 = u32::MAX;
        let mut dyn_shadow_cache: u32 = u32::MAX;
        let use_stack_denoise: bool = rt_active && gw <= PROBE_ROW_STACK_CAP;
        let mut a_is_r0: bool = true;
        let mut run_scratch: RunScratch32 = RunScratch32 {
            depths: [1.0; 32],
            shadow: [1.0; 32],
            refl_r: [sky_horizon.get_x(); 32],
            refl_g: [sky_horizon.get_y(); 32],
            refl_b: [sky_horizon.get_z(); 32],
            gi_r: [0.0; 32],
            gi_g: [0.0; 32],
            gi_b: [0.0; 32],
            ao: [1.0; 32],
        };
        PROBE_ROW_SCRATCH.with(|cell: &RefCell<Box<RtProbeRowScratch>>| {
            let mut guard: RefMut<'_, Box<RtProbeRowScratch>> = cell.borrow_mut();
            let scratch: &mut RtProbeRowScratch = guard.as_mut();
            if scratch.frame_gen != frame_context.probe_frame_generation {
                scratch.frame_gen = frame_context.probe_frame_generation;
                scratch.cached_gy_a = usize::MAX;
                scratch.cached_gy_b = usize::MAX;
            }
            for local_y in 0..band_rows {
            let py: usize = py_start + local_y;
            let row_off: usize = py * width_val;
            let out_row_luma: usize = local_y * width_val;
            let out_row_rgba: usize = out_row_luma * 4;
            let write_bloom_row: bool = frame_context.bloom_on && (py & 3) == 0 && border_width > 0;
            let mut row_bloom_hit: bool = false;
            let bloom_row_off: usize = if write_bloom_row {
                (local_y / 4) * border_width
            } else {
                0
            };
            let ndc_y: f32 = 1.0 - 2.0 * (((py as f32) + 0.5) * frame_context.inv_height);
            let row_base_dir: Vec3 = frame_context.camera_forward.add(frame_context.camera_up_scaled.scale(ndc_y));
            let base_up: f32 = row_base_dir.get_y().clamp(0.0, 1.0);
            let base_sky: Vec3 = sky_horizon
                .lerp(sky_zenith, base_up.sqrt())
                .add(sky_horizon.scale((1.0 - base_up) * (1.0 - base_up) * 0.14));
            let base_sky_rgba: [u8; 4] = base_sky.scale(frame_context.exposure_scale).to_aces_rgba8();
            let base_sky_luma: u8 = (((base_sky_rgba[0] as u32) * 77
                + (base_sky_rgba[1] as u32) * 150
                + (base_sky_rgba[2] as u32) * 29)
                >> 8) as u8;
            let base_sky_bloom: [f32; 4] = [
                (base_sky.get_x() - 1.15).max(0.0),
                (base_sky.get_y() - 1.15).max(0.0),
                (base_sky.get_z() - 1.15).max(0.0),
                0.0,
            ];
            let base_sky_bloom_rg: bool = base_sky_bloom[0] > 0.0 || base_sky_bloom[1] > 0.0;
            let base_sky_bloom_on: bool = base_sky_bloom_rg || base_sky_bloom[2] > 0.0;
            let row_has_sun: bool = row_base_dir.normalize().dot(sun_dir) >= 0.45;
            let gy_f: f32 = (((py as f32) + 0.5) * inv_step - 0.5).clamp(0.0, gh_max as f32);
            let gy0: usize = (gy_f as usize).min(gh_max);
            let gy1: usize = (gy0 + 1).min(gh_max);
            let fy: f32 = gy_f - (gy0 as f32);
            let wy0: f32 = 1.0 - fy;
            let wy1: f32 = fy;
            if use_stack_denoise {
                if gy0 == scratch.cached_gy_a {
                    a_is_r0 = true;
                } else if gy0 == scratch.cached_gy_b {
                    a_is_r0 = false;
                } else {
                    a_is_r0 = true;
                    Self::populate_probe_row_stack(
                        raw_probes,
                        gw,
                        gh,
                        gy0,
                        (inputs.denoise_probes, inputs.denoise_gi_channels),
                        &mut scratch.buf_a,
                    );
                    scratch.cached_gy_a = gy0;
                }
                if gy1 != gy0 {
                    if a_is_r0 && gy1 != scratch.cached_gy_b {
                        Self::populate_probe_row_stack(
                            raw_probes,
                            gw,
                            gh,
                            gy1,
                            (inputs.denoise_probes, inputs.denoise_gi_channels),
                            &mut scratch.buf_b,
                        );
                        scratch.cached_gy_b = gy1;
                    } else if !a_is_r0 && gy1 != scratch.cached_gy_a {
                        Self::populate_probe_row_stack(
                            raw_probes,
                            gw,
                            gh,
                            gy1,
                            (inputs.denoise_probes, inputs.denoise_gi_channels),
                            &mut scratch.buf_a,
                        );
                        scratch.cached_gy_a = gy1;
                    }
                }
            }
            let (probe_r0, probe_r1): (RtProbeRowView<'_>, RtProbeRowView<'_>) =
                if use_stack_denoise {
                    let (v0, v_other): (RtProbeRowView<'_>, RtProbeRowView<'_>) = if a_is_r0 {
                        (scratch.buf_a.as_view(gw), scratch.buf_b.as_view(gw))
                    } else {
                        (scratch.buf_b.as_view(gw), scratch.buf_a.as_view(gw))
                    };
                    if gy1 == gy0 { (v0, v0) } else { (v0, v_other) }
                } else if rt_active {
                    let grid: &RtProbeGridSoa = if !inputs.wide_denoised_probes.is_empty() {
                        inputs.wide_denoised_probes
                    } else {
                        raw_probes
                    };
                    (grid.row_view(gy0, gw), grid.row_view(gy1, gw))
                } else {
                    (scratch.buf_a.as_view(0), scratch.buf_a.as_view(0))
                };
            let mut cached_probe_key: (usize, u32) = (usize::MAX, u32::MAX);
            let mut cached_cell: CachedProbeCell = CachedProbeCell::empty();
            let mut raw_ray: Vec3 = row_base_dir.add(frame_context.camera_right_scaled.scale(ndc_x0));
            let mut gx_cur: usize = 0;
            let mut sub_x: i32 = init_sub_x;
            let g_row: &[u32] = &g_tri_idx[row_off..(row_off + width_val)];
            let d_row: &[f32] = &depth_buf[row_off..(row_off + width_val)];
            let c_row: &mut [u8] = &mut color_band[out_row_rgba..(out_row_rgba + width_val * 4)];
            let l_row: &mut [u8] = &mut luma_band[out_row_luma..(out_row_luma + width_val)];
            let mut px: usize = 0;
            while px < width_val {
                let tid: u32 = g_row[px];
                if tid == u32::MAX && !row_has_sun && px + 8 <= width_val {
                    let all_sky: bool = g_row[px + 1] == u32::MAX
                        && g_row[px + 2] == u32::MAX
                        && g_row[px + 3] == u32::MAX
                        && g_row[px + 4] == u32::MAX
                        && g_row[px + 5] == u32::MAX
                        && g_row[px + 6] == u32::MAX
                        && g_row[px + 7] == u32::MAX;
                    if all_sky {
                        let base_c: usize = px * 4;
                        for entry_index in 0..8 {
                            let off: usize = base_c + entry_index * 4;
                            c_row[off..(off + 4)].copy_from_slice(&base_sky_rgba);
                        }
                        l_row[px..(px + 8)].fill(base_sky_luma);
                        if write_bloom_row {
                            for axis_index in 0..8 {
                                let cur_px: usize = px + axis_index;
                                if (cur_px & 3) == 0 {
                                    let bidx: usize = bloom_row_off + (cur_px >> 2);
                                    if bidx < bloom_band.len() {
                                        bloom_band[bidx] = base_sky_bloom;
                                        if base_sky_bloom_on {
                                            bloom_emitted = true;
                                            row_bloom_hit = true;
                                        }
                                    }
                                }
                            }
                        }
                        raw_ray = raw_ray.add(ray_dx_8);
                        sub_x += 16;
                        while sub_x >= step2_i32 {
                            sub_x -= step2_i32;
                            gx_cur += 1;
                        }
                        px += 8;
                        continue;
                    }
                }
                if tid != u32::MAX
                    && px + 4 <= width_val
                    && g_row[px + 1] == tid
                    && g_row[px + 2] == tid
                    && g_row[px + 3] == tid
                {
                    let tri: &GShadeTri = &shaded_tris[tid as usize];
                    let prev_px: usize = px;
                    let probe_band: ProbeBandContext<'_> = ProbeBandContext {
                        top_row: &probe_r0,
                        bottom_row: &probe_r1,
                        wy0,
                        wy1,
                        gw_max,
                        step2_i32,
                        fx_lut: &fx_lut,
                    };
                    let hit_b: bool = Self::shade_tri_run_4x(
                        frame_context,
                        (tri, tid, rt_active, gi_active),
                        &probe_band,
                        (&mut cached_probe_key, &mut cached_cell, &mut run_scratch),
                        (
                            g_row,
                            d_row,
                            RunRowOut {
                                color: c_row,
                                luma: l_row,
                                write_bloom: write_bloom_row,
                                bloom_off: bloom_row_off,
                                bloom_band,
                            },
                        ),
                        (&mut px, &mut raw_ray, ray_dx, &mut gx_cur, &mut sub_x),
                    );
                    if hit_b {
                        bloom_emitted = true;
                        row_bloom_hit = true;
                    }
                    if px != prev_px {
                        continue;
                    }
                }
                let cidx: usize = px * 4;
                if tid == u32::MAX {
                    if !row_has_sun {
                        if write_bloom_row && (px & 3) == 0 {
                            let bidx: usize = bloom_row_off + (px >> 2);
                            if bidx < bloom_band.len() {
                                bloom_band[bidx] = base_sky_bloom;
                                if base_sky_bloom_on {
                                    bloom_emitted = true;
                                    row_bloom_hit = true;
                                }
                            }
                        }
                        c_row[cidx..(cidx + 4)].copy_from_slice(&base_sky_rgba);
                        l_row[px] = base_sky_luma;
                        raw_ray = raw_ray.add(ray_dx);
                        sub_x += 2;
                        if sub_x >= step2_i32 {
                            sub_x -= step2_i32;
                            gx_cur += 1;
                        }
                        px += 1;
                        continue;
                    }
                    let (rgba, luma, sky_bloom, has_sky_bloom): ([u8; 4], u8, [f32; 4], bool) = {
                        let raw_sdot: f32 = raw_ray.dot(sun_dir);
                        let dir_sdot: f32 = if raw_sdot > 0.0 {
                            raw_sdot / raw_ray.length().max(1e-6)
                        } else {
                            0.0
                        };
                        if dir_sdot > 0.72 {
                            let mut col: Vec3 = base_sky;
                            if dir_sdot > 0.992 {
                                let disk: f32 = ((dir_sdot - 0.992) * 125.0).clamp(0.0, 1.0);
                                col = col.add(sun_col.scale(disk * 3.8 + 0.55));
                            } else {
                                let h1: f32 = ((dir_sdot - 0.72) * (1.0 / 0.28)).clamp(0.0, 1.0);
                                let h2: f32 = h1 * h1;
                                col = col.add(sun_col.scale(h2 * h2 * 0.58 + h2 * 0.08));
                            }
                            let exposed: Vec3 = col.scale(frame_context.exposure_scale);
                            let px_rgba: [u8; 4] = exposed.to_aces_rgba8();
                            let px_luma: u8 = (((px_rgba[0] as u32) * 77
                                + (px_rgba[1] as u32) * 150
                                + (px_rgba[2] as u32) * 29)
                                >> 8) as u8;
                            let er: f32 = (exposed.get_x() - 1.15).max(0.0);
                            let eg: f32 = (exposed.get_y() - 1.15).max(0.0);
                            let eb: f32 = (exposed.get_z() - 1.15).max(0.0);
                            let rg_pos: bool = er > 0.0 || eg > 0.0;
                            (px_rgba, px_luma, [er, eg, eb, 0.0], rg_pos || eb > 0.0)
                        } else {
                            (
                                base_sky_rgba,
                                base_sky_luma,
                                base_sky_bloom,
                                base_sky_bloom_on,
                            )
                        }
                    };
                    if write_bloom_row && (px & 3) == 0 {
                        let bidx: usize = bloom_row_off + (px >> 2);
                        if bidx < bloom_band.len() {
                            bloom_band[bidx] = sky_bloom;
                            if has_sky_bloom {
                                bloom_emitted = true;
                                row_bloom_hit = true;
                            }
                        }
                    }
                    c_row[cidx..(cidx + 4)].copy_from_slice(&rgba);
                    l_row[px] = luma;
                    raw_ray = raw_ray.add(ray_dx);
                    sub_x += 2;
                    if sub_x >= step2_i32 {
                        sub_x -= step2_i32;
                        gx_cur += 1;
                    }
                    px += 1;
                    continue;
                }
                let tri: &GShadeTri = &shaded_tris[tid as usize];
                let depth: f32 = 1.0 / d_row[px].max(1e-6);
                let world_p_px: Vec3 = frame_context.camera_position.add(raw_ray.scale(depth));
                let mut shadow: f32 = 1.0;
                let mut refl: Vec3 = sky_horizon;
                let mut gi_col: Vec3 = Vec3::zero();
                let mut ao: f32 = 1.0;
                if rt_active {
                    let (gx0, gx1, fx): (usize, usize, f32) = if sub_x <= 0 && gx_cur == 0 {
                        (0, gw_max.min(1), 0.0)
                    } else if gx_cur >= gw_max {
                        (gw_max, gw_max, 0.0)
                    } else {
                        (gx_cur, gx_cur + 1, fx_lut[(sub_x as usize).min(15)])
                    };
                    let probe_key: (usize, u32) = ((gx0 << 16) | gx1, tid);
                    if cached_probe_key != probe_key {
                        cached_probe_key = probe_key;
                        CachedProbeCell::load_into(
                            &mut cached_cell,
                            &probe_r0,
                            &probe_r1,
                            (gx0, gx1),
                            tri.shade_n,
                            (tri.do_refl, gi_active),
                        );
                    }
                    let wx0: f32 = 1.0 - fx;
                    let wx1: f32 = fx;
                    let bws: [f32; 4] = [wx0 * wy0, wx1 * wy0, wx0 * wy1, wx1 * wy1];
                    let (valid_matches, sh_b, s_min, s_max, rf_b, gi_b, ao_b): (
                        u32,
                        f32,
                        f32,
                        f32,
                        Vec3,
                        Vec3,
                        f32,
                    ) = CachedProbeCell::sample_1x(
                        &cached_cell,
                        bws,
                        depth,
                        (tri.do_refl, gi_active),
                    );
                    let edge_max_d: f32 = if cfg!(target_arch = "wasm32") {
                        18.0
                    } else {
                        42.0
                    };
                    let need_exact_shadow: bool = tri.n_dot_l > 0.02
                        && depth < edge_max_d
                        && (valid_matches == 0 || (!gi_active && (s_max - s_min) > 0.12));
                    if need_exact_shadow {
                        let origin: Vec3 = world_p_px.add(tri.shade_n.scale(0.08));
                        edge_rays += 1;
                        shadow = if World3D::trace_any_shadow_with_instances(
                            inputs.static_bvh,
                            inputs.dyn_instances,
                            inputs.local_bvhs,
                            (origin, sun_dir, inv_sun),
                            (0.05, 140.0),
                            (&mut static_shadow_cache, &mut dyn_shadow_cache),
                        ) {
                            0.22
                        } else {
                            1.0
                        };
                    } else if valid_matches > 0 {
                        shadow = sh_b;
                    }
                    if tri.do_refl {
                        if valid_matches > 0 {
                            refl = rf_b;
                        } else if depth < 32.0 {
                            let origin: Vec3 = world_p_px.add(tri.shade_n.scale(0.08));
                            let refl_dir: Vec3 =
                                raw_ray.normalize().reflect(tri.shade_n).normalize();
                            let inv_refl: Vec3 = Ray3D::safe_inv_vec(refl_dir);
                            edge_rays += 1;
                            refl = match World3D::trace_closest_with_instances(
                                inputs.static_bvh,
                                inputs.dyn_instances,
                                inputs.local_bvhs,
                                (origin, refl_dir, inv_refl),
                                (0.08, 96.0),
                            ) {
                                Some((_, hit_n, hit_mat)) => {
                                    Self::shade_surface_hit(hit_n, hit_mat, &frame_context.sun, gi_active)
                                }
                                None => Self::sample_sky(refl_dir, &frame_context.sun),
                            };
                        } else {
                            let refl_dir: Vec3 =
                                raw_ray.normalize().reflect(tri.shade_n).normalize();
                            refl = Self::sample_sky(refl_dir, &frame_context.sun);
                        }
                    }
                    if gi_active && valid_matches > 0 {
                        gi_col = gi_b;
                        ao = ao_b;
                    }
                }
                let view_in: Vec3 = raw_ray.normalize();
                let view_to_cam: Vec3 = view_in.scale(-1.0);
                let ndv_raw: f32 = tri.shade_n.dot(view_to_cam);
                let ndv: f32 = ndv_raw.clamp(0.02, 1.0);
                let f_om: f32 = 1.0 - ndv;
                let f_om2: f32 = f_om * f_om;
                let fresnel_t: f32 = f_om2 * f_om2 * f_om;
                let v_dot_l: f32 = view_to_cam.dot(sun_dir);
                let spec_col: Vec3 = if tri.n_dot_l > 0.0 {
                    let ndh_unnorm: f32 = (tri.n_dot_l + ndv_raw).max(0.0);
                    let h_len_sq: f32 = 2.0_f32.mul_add(v_dot_l, 2.0).max(1e-6);
                    let ndh_sq: f32 = (ndh_unnorm * ndh_unnorm) / h_len_sq;
                    let ggx_denom: f32 = ndh_sq.mul_add(tri.alpha2 - 1.0, 1.0);
                    let spec_num: f32 = (0.25 * tri.alpha2 * tri.n_dot_l) * shadow;
                    let ggx_term: f32 = (ggx_denom * ggx_denom).mul_add(PI, 1e-4);
                    let vis_den: f32 = ndv.mul_add(tri.n_dot_l.max(0.06), 0.08);
                    let spec_scalar: f32 = (spec_num / (ggx_term * vis_den)).min(4.5);
                    let fresnel_rgb: Vec3 =
                        tri.f0.add(Vec3::splat(1.0).sub(tri.f0).scale(fresnel_t));
                    fresnel_rgb.mul(sun_col.scale(spec_scalar))
                } else {
                    Vec3::zero()
                };
                let mut surf_base: Vec3 = tri.mat_base;
                let mut surf_emissive: Vec3 = tri.mat_emissive;
                let mut surf_refl: f32 = tri.mat_refl;
                let world_px_size: f32 = depth * frame_context.inv_height * 1.85;
                match tri.surface_detail {
                    SurfaceDetailMode::ArchitecturalFacade
                        if tri.shade_n.get_y().abs() < 0.25
                            && world_p_px.get_y() > 2.4
                            && surf_emissive.length_sq() < 0.02 =>
                    {
                        let u_coord: f32 = if tri.shade_n.get_x().abs() > 0.5 {
                            world_p_px.get_z()
                        } else {
                            world_p_px.get_x()
                        };
                        let su: f32 = u_coord * 0.45;
                        let su_fl: f32 = su.floor();
                        let fx_win: f32 = su - su_fl;
                        let sy: f32 = world_p_px.get_y() * 0.32;
                        let sy_fl: f32 = sy.floor();
                        let fy_win: f32 = sy - sy_fl;
                        let aa_u: f32 = (world_px_size * 0.45).clamp(0.02, 0.34);
                        let aa_v: f32 = (world_px_size * 0.32).clamp(0.02, 0.34);
                        let inv_2aa_u: f32 = 0.5 / aa_u;
                        let inv_2aa_v: f32 = 0.5 / aa_v;
                        let tu0: f32 = ((fx_win - (0.16 - aa_u)) * inv_2aa_u).clamp(0.0, 1.0);
                        let tu1: f32 = ((fx_win - (0.84 - aa_u)) * inv_2aa_u).clamp(0.0, 1.0);
                        let tv0: f32 = ((fy_win - (0.20 - aa_v)) * inv_2aa_v).clamp(0.0, 1.0);
                        let tv1: f32 = ((fy_win - (0.82 - aa_v)) * inv_2aa_v).clamp(0.0, 1.0);
                        let pane_u: f32 = (tu0 * tu0 * (3.0 - 2.0 * tu0))
                            * (1.0 - (tu1 * tu1 * (3.0 - 2.0 * tu1)));
                        let pane_v: f32 = (tv0 * tv0 * (3.0 - 2.0 * tv0))
                            * (1.0 - (tv1 * tv1 * (3.0 - 2.0 * tv1)));
                        let td: f32 = ((depth - 48.0) * (1.0 / 77.0)).clamp(0.0, 1.0);
                        let dist_fade: f32 = 1.0 - (td * td * (3.0 - 2.0 * td));
                        let pane_w: f32 = (pane_u * pane_v * dist_fade).clamp(0.0, 1.0);
                        let wall_base: Vec3 = surf_base.scale(0.84);
                        if pane_w > 0.01 {
                            let cell_x: i32 = su_fl as i32;
                            let cell_y: i32 = sy_fl as i32;
                            let h_bits: u32 = ((cell_x.wrapping_mul(73_856_093))
                                ^ (cell_y.wrapping_mul(19_349_663)))
                                as u32;
                            let lit_bucket: u32 = h_bits % 11;
                            if lit_bucket == 0 {
                                surf_base = wall_base.lerp(surf_base, pane_w);
                                surf_emissive =
                                    surf_emissive.add(Vec3::new(1.15, 0.92, 0.48).scale(pane_w));
                            } else if lit_bucket == 1 {
                                surf_base = wall_base.lerp(surf_base, pane_w);
                                surf_emissive =
                                    surf_emissive.add(Vec3::new(0.32, 0.85, 1.25).scale(pane_w));
                            } else {
                                surf_base = wall_base.lerp(surf_base.scale(0.62), pane_w);
                                surf_refl = (surf_refl + 0.22 * pane_w).min(0.95);
                            }
                        } else {
                            surf_base = wall_base;
                        }
                    }
                    SurfaceDetailMode::RoadSurface
                        if tri.shade_n.get_y() > 0.92 && world_p_px.get_y().abs() < 0.15 =>
                    {
                        let abs_x: f32 = world_p_px.get_x().abs();
                        let edge_aa: f32 = (world_px_size * 1.4).clamp(0.05, 0.42);
                        let inv_2edge: f32 = 0.5 / edge_aa;
                        let tc: f32 = ((abs_x - (9.9 - edge_aa)) * inv_2edge).clamp(0.0, 1.0);
                        let tw_v: f32 = ((abs_x - (10.6 - edge_aa)) * inv_2edge).clamp(0.0, 1.0);
                        let tm: f32 = ((depth - 18.0) * (1.0 / 40.0)).clamp(0.0, 1.0);
                        let curb_w: f32 = tc * tc * (3.0 - 2.0 * tc);
                        let walk_w: f32 = tw_v * tw_v * (3.0 - 2.0 * tw_v);
                        let micro_fade: f32 = 1.0 - (tm * tm * (3.0 - 2.0 * tm));
                        let micro: f32 = (((world_p_px.get_x() * 3.1).floor() as i32
                            ^ (world_p_px.get_z() * 3.1).floor() as i32)
                            & 3) as f32;
                        let road_col: Vec3 =
                            surf_base.scale(1.0 + (micro * 0.03 - 0.045) * micro_fade);
                        let curb_col: Vec3 = Vec3::new(0.55, 0.57, 0.60);
                        let walk_col: Vec3 = Vec3::new(0.26, 0.28, 0.32);
                        surf_base = road_col.lerp(curb_col, curb_w).lerp(walk_col, walk_w);
                        surf_refl = surf_refl * (1.0 - curb_w)
                            + 0.18 * curb_w * (1.0 - walk_w)
                            + 0.12 * walk_w;
                    }
                    _ => {}
                }
                let kd_scale: f32 = (tri.diffuse_scale * (1.0 - fresnel_t * 0.55)).max(0.08);
                let direct: Vec3 = sun_col.scale(tri.n_dot_l * shadow * kd_scale);
                let indirect: Vec3 = tri.ambient_sky.scale(0.44 * ao).add(gi_col);
                let mut radiance: Vec3 = surf_base
                    .mul(direct.add(indirect))
                    .add(spec_col)
                    .add(surf_emissive);
                if tri.do_refl {
                    let refl_fresnel: f32 =
                        (0.18 + 0.82 * fresnel_t + tri.metallic * 0.25).clamp(0.18, 0.95);
                    let refl_blend: f32 = (surf_refl * refl_fresnel).clamp(0.0, 0.82);
                    radiance = radiance.lerp(refl, refl_blend);
                }
                if frame_context.fog_on {
                    let py_world: f32 = world_p_px.get_y();
                    let height_atten: f32 = if py_world > 0.0 {
                        (1.0 / (1.0 + py_world * 0.045)).max(0.32)
                    } else {
                        1.0
                    };
                    let fd: f32 = depth * frame_context.inv_fog_distance * height_atten;
                    let fog_t: f32 = (fd / (1.0 + fd)).clamp(0.0, 0.85);
                    let sun_align: f32 = (-v_dot_l).max(0.0);
                    let sa2: f32 = sun_align * sun_align;
                    let shaft: f32 = sa2 * sa2 * fog_t * (0.35 + 0.65 * shadow);
                    let fog_col: Vec3 = sky_horizon.add(sun_col.scale(shaft * 0.55));
                    radiance = radiance.lerp(fog_col, fog_t);
                }
                let exposed: Vec3 = radiance.scale(frame_context.exposure_scale);
                if write_bloom_row && (px & 3) == 0 {
                    let bidx: usize = bloom_row_off + (px >> 2);
                    if bidx < bloom_band.len() {
                        let er: f32 = (exposed.get_x() - 1.05).max(0.0);
                        let eg: f32 = (exposed.get_y() - 1.05).max(0.0);
                        let eb: f32 = (exposed.get_z() - 1.05).max(0.0);
                        bloom_band[bidx] = [er, eg, eb, 0.0];
                        let rg_pos: bool = er > 0.0 || eg > 0.0;
                        if rg_pos || eb > 0.0 {
                            bloom_emitted = true;
                            row_bloom_hit = true;
                        }
                    }
                }
                let rgba: [u8; 4] = exposed.to_aces_rgba8();
                c_row[cidx..(cidx + 4)].copy_from_slice(&rgba);
                l_row[px] =
                    (((rgba[0] as u32) * 77 + (rgba[1] as u32) * 150 + (rgba[2] as u32) * 29) >> 8)
                        as u8;
                raw_ray = raw_ray.add(ray_dx);
                sub_x += 2;
                if sub_x >= step2_i32 {
                    sub_x -= step2_i32;
                    gx_cur += 1;
                }
                px += 1;
            }
            if row_bloom_hit {
                let by: usize = py >> 2;
                let word: usize = by >> 6;
                if word < inputs.bloom_row_bits.len() {
                    let _: u64 = inputs.bloom_row_bits[word]
                        .fetch_or(1_u64 << (by & 63), Ordering::Relaxed);
                }
            }
            }
        });
        (edge_rays, bloom_emitted)
    }

    /// Samples the quarter-resolution HDR bloom buffer using row-hoisted coordinates for active bloom tiles.
    ///
    /// # Arguments
    ///
    /// - `&[[f32; 4]]` - Blurred quarter-resolution HDR bloom slice.
    /// - `(usize, usize, usize)` - Row offsets and max X `(bloom_r0, bloom_r1, bw_max)`.
    /// - `(usize, f32, f32)` - Tile column and fractional weights `(bx0, tx, ty)`.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Bilinearly filtered bloom RGB radiance.
    #[inline(always)]
    #[must_use]
    fn sample_bloom_bilinear_row(
        bloom: &[[f32; 4]],
        row_info: (usize, usize, usize),
        tap: (usize, f32, f32),
    ) -> [f32; 3] {
        let (r0, r1, bw_max): (usize, usize, usize) = row_info;
        let (bx0, tx, ty): (usize, f32, f32) = tap;
        let bx1: usize = (bx0 + 1).min(bw_max);
        let c00: [f32; 4] = bloom[r0 + bx0];
        let c10: [f32; 4] = bloom[r0 + bx1];
        let c01: [f32; 4] = bloom[r1 + bx0];
        let c11: [f32; 4] = bloom[r1 + bx1];
        let omt_x: f32 = 1.0 - tx;
        let omt_y: f32 = 1.0 - ty;
        let w00: f32 = omt_x * omt_y;
        let w10: f32 = tx * omt_y;
        let w01: f32 = omt_x * ty;
        let w11: f32 = tx * ty;
        [
            c00[0].mul_add(w00, c10[0].mul_add(w10, c01[0].mul_add(w01, c11[0] * w11))),
            c00[1].mul_add(w00, c10[1].mul_add(w10, c01[1].mul_add(w01, c11[1] * w11))),
            c00[2].mul_add(w00, c10[2].mul_add(w10, c01[2].mul_add(w01, c11[2] * w11))),
        ]
    }

    /// Populates `bloom_tile_active` (`1` where any bilinear corner contributes `>= 1` RGB LSB) and returns whether any tile is active.
    ///
    /// # Arguments
    ///
    /// - `usize` - Quarter-resolution bloom grid width.
    /// - `usize` - Quarter-resolution bloom grid height.
    /// - `&[[f32; 4]]` - Blurred quarter-resolution HDR bloom buffer.
    /// - `&mut [u8]` - Output tile-activity mask slice (`len >= bw * bh`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one bloom tile requires sampling in `post_process_band`.
    #[must_use]
    fn build_bloom_tile_mask(
        border_width: usize,
        bh: usize,
        bloom: &[[f32; 4]],
        tile_active: &mut [u8],
    ) -> bool {
        let len: usize = border_width * bh;
        let short_bloom: bool = len == 0 || bloom.len() < len;
        if short_bloom || tile_active.len() < len {
            return false;
        }
        let bw_max: usize = border_width - 1;
        let bh_max: usize = bh - 1;
        let mut any_active: bool = false;
        for by in 0..bh {
            let r0: usize = by * border_width;
            let r1: usize = (by + 1).min(bh_max) * border_width;
            for bx in 0..border_width {
                let bx1: usize = (bx + 1).min(bw_max);
                let c00: [f32; 4] = bloom[r0 + bx];
                let c10: [f32; 4] = bloom[r0 + bx1];
                let c01: [f32; 4] = bloom[r1 + bx];
                let c11: [f32; 4] = bloom[r1 + bx1];
                let max_r: f32 = c00[0].max(c10[0]).max(c01[0]).max(c11[0]);
                let max_g: f32 = c00[1].max(c10[1]).max(c01[1]).max(c11[1]);
                let max_b: f32 = c00[2].max(c10[2]).max(c01[2]).max(c11[2]);
                let active: bool = max_r.max(max_g).max(max_b) >= 0.015;
                tile_active[r0 + bx] = u8::from(active);
                if active {
                    any_active = true;
                }
            }
        }
        any_active
    }

    /// Loads one 4-byte RGBA pixel at `idx` from `src` into an ARM64 NEON `uint8x8_t` duplicated vector.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source RGBA8 pixel buffer.
    /// - `usize` - Byte offset (`idx + 4 <= src.len()`).
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::uint8x8_t` - Replicated RGBA byte vector.
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    unsafe fn neon_load_px_u8(src: &[u8], idx: usize) -> core::arch::aarch64::uint8x8_t {
        // SAFETY: Caller guarantees `idx + 4 <= src.len()` and ARM64 NEON execution context.
        unsafe {
            let word: u32 = src.as_ptr().add(idx).cast::<u32>().read_unaligned();
            core::arch::aarch64::vreinterpret_u8_u32(core::arch::aarch64::vdup_n_u32(word))
        }
    }

    /// Fused Barrier 3 post-process pass applying 16-pixel SIMD flat-span copy, Geometry-Aware FXAA 3.11 + 8-step Morphological AA, 9-tap variance-clamped TAA, and active-tile bilinear HDR Bloom directly into output memory.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize, usize, usize)` - Dimensions `(w, h, bloom_w, bloom_h)`.
    /// - `&PostProcessInputs<'_>` - Read-only color, luma, G-Buffer IDs, bloom, bloom mask, and TAA history.
    /// - `(bool, bool, bool)` - Flags `(use_fxaa, use_taa, use_bloom)`.
    /// - `(usize, *mut u8, usize)` - `(y_start, writable band RGBA base pointer, band row count)`.
    unsafe fn post_process_band(
        dims: (usize, usize, usize, usize),
        inputs: &PostProcessInputs<'_>,
        flags: (bool, bool, bool),
        band: (usize, *mut u8, usize),
    ) {
        let (width_val, height_val, border_width, bh): (usize, usize, usize, usize) = dims;
        let src: &[u8] = inputs.color_src;
        let luma: &[u8] = inputs.luma;
        let g_tri_idx: &[u32] = inputs.g_tri_idx;
        let bloom: &[[f32; 4]] = inputs.bloom;
        let bloom_active: &[u8] = inputs.bloom_tile_active;
        let history: &[u8] = inputs.taa_history;
        let (use_fxaa, use_taa, use_bloom): (bool, bool, bool) = flags;
        let (y_start, dst_ptr, band_rows): (usize, *mut u8, usize) = band;
        let row_bytes: usize = width_val * 4;
        let bloom_len: usize = border_width * bh;
        let has_bloom: bool = use_bloom
            && bloom_len > 0
            && bloom.len() >= bloom_len
            && bloom_active.len() >= bloom_len;
        let bw_max: usize = border_width.saturating_sub(1);
        let bh_max: usize = bh.saturating_sub(1);
        let has_taa: bool = use_taa && history.len() == src.len();
        let w_i32: i32 = width_val as i32;
        let h_i32: i32 = height_val as i32;
        for local_y in 0..band_rows {
            let coord_y: usize = y_start + local_y;
            let src_off: usize = coord_y * row_bytes;
            let dst_off: usize = local_y * row_bytes;
            if !use_fxaa && !has_bloom && !has_taa {
                // SAFETY: Caller guarantees `dst_ptr` covers `band_rows * row_bytes` disjoint writable bytes,
                // and `src_off + row_bytes <= src.len()` since `y < h`.
                unsafe {
                    dst_ptr
                        .add(dst_off)
                        .copy_from_nonoverlapping(src.as_ptr().add(src_off), row_bytes);
                }
                continue;
            }
            let by0: usize = (coord_y >> 2).min(bh_max);
            let by1: usize = (by0 + 1).min(bh_max);
            let ty: f32 = ((coord_y & 3) as f32) * 0.25;
            let bloom_r0: usize = by0 * border_width;
            let bloom_r1: usize = by1 * border_width;
            let edge_row: bool = coord_y == 0 || coord_y + 1 >= height_val;
            let simple_row: bool = !use_fxaa || edge_row;
            if simple_row || width_val < 3 {
                for pos_x in 0..width_val {
                    let scale_factor: usize = src_off + pos_x * 4;
                    let dc: usize = dst_off + pos_x * 4;
                    let mut red_val: i32 = src[scale_factor] as i32;
                    let mut green_val: i32 = src[scale_factor + 1] as i32;
                    let mut blue_val: i32 = src[scale_factor + 2] as i32;
                    if has_bloom {
                        let bx0: usize = (pos_x >> 2).min(bw_max);
                        if bloom_active[bloom_r0 + bx0] != 0 {
                            let tx: f32 = ((pos_x & 3) as f32) * 0.25;
                            let bl: [f32; 3] = Self::sample_bloom_bilinear_row(
                                bloom,
                                (bloom_r0, bloom_r1, bw_max),
                                (bx0, tx, ty),
                            );
                            red_val = (red_val + (bl[0] * 64.0) as i32).min(255);
                            green_val = (green_val + (bl[1] * 64.0) as i32).min(255);
                            blue_val = (blue_val + (bl[2] * 64.0) as i32).min(255);
                        }
                    }
                    // SAFETY: `dc + 4 <= band_rows * row_bytes` and `[u8; 4]` has alignment 1.
                    unsafe {
                        dst_ptr.add(dc).cast::<[u8; 4]>().write([
                            red_val as u8,
                            green_val as u8,
                            blue_val as u8,
                            255,
                        ]);
                    }
                }
                continue;
            }
            let last_px: usize = (width_val - 1) * 4;
            // SAFETY: `w >= 3`, so both first and last 4-byte pixels lie within `dst_off..dst_off + row_bytes`.
            unsafe {
                dst_ptr
                    .add(dst_off)
                    .copy_from_nonoverlapping(src.as_ptr().add(src_off), 4);
                dst_ptr
                    .add(dst_off + last_px)
                    .copy_from_nonoverlapping(src.as_ptr().add(src_off + last_px), 4);
            }
            let row: usize = coord_y * width_val;
            let row_up: usize = (coord_y - 1) * width_val;
            let row_dn: usize = (coord_y + 1) * width_val;
            let y_i32: i32 = coord_y as i32;
            let luma_c: &[u8] = &luma[row..(row + width_val)];
            let luma_u: &[u8] = &luma[row_up..(row_up + width_val)];
            let luma_d: &[u8] = &luma[row_dn..(row_dn + width_val)];
            let bloom_row_mask: &[u8] = if has_bloom {
                &bloom_active[bloom_r0..(bloom_r0 + border_width)]
            } else {
                &[]
            };
            let row_has_bloom: bool =
                has_bloom && bloom_row_mask.iter().any(|&flag: &u8| flag != 0);
            let mut coord_x: usize = 1;
            let x_end: usize = width_val - 1;
            while coord_x < x_end {
                #[cfg(target_arch = "aarch64")]
                if coord_x + 16 <= x_end {
                    let lc_u8: u8 = luma_c[coord_x];
                    if luma_c[coord_x + 4] == lc_u8
                        && luma_u[coord_x] == lc_u8
                        && luma_d[coord_x] == lc_u8
                    {
                        let no_bloom_16: bool = !row_has_bloom || {
                            let t0: usize = (coord_x >> 2).min(bw_max);
                            let t1: usize = (t0 + 1).min(bw_max);
                            let t2: usize = (t0 + 2).min(bw_max);
                            let t3: usize = (t0 + 3).min(bw_max);
                            let t4: usize = ((coord_x + 15) >> 2).min(bw_max);
                            (bloom_row_mask[t0]
                                | bloom_row_mask[t1]
                                | bloom_row_mask[t2]
                                | bloom_row_mask[t3]
                                | bloom_row_mask[t4])
                                == 0
                        };
                        if no_bloom_16 {
                            // SAFETY: `x >= 1` and `x + 16 <= w - 1`, so all 16-byte loads and 1-byte boundaries are in bounds.
                            let flat_16: bool = unsafe {
                                let splat: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vdupq_n_u8(lc_u8);
                                let c16: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(luma_c.as_ptr().add(coord_x));
                                let u16_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(luma_u.as_ptr().add(coord_x));
                                let d16: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(luma_d.as_ptr().add(coord_x));
                                let eq_all: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vandq_u8(
                                        core::arch::aarch64::vandq_u8(
                                            core::arch::aarch64::vceqq_u8(c16, splat),
                                            core::arch::aarch64::vceqq_u8(u16_v, splat),
                                        ),
                                        core::arch::aarch64::vceqq_u8(d16, splat),
                                    );
                                core::arch::aarch64::vminvq_u8(eq_all) == 0xFF
                                    && luma_c[coord_x - 1] == lc_u8
                                    && luma_c[coord_x + 16] == lc_u8
                                    && luma_u[coord_x - 1] == lc_u8
                                    && luma_u[coord_x + 16] == lc_u8
                                    && luma_d[coord_x - 1] == lc_u8
                                    && luma_d[coord_x + 16] == lc_u8
                            };
                            if flat_16 {
                                let sc16: usize = (row + coord_x) * 4;
                                let dc16: usize = dst_off + coord_x * 4;
                                // SAFETY: 64-byte range `[dc16..dc16+64]` lies strictly within this band row.
                                unsafe {
                                    dst_ptr
                                        .add(dc16)
                                        .copy_from_nonoverlapping(src.as_ptr().add(sc16), 64);
                                }
                                coord_x += 16;
                                continue;
                            }
                        }
                    }
                }
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                if !has_taa && coord_x + 16 <= x_end {
                    let no_bloom_16: bool = !row_has_bloom || {
                        let t0: usize = (coord_x >> 2).min(bw_max);
                        let t1: usize = (t0 + 1).min(bw_max);
                        let t2: usize = (t0 + 2).min(bw_max);
                        let t3: usize = (t0 + 3).min(bw_max);
                        let t4: usize = ((coord_x + 15) >> 2).min(bw_max);
                        (bloom_row_mask[t0]
                            | bloom_row_mask[t1]
                            | bloom_row_mask[t2]
                            | bloom_row_mask[t3]
                            | bloom_row_mask[t4])
                            == 0
                    };
                    if no_bloom_16 {
                        // SAFETY: `x >= 1` and `x + 16 <= w - 1`, so `x - 1..x + 15`, `x..x + 16`, and `x + 1..x + 17` all lie within `0..w`.
                        let skip_n: usize = unsafe {
                            let c_w: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(
                                luma_c.as_ptr().add(coord_x - 1).cast(),
                            );
                            let c_m: core::arch::wasm32::v128 =
                                core::arch::wasm32::v128_load(luma_c.as_ptr().add(coord_x).cast());
                            let c_e: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(
                                luma_c.as_ptr().add(coord_x + 1).cast(),
                            );
                            let u_m: core::arch::wasm32::v128 =
                                core::arch::wasm32::v128_load(luma_u.as_ptr().add(coord_x).cast());
                            let d_m: core::arch::wasm32::v128 =
                                core::arch::wasm32::v128_load(luma_d.as_ptr().add(coord_x).cast());
                            let lmax: core::arch::wasm32::v128 = core::arch::wasm32::u8x16_max(
                                core::arch::wasm32::u8x16_max(
                                    core::arch::wasm32::u8x16_max(c_m, u_m),
                                    core::arch::wasm32::u8x16_max(d_m, c_e),
                                ),
                                c_w,
                            );
                            let lmin: core::arch::wasm32::v128 = core::arch::wasm32::u8x16_min(
                                core::arch::wasm32::u8x16_min(
                                    core::arch::wasm32::u8x16_min(c_m, u_m),
                                    core::arch::wasm32::u8x16_min(d_m, c_e),
                                ),
                                c_w,
                            );
                            let contrast: core::arch::wasm32::v128 =
                                core::arch::wasm32::i8x16_sub(lmax, lmin);
                            let ge3_mask: u32 =
                                core::arch::wasm32::u8x16_bitmask(core::arch::wasm32::u8x16_ge(
                                    contrast,
                                    core::arch::wasm32::u8x16_splat(3),
                                )) as u32;
                            if ge3_mask == 0 {
                                16
                            } else if (ge3_mask & 0x00FF) == 0 {
                                8
                            } else if (ge3_mask & 0x000F) == 0 {
                                4
                            } else {
                                0
                            }
                        };
                        if skip_n != 0 {
                            let sc_n: usize = (row + coord_x) * 4;
                            let dc_n: usize = dst_off + coord_x * 4;
                            // SAFETY: `skip_n <= 16` and `x + skip_n <= x_end < w`, so `skip_n * 4` bytes stay strictly within this band row.
                            unsafe {
                                dst_ptr
                                    .add(dc_n)
                                    .copy_from_nonoverlapping(src.as_ptr().add(sc_n), skip_n * 4);
                            }
                            coord_x += skip_n;
                            continue;
                        }
                    }
                }
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                if has_taa && coord_x + 16 <= x_end {
                    let lc_u8: u8 = luma_c[coord_x];
                    if luma_c[coord_x + 4] == lc_u8
                        && luma_u[coord_x] == lc_u8
                        && luma_d[coord_x] == lc_u8
                    {
                        let no_bloom_16: bool = !row_has_bloom || {
                            let t0: usize = (coord_x >> 2).min(bw_max);
                            let t1: usize = (t0 + 1).min(bw_max);
                            let t2: usize = (t0 + 2).min(bw_max);
                            let t3: usize = (t0 + 3).min(bw_max);
                            let t4: usize = ((coord_x + 15) >> 2).min(bw_max);
                            (bloom_row_mask[t0]
                                | bloom_row_mask[t1]
                                | bloom_row_mask[t2]
                                | bloom_row_mask[t3]
                                | bloom_row_mask[t4])
                                == 0
                        };
                        if no_bloom_16 {
                            // SAFETY: `x >= 1` and `x + 16 <= w - 1`, so all 16-byte loads and 1-byte boundaries are in bounds.
                            let flat_16: bool = unsafe {
                                let splat: core::arch::wasm32::v128 =
                                    core::arch::wasm32::u8x16_splat(lc_u8);
                                let c16: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(
                                    luma_c.as_ptr().add(coord_x).cast(),
                                );
                                let u16_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(
                                    luma_u.as_ptr().add(coord_x).cast(),
                                );
                                let d16: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(
                                    luma_d.as_ptr().add(coord_x).cast(),
                                );
                                let eq_all: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                                    core::arch::wasm32::v128_and(
                                        core::arch::wasm32::u8x16_eq(c16, splat),
                                        core::arch::wasm32::u8x16_eq(u16_v, splat),
                                    ),
                                    core::arch::wasm32::u8x16_eq(d16, splat),
                                );
                                core::arch::wasm32::u8x16_all_true(eq_all)
                                    && luma_c[coord_x - 1] == lc_u8
                                    && luma_c[coord_x + 16] == lc_u8
                                    && luma_u[coord_x - 1] == lc_u8
                                    && luma_u[coord_x + 16] == lc_u8
                                    && luma_d[coord_x - 1] == lc_u8
                                    && luma_d[coord_x + 16] == lc_u8
                            };
                            if flat_16 {
                                let sc16: usize = (row + coord_x) * 4;
                                let dc16: usize = dst_off + coord_x * 4;
                                // SAFETY: 64-byte range `[dc16..dc16+64]` lies strictly within this band row.
                                unsafe {
                                    dst_ptr
                                        .add(dc16)
                                        .copy_from_nonoverlapping(src.as_ptr().add(sc16), 64);
                                }
                                coord_x += 16;
                                continue;
                            }
                        }
                    }
                }
                #[cfg(target_arch = "x86_64")]
                if !has_taa && coord_x + 16 <= x_end {
                    let no_bloom_16: bool = !row_has_bloom || {
                        let t0: usize = (coord_x >> 2).min(bw_max);
                        let t1: usize = (t0 + 1).min(bw_max);
                        let t2: usize = (t0 + 2).min(bw_max);
                        let t3: usize = (t0 + 3).min(bw_max);
                        let t4: usize = ((coord_x + 15) >> 2).min(bw_max);
                        (bloom_row_mask[t0]
                            | bloom_row_mask[t1]
                            | bloom_row_mask[t2]
                            | bloom_row_mask[t3]
                            | bloom_row_mask[t4])
                            == 0
                    };
                    if no_bloom_16 {
                        // SAFETY: `x >= 1` and `x + 16 <= w - 1`, so `x - 1..x + 15`, `x..x + 16`, and `x + 1..x + 17` all lie within `0..w`.
                        let skip_n: usize = unsafe {
                            let c_w: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_loadu_si128(
                                    luma_c.as_ptr().add(coord_x - 1).cast(),
                                );
                            let c_m: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_loadu_si128(
                                    luma_c.as_ptr().add(coord_x).cast(),
                                );
                            let c_e: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_loadu_si128(
                                    luma_c.as_ptr().add(coord_x + 1).cast(),
                                );
                            let u_m: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_loadu_si128(
                                    luma_u.as_ptr().add(coord_x).cast(),
                                );
                            let d_m: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_loadu_si128(
                                    luma_d.as_ptr().add(coord_x).cast(),
                                );
                            let lmax: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_max_epu8(
                                    core::arch::x86_64::_mm_max_epu8(
                                        core::arch::x86_64::_mm_max_epu8(c_m, u_m),
                                        core::arch::x86_64::_mm_max_epu8(d_m, c_e),
                                    ),
                                    c_w,
                                );
                            let lmin: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_min_epu8(
                                    core::arch::x86_64::_mm_min_epu8(
                                        core::arch::x86_64::_mm_min_epu8(c_m, u_m),
                                        core::arch::x86_64::_mm_min_epu8(d_m, c_e),
                                    ),
                                    c_w,
                                );
                            let contrast: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_subs_epu8(lmax, lmin);
                            let lt3: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_cmpeq_epi8(
                                    core::arch::x86_64::_mm_subs_epu8(
                                        contrast,
                                        core::arch::x86_64::_mm_set1_epi8(2),
                                    ),
                                    core::arch::x86_64::_mm_setzero_si128(),
                                );
                            let ge3_mask: u32 =
                                (!core::arch::x86_64::_mm_movemask_epi8(lt3) as u32) & 0xFFFF;
                            if ge3_mask == 0 {
                                16
                            } else if (ge3_mask & 0x00FF) == 0 {
                                8
                            } else if (ge3_mask & 0x000F) == 0 {
                                4
                            } else {
                                0
                            }
                        };
                        if skip_n != 0 {
                            let sc_n: usize = (row + coord_x) * 4;
                            let dc_n: usize = dst_off + coord_x * 4;
                            // SAFETY: `skip_n <= 16` and `x + skip_n <= x_end < w`, so `skip_n * 4` bytes stay strictly within this band row.
                            unsafe {
                                dst_ptr
                                    .add(dc_n)
                                    .copy_from_nonoverlapping(src.as_ptr().add(sc_n), skip_n * 4);
                            }
                            coord_x += skip_n;
                            continue;
                        }
                    }
                }
                #[cfg(target_arch = "x86_64")]
                if has_taa && coord_x + 16 <= x_end {
                    let lc_u8: u8 = luma_c[coord_x];
                    if luma_c[coord_x + 4] == lc_u8
                        && luma_u[coord_x] == lc_u8
                        && luma_d[coord_x] == lc_u8
                    {
                        let no_bloom_16: bool = !row_has_bloom || {
                            let t0: usize = (coord_x >> 2).min(bw_max);
                            let t1: usize = (t0 + 1).min(bw_max);
                            let t2: usize = (t0 + 2).min(bw_max);
                            let t3: usize = (t0 + 3).min(bw_max);
                            let t4: usize = ((coord_x + 15) >> 2).min(bw_max);
                            (bloom_row_mask[t0]
                                | bloom_row_mask[t1]
                                | bloom_row_mask[t2]
                                | bloom_row_mask[t3]
                                | bloom_row_mask[t4])
                                == 0
                        };
                        if no_bloom_16 {
                            // SAFETY: `x >= 1` and `x + 16 <= w - 1`, so all 16-byte loads and 1-byte boundaries are in bounds.
                            let flat_16: bool = unsafe {
                                let splat: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_set1_epi8(lc_u8 as i8);
                                let c16: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        luma_c.as_ptr().add(coord_x).cast(),
                                    );
                                let u16_v: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        luma_u.as_ptr().add(coord_x).cast(),
                                    );
                                let d16: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        luma_d.as_ptr().add(coord_x).cast(),
                                    );
                                let eq_all: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_and_si128(
                                        core::arch::x86_64::_mm_and_si128(
                                            core::arch::x86_64::_mm_cmpeq_epi8(c16, splat),
                                            core::arch::x86_64::_mm_cmpeq_epi8(u16_v, splat),
                                        ),
                                        core::arch::x86_64::_mm_cmpeq_epi8(d16, splat),
                                    );
                                core::arch::x86_64::_mm_movemask_epi8(eq_all) == 0xFFFF
                                    && luma_c[coord_x - 1] == lc_u8
                                    && luma_c[coord_x + 16] == lc_u8
                                    && luma_u[coord_x - 1] == lc_u8
                                    && luma_u[coord_x + 16] == lc_u8
                                    && luma_d[coord_x - 1] == lc_u8
                                    && luma_d[coord_x + 16] == lc_u8
                            };
                            if flat_16 {
                                let sc16: usize = (row + coord_x) * 4;
                                let dc16: usize = dst_off + coord_x * 4;
                                // SAFETY: 64-byte range `[dc16..dc16+64]` lies strictly within this band row.
                                unsafe {
                                    dst_ptr
                                        .add(dc16)
                                        .copy_from_nonoverlapping(src.as_ptr().add(sc16), 64);
                                }
                                coord_x += 16;
                                continue;
                            }
                        }
                    }
                }
                #[cfg(not(target_arch = "aarch64"))]
                #[cfg(not(target_arch = "x86_64"))]
                #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
                {
                    let no_bloom_8: bool = coord_x + 8 <= x_end
                        && (!row_has_bloom
                            || (bloom_row_mask[(coord_x >> 2).min(bw_max)] == 0
                                && bloom_row_mask[((coord_x + 4) >> 2).min(bw_max)] == 0
                                && bloom_row_mask[((coord_x + 7) >> 2).min(bw_max)] == 0));
                    if no_bloom_8 {
                        let lc_u8: u8 = luma_c[coord_x];
                        let splat: u64 = (lc_u8 as u64) * 0x0101_0101_0101_0101_u64;
                        // SAFETY: `x >= 1` and `x + 8 <= w - 1`, so all 8-byte unaligned loads and boundary bytes are in bounds.
                        let flat_8: bool = unsafe {
                            let c8: u64 =
                                luma_c.as_ptr().add(coord_x).cast::<u64>().read_unaligned();
                            let u8_w: u64 =
                                luma_u.as_ptr().add(coord_x).cast::<u64>().read_unaligned();
                            let d8: u64 =
                                luma_d.as_ptr().add(coord_x).cast::<u64>().read_unaligned();
                            c8 == splat
                                && u8_w == splat
                                && d8 == splat
                                && luma_c[coord_x - 1] == lc_u8
                                && luma_c[coord_x + 8] == lc_u8
                                && luma_u[coord_x - 1] == lc_u8
                                && luma_u[coord_x + 8] == lc_u8
                                && luma_d[coord_x - 1] == lc_u8
                                && luma_d[coord_x + 8] == lc_u8
                        };
                        if flat_8 {
                            let sc8: usize = (row + coord_x) * 4;
                            let dc8: usize = dst_off + coord_x * 4;
                            // SAFETY: 32-byte range `[dc8..dc8+32]` lies strictly within this band row.
                            unsafe {
                                dst_ptr
                                    .add(dc8)
                                    .copy_from_nonoverlapping(src.as_ptr().add(sc8), 32);
                            }
                            coord_x += 8;
                            continue;
                        }
                    }
                }
                #[cfg(target_arch = "aarch64")]
                if coord_x + 6 <= x_end {
                    let no_bloom_4: bool = !row_has_bloom
                        || (bloom_row_mask[(coord_x >> 2).min(bw_max)]
                            | bloom_row_mask[((coord_x + 3) >> 2).min(bw_max)])
                            == 0;
                    if no_bloom_4 {
                        // SAFETY: `x >= 1` and `x + 6 <= w - 1`, so 8-byte luma loads at `x - 1` and 16-byte RGBA loads at `x - 1` and `x + 1` stay strictly within row bounds.
                        let handled_4: bool = unsafe {
                            let lc_w: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vld1_u8(luma_c.as_ptr().add(coord_x - 1));
                            let lu_w: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vld1_u8(luma_u.as_ptr().add(coord_x - 1));
                            let ld_w: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vld1_u8(luma_d.as_ptr().add(coord_x - 1));
                            let c_mid: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vext_u8::<1>(lc_w, lc_w);
                            let c_east: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vext_u8::<2>(lc_w, lc_w);
                            let u_mid: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vext_u8::<1>(lu_w, lu_w);
                            let d_mid: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vext_u8::<1>(ld_w, ld_w);
                            let lmax: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vmax_u8(
                                core::arch::aarch64::vmax_u8(
                                    core::arch::aarch64::vmax_u8(c_mid, u_mid),
                                    core::arch::aarch64::vmax_u8(d_mid, c_east),
                                ),
                                lc_w,
                            );
                            let lmin: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vmin_u8(
                                core::arch::aarch64::vmin_u8(
                                    core::arch::aarch64::vmin_u8(c_mid, u_mid),
                                    core::arch::aarch64::vmin_u8(d_mid, c_east),
                                ),
                                lc_w,
                            );
                            let contrast_v: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vsub_u8(lmax, lmin);
                            let ge3_mask: u32 = core::arch::aarch64::vget_lane_u32::<0>(
                                core::arch::aarch64::vreinterpret_u32_u8(
                                    core::arch::aarch64::vcge_u8(
                                        contrast_v,
                                        core::arch::aarch64::vdup_n_u8(3),
                                    ),
                                ),
                            );
                            if ge3_mask == 0 {
                                let sc4: usize = (row + coord_x) * 4;
                                let dc4: usize = dst_off + coord_x * 4;
                                if !has_taa {
                                    let px4: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(src.as_ptr().add(sc4));
                                    core::arch::aarch64::vst1q_u8(dst_ptr.add(dc4), px4);
                                } else {
                                    let su_a: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(
                                            src.as_ptr().add((row_up + coord_x - 1) * 4),
                                        );
                                    let su_b: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(
                                            src.as_ptr().add((row_up + coord_x + 1) * 4),
                                        );
                                    let su_m: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vextq_u8::<4>(su_a, su_b);
                                    let sc_a: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(
                                            src.as_ptr().add((row + coord_x - 1) * 4),
                                        );
                                    let sc_b: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(
                                            src.as_ptr().add((row + coord_x + 1) * 4),
                                        );
                                    let sc_m: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vextq_u8::<4>(sc_a, sc_b);
                                    let sd_a: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(
                                            src.as_ptr().add((row_dn + coord_x - 1) * 4),
                                        );
                                    let sd_b: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(
                                            src.as_ptr().add((row_dn + coord_x + 1) * 4),
                                        );
                                    let sd_m: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vextq_u8::<4>(sd_a, sd_b);
                                    let min_u: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vminq_u8(
                                            core::arch::aarch64::vminq_u8(su_a, su_m),
                                            su_b,
                                        );
                                    let max_u: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vmaxq_u8(
                                            core::arch::aarch64::vmaxq_u8(su_a, su_m),
                                            su_b,
                                        );
                                    let min_c: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vminq_u8(
                                            core::arch::aarch64::vminq_u8(sc_a, sc_m),
                                            sc_b,
                                        );
                                    let max_c: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vmaxq_u8(
                                            core::arch::aarch64::vmaxq_u8(sc_a, sc_m),
                                            sc_b,
                                        );
                                    let min_d: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vminq_u8(
                                            core::arch::aarch64::vminq_u8(sd_a, sd_m),
                                            sd_b,
                                        );
                                    let max_d: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vmaxq_u8(
                                            core::arch::aarch64::vmaxq_u8(sd_a, sd_m),
                                            sd_b,
                                        );
                                    let box_min: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vminq_u8(
                                            core::arch::aarch64::vminq_u8(min_u, min_c),
                                            min_d,
                                        );
                                    let box_max: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vmaxq_u8(
                                            core::arch::aarch64::vmaxq_u8(max_u, max_c),
                                            max_d,
                                        );
                                    let hist_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(history.as_ptr().add(sc4));
                                    let hist_c: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vminq_u8(
                                            core::arch::aarch64::vmaxq_u8(hist_v, box_min),
                                            box_max,
                                        );
                                    let w_cur: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vdup_n_u8(164);
                                    let w_his: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vdup_n_u8(92);
                                    let lo_sum: core::arch::aarch64::uint16x8_t =
                                        core::arch::aarch64::vmlal_u8(
                                            core::arch::aarch64::vmull_u8(
                                                core::arch::aarch64::vget_low_u8(sc_m),
                                                w_cur,
                                            ),
                                            core::arch::aarch64::vget_low_u8(hist_c),
                                            w_his,
                                        );
                                    let hi_sum: core::arch::aarch64::uint16x8_t =
                                        core::arch::aarch64::vmlal_u8(
                                            core::arch::aarch64::vmull_u8(
                                                core::arch::aarch64::vget_high_u8(sc_m),
                                                w_cur,
                                            ),
                                            core::arch::aarch64::vget_high_u8(hist_c),
                                            w_his,
                                        );
                                    let blended: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vcombine_u8(
                                            core::arch::aarch64::vrshrn_n_u16::<8>(lo_sum),
                                            core::arch::aarch64::vrshrn_n_u16::<8>(hi_sum),
                                        );
                                    core::arch::aarch64::vst1q_u8(dst_ptr.add(dc4), blended);
                                }
                                true
                            } else {
                                false
                            }
                        };
                        if handled_4 {
                            coord_x += 4;
                            continue;
                        }
                    }
                }
                let lc: i32 = luma_c[coord_x] as i32;
                let ln: i32 = luma_u[coord_x] as i32;
                let ls: i32 = luma_d[coord_x] as i32;
                let le: i32 = luma_c[coord_x + 1] as i32;
                let lw: i32 = luma_c[coord_x - 1] as i32;
                let lmax: i32 = lc.max(ln).max(ls).max(le).max(lw);
                let lmin: i32 = lc.min(ln).min(ls).min(le).min(lw);
                let contrast: i32 = lmax - lmin;
                let dpi_scale: usize = (row + coord_x) * 4;
                let dc: usize = dst_off + coord_x * 4;
                if contrast < 3 {
                    let pix_bloom: bool =
                        row_has_bloom && bloom_row_mask[(coord_x >> 2).min(bw_max)] != 0;
                    if !pix_bloom {
                        if !has_taa {
                            // SAFETY: 4-byte copy within valid `src` and `dst_ptr` row bounds.
                            unsafe {
                                dst_ptr
                                    .add(dc)
                                    .copy_from_nonoverlapping(src.as_ptr().add(dpi_scale), 4);
                            }
                            coord_x += 1;
                            continue;
                        }
                        if contrast == 0 {
                            let lc_u8: u8 = lc as u8;
                            if luma_u[coord_x - 1] == lc_u8
                                && luma_u[coord_x + 1] == lc_u8
                                && luma_d[coord_x - 1] == lc_u8
                                && luma_d[coord_x + 1] == lc_u8
                            {
                                // SAFETY: 4-byte copy within valid `src` and `dst_ptr` row bounds.
                                unsafe {
                                    dst_ptr
                                        .add(dc)
                                        .copy_from_nonoverlapping(src.as_ptr().add(dpi_scale), 4);
                                }
                                coord_x += 1;
                                continue;
                            }
                        }
                    }
                }
                let (geom_edge, run_fxaa): (bool, bool) = if contrast >= 3 {
                    let tid_c: u32 = g_tri_idx[row + coord_x];
                    let edge_v_id: bool = tid_c != g_tri_idx[row_up + coord_x]
                        || tid_c != g_tri_idx[row_dn + coord_x];
                    let edge_h_id: bool = tid_c != g_tri_idx[row + coord_x - 1]
                        || tid_c != g_tri_idx[row + coord_x + 1];
                    let ge: bool = edge_v_id || edge_h_id;
                    (ge, contrast >= 7 || ge)
                } else {
                    (false, false)
                };
                let mut rgb: [i32; 3] = [
                    src[dpi_scale] as i32,
                    src[dpi_scale + 1] as i32,
                    src[dpi_scale + 2] as i32,
                ];
                if run_fxaa {
                    let lnw: i32 = luma[row_up + coord_x - 1] as i32;
                    let lne: i32 = luma[row_up + coord_x + 1] as i32;
                    let lsw: i32 = luma[row_dn + coord_x - 1] as i32;
                    let lse: i32 = luma[row_dn + coord_x + 1] as i32;
                    let edge_h: i32 = (lnw + lne - 2 * ln).abs()
                        + 2 * (lw + le - 2 * lc).abs()
                        + (lsw + lse - 2 * ls).abs();
                    let edge_v: i32 = (lnw + lsw - 2 * lw).abs()
                        + 2 * (ln + ls - 2 * lc).abs()
                        + (lne + lse - 2 * le).abs();
                    let is_horiz: bool = edge_h >= edge_v;
                    let (l_neg, l_pos): (i32, i32) = if is_horiz { (ln, ls) } else { (lw, le) };
                    let grad_neg: i32 = (l_neg - lc).abs();
                    let grad_pos: i32 = (l_pos - lc).abs();
                    let step_sign: i32 = if grad_neg >= grad_pos { -1 } else { 1 };
                    let grad_steep: i32 = grad_neg.max(grad_pos);
                    let l_other: i32 = if step_sign < 0 { l_neg } else { l_pos };
                    let edge_avg_2: i32 = lc + l_other;
                    let grad_thresh_2: i32 = (grad_steep >> 1).max(3);
                    let (perp_dx, perp_dy, tan_dx, tan_dy): (i32, i32, i32, i32) = if is_horiz {
                        (0, step_sign, 1, 0)
                    } else {
                        (step_sign, 0, 0, 1)
                    };
                    let x_i32: i32 = coord_x as i32;
                    let mut dist_neg: i32 = MLAA_MAX_WALK_STEPS as i32;
                    let mut end_neg_delta: i32 = 0;
                    for source_val in 1..=(MLAA_MAX_WALK_STEPS as i32) {
                        let sx: i32 = x_i32 - tan_dx * source_val;
                        let sy: i32 = y_i32 - tan_dy * source_val;
                        let ox: i32 = sx + perp_dx;
                        let oy: i32 = sy + perp_dy;
                        let oob_sx: bool = sx < 0 || sx >= w_i32;
                        let oob_sy: bool = sy < 0 || sy >= h_i32;
                        let oob_ox: bool = ox < 0 || ox >= w_i32;
                        let oob_oy: bool = oy < 0 || oy >= h_i32;
                        let oob_a: bool = oob_sx || oob_sy;
                        let oob_b: bool = oob_ox || oob_oy;
                        if oob_a || oob_b {
                            dist_neg = source_val;
                            break;
                        }
                        let pair_sum: i32 = (luma[(sy as usize) * width_val + (sx as usize)]
                            as i32)
                            + (luma[(oy as usize) * width_val + (ox as usize)] as i32);
                        let delta: i32 = pair_sum - edge_avg_2;
                        if delta.abs() >= grad_thresh_2 {
                            dist_neg = source_val;
                            end_neg_delta = delta;
                            break;
                        }
                    }
                    let mut dist_pos: i32 = MLAA_MAX_WALK_STEPS as i32;
                    let mut end_pos_delta: i32 = 0;
                    for scale_val in 1..=(MLAA_MAX_WALK_STEPS as i32) {
                        let sx: i32 = x_i32 + tan_dx * scale_val;
                        let sy: i32 = y_i32 + tan_dy * scale_val;
                        let ox: i32 = sx + perp_dx;
                        let oy: i32 = sy + perp_dy;
                        let oob_sx: bool = sx < 0 || sx >= w_i32;
                        let oob_sy: bool = sy < 0 || sy >= h_i32;
                        let oob_ox: bool = ox < 0 || ox >= w_i32;
                        let oob_oy: bool = oy < 0 || oy >= h_i32;
                        let oob_a: bool = oob_sx || oob_sy;
                        let oob_b: bool = oob_ox || oob_oy;
                        if oob_a || oob_b {
                            dist_pos = scale_val;
                            break;
                        }
                        let pair_sum: i32 = (luma[(sy as usize) * width_val + (sx as usize)]
                            as i32)
                            + (luma[(oy as usize) * width_val + (ox as usize)] as i32);
                        let delta: i32 = pair_sum - edge_avg_2;
                        if delta.abs() >= grad_thresh_2 {
                            dist_pos = scale_val;
                            end_pos_delta = delta;
                            break;
                        }
                    }
                    let center_lt_avg: bool = (lc * 2) < edge_avg_2;
                    let (closer_dist, closer_delta): (i32, i32) = if dist_neg <= dist_pos {
                        (dist_neg, end_neg_delta)
                    } else {
                        (dist_pos, end_pos_delta)
                    };
                    let good_span: bool = (closer_delta < 0) != center_lt_avg;
                    let span_total: f32 = ((dist_neg + dist_pos).max(1)) as f32;
                    let morph_blend: f32 = if good_span {
                        (0.5 - ((closer_dist as f32) - 0.5).max(0.0) / span_total).clamp(0.0, 0.5)
                    } else {
                        0.0
                    };
                    let avg_8: i32 = ((ln + ls + le + lw) * 2 + lnw + lne + lsw + lse + 6) / 12;
                    let subpix_raw: f32 =
                        (((avg_8 - lc).abs() as f32) / (contrast.max(1) as f32)).clamp(0.0, 1.0);
                    let subpix_s: f32 = subpix_raw * subpix_raw * (3.0 - 2.0 * subpix_raw);
                    let subpix_blend: f32 =
                        subpix_s * subpix_s * if geom_edge { 0.78 } else { 0.52 };
                    let final_blend: f32 = morph_blend.max(subpix_blend).clamp(0.0, 0.78);
                    let blend_q8: i32 = (final_blend * 256.0).round() as i32;
                    if blend_q8 > 0 {
                        let nx: usize = (x_i32 + perp_dx).clamp(0, w_i32 - 1) as usize;
                        let ny: usize = (y_i32 + perp_dy).clamp(0, h_i32 - 1) as usize;
                        let n_sc: usize = (ny * width_val + nx) * 4;
                        let keep_q8: i32 = 256 - blend_q8;
                        for ch in 0..3 {
                            rgb[ch] =
                                ((rgb[ch] * keep_q8 + (src[n_sc + ch] as i32) * blend_q8 + 128)
                                    >> 8)
                                    .clamp(0, 255);
                        }
                    }
                }
                if has_taa {
                    let flat_3x3: bool = if contrast == 0 {
                        let lc_u8: u8 = lc as u8;
                        let diag_top: bool = luma[row_up + coord_x - 1] == lc_u8
                            && luma[row_up + coord_x + 1] == lc_u8;
                        let diag_bot: bool = luma[row_dn + coord_x - 1] == lc_u8
                            && luma[row_dn + coord_x + 1] == lc_u8;
                        diag_top && diag_bot
                    } else {
                        false
                    };
                    if !flat_3x3 {
                        let hr: i32 = history[dpi_scale] as i32;
                        let hg: i32 = history[dpi_scale + 1] as i32;
                        let hb: i32 = history[dpi_scale + 2] as i32;
                        let diff_rg: bool = hr != rgb[0] || hg != rgb[1];
                        if diff_rg || hb != rgb[2] {
                            #[cfg(target_arch = "aarch64")]
                            let (r_min, r_max, g_min, g_max, b_min, b_max): (
                                i32,
                                i32,
                                i32,
                                i32,
                                i32,
                                i32,
                            ) = {
                                // SAFETY: `x >= 1`, `x + 1 < w`, `y >= 1`, `y + 1 < h`, so every 4-byte pixel offset lies inside `src`.
                                unsafe {
                                    let c_word: u32 = u32::from_le_bytes([
                                        rgb[0] as u8,
                                        rgb[1] as u8,
                                        rgb[2] as u8,
                                        255,
                                    ]);
                                    let c_v: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vreinterpret_u8_u32(
                                            core::arch::aarch64::vdup_n_u32(c_word),
                                        );
                                    let p0: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row_up + coord_x - 1) * 4);
                                    let p1: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row_up + coord_x) * 4);
                                    let p2: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row_up + coord_x + 1) * 4);
                                    let p3: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row + coord_x - 1) * 4);
                                    let p4: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row + coord_x + 1) * 4);
                                    let p5: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row_dn + coord_x - 1) * 4);
                                    let p6: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row_dn + coord_x) * 4);
                                    let p7: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row_dn + coord_x + 1) * 4);
                                    let lo_a: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmin_u8(
                                            core::arch::aarch64::vmin_u8(p0, p1),
                                            core::arch::aarch64::vmin_u8(p2, p3),
                                        );
                                    let lo_b: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmin_u8(
                                            core::arch::aarch64::vmin_u8(p4, p5),
                                            core::arch::aarch64::vmin_u8(p6, p7),
                                        );
                                    let v_min: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmin_u8(
                                            core::arch::aarch64::vmin_u8(lo_a, lo_b),
                                            c_v,
                                        );
                                    let hi_a: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmax_u8(
                                            core::arch::aarch64::vmax_u8(p0, p1),
                                            core::arch::aarch64::vmax_u8(p2, p3),
                                        );
                                    let hi_b: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmax_u8(
                                            core::arch::aarch64::vmax_u8(p4, p5),
                                            core::arch::aarch64::vmax_u8(p6, p7),
                                        );
                                    let v_max: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmax_u8(
                                            core::arch::aarch64::vmax_u8(hi_a, hi_b),
                                            c_v,
                                        );
                                    let min_u32: u32 = core::arch::aarch64::vget_lane_u32::<0>(
                                        core::arch::aarch64::vreinterpret_u32_u8(v_min),
                                    );
                                    let max_u32: u32 = core::arch::aarch64::vget_lane_u32::<0>(
                                        core::arch::aarch64::vreinterpret_u32_u8(v_max),
                                    );
                                    let min_b: [u8; 4] = min_u32.to_le_bytes();
                                    let max_b: [u8; 4] = max_u32.to_le_bytes();
                                    (
                                        min_b[0] as i32,
                                        max_b[0] as i32,
                                        min_b[1] as i32,
                                        max_b[1] as i32,
                                        min_b[2] as i32,
                                        max_b[2] as i32,
                                    )
                                }
                            };
                            #[cfg(not(target_arch = "aarch64"))]
                            let (r_min, r_max, g_min, g_max, b_min, b_max): (
                                i32,
                                i32,
                                i32,
                                i32,
                                i32,
                                i32,
                            ) = {
                                let offsets: [usize; 8] = [
                                    (row_up + coord_x - 1) * 4,
                                    (row_up + coord_x) * 4,
                                    (row_up + coord_x + 1) * 4,
                                    (row + coord_x - 1) * 4,
                                    (row + coord_x + 1) * 4,
                                    (row_dn + coord_x - 1) * 4,
                                    (row_dn + coord_x) * 4,
                                    (row_dn + coord_x + 1) * 4,
                                ];
                                let mut r_lo: i32 = rgb[0];
                                let mut r_hi: i32 = rgb[0];
                                let mut g_lo: i32 = rgb[1];
                                let mut g_hi: i32 = rgb[1];
                                let mut b_lo: i32 = rgb[2];
                                let mut b_hi: i32 = rgb[2];
                                for off in offsets.into_iter() {
                                    let vr: i32 = src[off] as i32;
                                    let vg: i32 = src[off + 1] as i32;
                                    let vb: i32 = src[off + 2] as i32;
                                    r_lo = r_lo.min(vr);
                                    r_hi = r_hi.max(vr);
                                    g_lo = g_lo.min(vg);
                                    g_hi = g_hi.max(vg);
                                    b_lo = b_lo.min(vb);
                                    b_hi = b_hi.max(vb);
                                }
                                (r_lo, r_hi, g_lo, g_hi, b_lo, b_hi)
                            };
                            let hr_c: i32 = hr.clamp(r_min, r_max);
                            let hg_c: i32 = hg.clamp(g_min, g_max);
                            let hb_c: i32 = hb.clamp(b_min, b_max);
                            rgb[0] = ((rgb[0] * 164 + hr_c * 92 + 128) >> 8).clamp(0, 255);
                            rgb[1] = ((rgb[1] * 164 + hg_c * 92 + 128) >> 8).clamp(0, 255);
                            rgb[2] = ((rgb[2] * 164 + hb_c * 92 + 128) >> 8).clamp(0, 255);
                        }
                    }
                }
                if row_has_bloom {
                    let bx0: usize = (coord_x >> 2).min(bw_max);
                    if bloom_row_mask[bx0] != 0 {
                        let tx: f32 = ((coord_x & 3) as f32) * 0.25;
                        let bl: [f32; 3] = Self::sample_bloom_bilinear_row(
                            bloom,
                            (bloom_r0, bloom_r1, bw_max),
                            (bx0, tx, ty),
                        );
                        rgb[0] = (rgb[0] + (bl[0] * 64.0) as i32).min(255);
                        rgb[1] = (rgb[1] + (bl[1] * 64.0) as i32).min(255);
                        rgb[2] = (rgb[2] + (bl[2] * 64.0) as i32).min(255);
                    }
                }
                // SAFETY: `dc + 4 <= band_rows * row_bytes` and `[u8; 4]` has alignment 1.
                unsafe {
                    dst_ptr.add(dc).cast::<[u8; 4]>().write([
                        rgb[0] as u8,
                        rgb[1] as u8,
                        rgb[2] as u8,
                        255,
                    ]);
                }
                coord_x += 1;
            }
        }
    }

    /// Projects, culls, clips, and builds screen-space setup records for one frustum-visible object with smooth 3-vertex normal averaging.
    ///
    /// # Arguments
    ///
    /// - `&GeomPassContext<'_>` - Immutable per-frame frustum, Hi-Z, camera, and sky parameters.
    /// - `usize` - Index inside `visible_scratch` for Hi-Z pre-pass flag lookup.
    /// - `f32` - Squared distance from camera to object bounds center.
    /// - `usize` - Object index inside `ctx.objects`.
    /// - `&mut GeomPassOut<'_>` - Mutable per-chunk or sequential geometry output buffers and counters.
    fn process_visible_object_geom(
        ctx: &GeomPassContext<'_>,
        vis_slot: usize,
        dist_sq: f32,
        obj_idx: usize,
        out: &mut GeomPassOut<'_>,
    ) {
        let obj: &SceneObject3D = &ctx.objects[obj_idx];
        if ctx.hiz_active && ctx.hiz_occluder_flags[vis_slot] == 0 {
            let obj_bounds: AxisAlignedBox3D = obj.get_world_bounds();
            let area_px: f32 = HiZPyramid::projected_screen_area_px(
                obj_bounds,
                &ctx.view_proj,
                ctx.w_f,
                ctx.h_f,
                ctx.near_plane,
            );
            if area_px < NANITE_MIN_SCREEN_AREA_PX
                || ctx
                    .hiz_pyramid
                    .is_bounds_occluded(obj_bounds, &ctx.view_proj, ctx.near_plane)
            {
                out.hiz_culled_objects += 1;
                return;
            }
        }
        let Some(chain) = ctx.mesh_lib.get(obj.get_mesh_id()) else {
            return;
        };
        out.visible_objects += 1;
        if let Some(unique_set) = out.unique_meshes.as_deref_mut() {
            let _: bool = unique_set.insert(obj.get_mesh_id());
        } else if let Some(mesh_ids) = out.mesh_ids.as_deref_mut() {
            mesh_ids.push(obj.get_mesh_id());
        }
        let dist: f32 = dist_sq.sqrt();
        let obj_radius: f32 = obj.get_world_bounds().radius();
        let (mesh, lod_idx): (&Mesh3D, usize) =
            chain.select_screen_error(dist, obj_radius, ctx.focal_px, ctx.lod_bias);
        if lod_idx > 0 {
            out.lod_simplified_objects += 1;
        }
        let transform_val: Transform3D = obj.get_transform();
        let model_mat4: Mat4 = transform_val.to_mat4();
        let mvp_mat4: Mat4 = ctx.view_proj.mul(model_mat4);
        let normal_mat3: [Vec3; 3] = transform_val.normal_mat3();
        let tr_scale: Vec3 = transform_val.get_scale();
        let det_scale: f32 = tr_scale.get_x() * tr_scale.get_y() * tr_scale.get_z();
        let cull_backface: bool = mesh.get_is_closed() && det_scale > 0.0;
        let mat: PbrMaterial = obj.get_material();
        let mat_base: Vec3 = mat.get_base_color();
        let mat_emissive: Vec3 = mat.get_emissive();
        let mat_refl: f32 = mat.get_reflectivity();
        let metallic: f32 = mat.get_metallic();
        let rough: f32 = mat.get_roughness();
        let alpha: f32 = (rough * rough).max(0.018);
        let alpha2: f32 = alpha * alpha;
        let f0: Vec3 = Vec3::splat(0.04).lerp(mat_base, metallic);
        let diffuse_scale: f32 = 1.0 - metallic;
        let do_refl: bool = ctx.use_rt_refl && mat_refl > 0.25;
        let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
        let indices: &[[u32; 3]] = mesh.get_indices().as_slice();
        let meshlets: &[Meshlet3D] = mesh.get_meshlets().as_slice();
        out.cluster_ranges.clear();
        if meshlets.len() > 1 && ctx.frustum_on {
            for mlet in meshlets.iter() {
                let wb: AxisAlignedBox3D = model_mat4.transform_bounds(mlet.get_bounds());
                if !ctx.frustum.intersects_bounds(&wb) {
                    out.meshlets_culled += 1;
                    continue;
                }
                if ctx.hiz_active
                    && ctx.hiz_occluder_flags[vis_slot] == 0
                    && ctx
                        .hiz_pyramid
                        .is_bounds_occluded(wb, &ctx.view_proj, ctx.near_plane)
                {
                    out.meshlets_culled += 1;
                    continue;
                }
                let cutoff: f32 = mlet.get_cone_cutoff();
                if cull_backface && cutoff > 0.05 {
                    let world_axis: Vec3 =
                        Mat4::transform_normal_with_basis(mlet.get_cone_axis(), normal_mat3);
                    let v_cam: Vec3 = wb.center().sub(ctx.cam_pos);
                    let v_len: f32 = v_cam.length();
                    let sin_alpha: f32 = (1.0 - cutoff * cutoff).max(0.0).sqrt();
                    if v_cam.dot(world_axis) > v_len * sin_alpha + wb.radius() {
                        out.meshlets_culled += 1;
                        continue;
                    }
                }
                out.meshlets_drawn += 1;
                let s0: usize = mlet.get_first_tri() as usize;
                let s1: usize = (s0 + (mlet.get_tri_count() as usize)).min(indices.len());
                out.cluster_ranges.push((s0, s1));
            }
        } else {
            out.meshlets_drawn += meshlets.len().max(1);
            out.cluster_ranges.push((0, indices.len()));
        }
        if out.cluster_ranges.is_empty() {
            return;
        }
        out.projected_verts.clear();
        out.projected_verts.reserve(verts.len());
        for item_val in verts.iter() {
            let lp: Vec3 = item_val.get_position();
            let cp: [f32; 4] = mvp_mat4.mul_point4(lp);
            let wp: Vec3 = model_mat4.mul_point3(lp);
            out.projected_verts.push((cp, wp));
        }
        let vert_count: usize = out.projected_verts.len();
        for &(tri_start, tri_end) in out.cluster_ranges.iter() {
            for tri in indices[tri_start..tri_end].iter() {
                let (i0, i1, i2): (usize, usize, usize) =
                    (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                let oob_01: bool = i0 >= vert_count || i1 >= vert_count;
                if oob_01 || i2 >= vert_count {
                    continue;
                }
                let (c0, wp0): ([f32; 4], Vec3) = out.projected_verts[i0];
                let (c1, wp1): ([f32; 4], Vec3) = out.projected_verts[i1];
                let (c2, wp2): ([f32; 4], Vec3) = out.projected_verts[i2];
                if c0[3] < ctx.near_plane && c1[3] < ctx.near_plane && c2[3] < ctx.near_plane {
                    continue;
                }
                let out_l: bool = c0[0] < -c0[3] && c1[0] < -c1[3] && c2[0] < -c2[3];
                let out_r: bool = c0[0] > c0[3] && c1[0] > c1[3] && c2[0] > c2[3];
                let out_b: bool = c0[1] < -c0[3] && c1[1] < -c1[3] && c2[1] < -c2[3];
                let out_t: bool = c0[1] > c0[3] && c1[1] > c1[3] && c2[1] > c2[3];
                let out_x: bool = out_l || out_r;
                let out_y: bool = out_b || out_t;
                if out_x || out_y {
                    continue;
                }
                let (clipped_tris, clipped_count): ([([f32; 4], Vec3); 6], usize) = if c0[3]
                    >= ctx.near_plane
                    && c1[3] >= ctx.near_plane
                    && c2[3] >= ctx.near_plane
                {
                    (
                        [
                            (c0, wp0),
                            (c1, wp1),
                            (c2, wp2),
                            ([0.0; 4], Vec3::zero()),
                            ([0.0; 4], Vec3::zero()),
                            ([0.0; 4], Vec3::zero()),
                        ],
                        1,
                    )
                } else {
                    Self::clip_triangle_near((c0, wp0), (c1, wp1), (c2, wp2), ctx.near_plane)
                };
                if clipped_count == 0 {
                    continue;
                }
                let mut cached_wn: Option<Vec3> = None;
                for ci in 0..clipped_count {
                    let base_ci: usize = ci * 3;
                    let (tc0, tw0): ([f32; 4], Vec3) = clipped_tris[base_ci];
                    let (tc1, tw1): ([f32; 4], Vec3) = clipped_tris[base_ci + 1];
                    let (tc2, tw2): ([f32; 4], Vec3) = clipped_tris[base_ci + 2];
                    let inv_w0: f32 = 1.0 / tc0[3];
                    let inv_w1: f32 = 1.0 / tc1[3];
                    let inv_w2: f32 = 1.0 / tc2[3];
                    let sx0: f32 = (tc0[0] * inv_w0 * 0.5 + 0.5) * ctx.w_f + ctx.jitter_x;
                    let sy0: f32 = (0.5 - tc0[1] * inv_w0 * 0.5) * ctx.h_f + ctx.jitter_y;
                    let sx1: f32 = (tc1[0] * inv_w1 * 0.5 + 0.5) * ctx.w_f + ctx.jitter_x;
                    let sy1: f32 = (0.5 - tc1[1] * inv_w1 * 0.5) * ctx.h_f + ctx.jitter_y;
                    let sx2: f32 = (tc2[0] * inv_w2 * 0.5 + 0.5) * ctx.w_f + ctx.jitter_x;
                    let sy2: f32 = (0.5 - tc2[1] * inv_w2 * 0.5) * ctx.h_f + ctx.jitter_y;
                    let area: f32 = (sx1 - sx0) * (sy2 - sy0) - (sy1 - sy0) * (sx2 - sx0);
                    if cull_backface {
                        if area >= -0.25 {
                            continue;
                        }
                    } else if area.abs() < 0.25 {
                        continue;
                    }
                    let min_x: i32 = (sx0.min(sx1).min(sx2).floor() as i32).max(0);
                    let max_x: i32 = (sx0.max(sx1).max(sx2).ceil() as i32).min(ctx.w_max_i);
                    let min_y: i32 = (sy0.min(sy1).min(sy2).floor() as i32).max(0);
                    let max_y: i32 = (sy0.max(sy1).max(sy2).ceil() as i32).min(ctx.h_max_i);
                    if min_x > max_x || min_y > max_y {
                        continue;
                    }
                    let wn: Vec3 = match cached_wn {
                        Some(item_count) => item_count,
                        None => {
                            let n_avg_local: Vec3 = verts[i0]
                                .get_normal()
                                .add(verts[i1].get_normal())
                                .add(verts[i2].get_normal());
                            let n_local: Vec3 = if n_avg_local.length_sq() > 1.0e-6 {
                                n_avg_local.normalize()
                            } else {
                                verts[i0].get_normal()
                            };
                            let computed: Vec3 =
                                Mat4::transform_normal_with_basis(n_local, normal_mat3);
                            cached_wn = Some(computed);
                            computed
                        }
                    };
                    let tri_id: u32 = out.shaded_tris.len() as u32;
                    let shade_n: Vec3 = if cull_backface {
                        wn
                    } else {
                        let tri_center: Vec3 = tw0.add(tw1).add(tw2).scale(1.0 / 3.0);
                        let tri_view: Vec3 = ctx.cam_pos.sub(tri_center);
                        if wn.dot(tri_view) < 0.0 {
                            wn.scale(-1.0)
                        } else {
                            wn
                        }
                    };
                    let n_dot_l: f32 = shade_n.dot(ctx.sun_dir).max(0.0);
                    let ambient_sky: Vec3 = ctx.sky_horizon.lerp(
                        ctx.sky_zenith,
                        (shade_n.get_y() * 0.5 + 0.5).clamp(0.0, 1.0),
                    );
                    out.shaded_tris.push(GShadeTri {
                        shade_n,
                        mat_base,
                        mat_emissive,
                        ambient_sky,
                        f0,
                        n_dot_l,
                        alpha2,
                        diffuse_scale,
                        mat_refl,
                        metallic,
                        do_refl,
                        surface_detail: mat.get_surface_detail(),
                    });
                    let inv_area: f32 = 1.0 / area;
                    let dw0_dx: f32 = (sy1 - sy2) * inv_area;
                    let dw1_dx: f32 = (sy2 - sy0) * inv_area;
                    let dw2_dx: f32 = -(dw0_dx + dw1_dx);
                    let dw0_dy: f32 = (sx2 - sx1) * inv_area;
                    let dw1_dy: f32 = (sx0 - sx2) * inv_area;
                    let dw2_dy: f32 = -(dw0_dy + dw1_dy);
                    let d_inv_w_dx: f32 = dw0_dx * inv_w0 + dw1_dx * inv_w1 + dw2_dx * inv_w2;
                    let d_inv_w_dy: f32 = dw0_dy * inv_w0 + dw1_dy * inv_w1 + dw2_dy * inv_w2;
                    let neg_inv_slopes: [f32; 3] = [
                        if dw0_dx.abs() > 1e-9 {
                            -1.0 / dw0_dx
                        } else {
                            0.0
                        },
                        if dw1_dx.abs() > 1e-9 {
                            -1.0 / dw1_dx
                        } else {
                            0.0
                        },
                        if dw2_dx.abs() > 1e-9 {
                            -1.0 / dw2_dx
                        } else {
                            0.0
                        },
                    ];
                    let slopes: [f32; 3] = [dw0_dx, dw1_dx, dw2_dx];
                    let span_max: i32 = max_x - min_x;
                    let fx_start: f32 = (min_x as f32) + 0.5;
                    let fy_start: f32 = (min_y as f32) + 0.5;
                    let w0_row: f32 = ((sx1 - fx_start) * (sy2 - fy_start)
                        - (sy1 - fy_start) * (sx2 - fx_start))
                        * inv_area;
                    let w1_row: f32 = ((sx2 - fx_start) * (sy0 - fy_start)
                        - (sy2 - fy_start) * (sx0 - fx_start))
                        * inv_area;
                    let w2_row: f32 = 1.0 - w0_row - w1_row;
                    let inv_w_row: f32 = w0_row * inv_w0 + w1_row * inv_w1 + w2_row * inv_w2;
                    out.raster_tris.push(RasterTri2D {
                        min_y,
                        max_y,
                        min_x,
                        span_max,
                        tri_id,
                        slopes,
                        neg_inv_slopes,
                        dw_dy: [dw0_dy, dw1_dy, dw2_dy],
                        w_start: [w0_row, w1_row, w2_row],
                        inv_w_start: inv_w_row,
                        d_inv_w_dx,
                        d_inv_w_dy,
                    });
                }
            }
        }
    }

    /// Renders `world` at runtime-configured `quality` directly into `out_pixels` without zero-filling, returning internal `(width, height)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `&mut World3D` - Open-world 3D scene graph.
    /// - `u32` - Target viewport width in logical pixels.
    /// - `u32` - Target viewport height in logical pixels.
    /// - `&RenderQualityConfig` - Live runtime quality, resolution scale, LOD, and ray-tracing settings.
    /// - `&mut Vec<u8>` - Destination RGBA8 byte buffer resized without zero-fill and populated completely.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Internal rasterized framebuffer `(width, height)`.
    fn render_world_into_vec(
        &mut self,
        world: &mut World3D,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
        out_pixels: &mut Vec<u8>,
    ) -> (u32, u32) {
        let scale: f32 = quality.get_resolution_scale().clamp(0.40, 4.0);
        #[cfg(target_arch = "wasm32")]
        let (span_width, span_height): (u32, u32) = {
            let raw_w: f32 = (viewport_w as f32).max(160.0) * scale;
            let raw_h: f32 = (viewport_h as f32).max(144.0) * scale;
            let max_pixels: f32 = if scale > 1.05 {
                960.0 * 540.0
            } else {
                720.0 * 405.0
            };
            let area_scale: f32 = (max_pixels / (raw_w * raw_h).max(1.0)).sqrt().min(1.0);
            (
                ((raw_w * area_scale).round() as u32).clamp(240, 960),
                ((raw_h * area_scale).round() as u32).clamp(144, 540),
            )
        };
        #[cfg(not(target_arch = "wasm32"))]
        let (span_width, span_height): (u32, u32) = (
            (((viewport_w as f32) * scale).round() as u32).clamp(240, 3840),
            (((viewport_h as f32) * scale).round() as u32).clamp(144, 2160),
        );
        let w_usize: usize = span_width as usize;
        let h_usize: usize = span_height as usize;
        let pixel_count: usize = w_usize * h_usize;
        let border_width: usize = w_usize.div_ceil(4);
        let bh: usize = h_usize.div_ceil(4);
        if self.get_width() != span_width || self.get_height() != span_height {
            self.set_width(span_width);
            self.set_height(span_height);
            let Self {
                color_buffer,
                depth_buffer,
                g_tri_idx,
                luma_buffer,
                has_taa_history,
                has_probe_history,
                ..
            } = self;
            color_buffer.resize(pixel_count * 4, 0);
            depth_buffer.resize(pixel_count, 0.0);
            g_tri_idx.resize(pixel_count, u32::MAX);
            luma_buffer.resize(pixel_count, 0);
            *has_taa_history = false;
            *has_probe_history = false;
        }
        let rt_mode: RayTracingMode = quality.get_ray_tracing();
        if rt_mode != RayTracingMode::Off
            && (world.get_bvh_dirty()
                || world.get_dynamic_bvh_dirty()
                || (world.get_bvh().is_empty() && !world.get_objects().is_empty()))
        {
            world.ensure_bvh();
        }
        let sun: DirectionalLight3D = world.get_sun();
        let cam: Camera3D = world.get_camera();
        let aspect: f32 = (span_width as f32) / (span_height as f32).max(1.0);
        let matrix_value: Mat4 = cam.view_projection(aspect);
        let frustum: Frustum3D = Frustum3D::from_view_proj(&matrix_value);
        let cam_fwd: Vec3 = cam.forward();
        let cam_right: Vec3 = cam.right();
        let cam_up: Vec3 = cam_right.cross(cam_fwd).normalize();
        let half_h: f32 = (cam.get_fov_deg().to_radians() * 0.5).tan();
        let half_w: f32 = half_h * aspect;
        let focal_px: f32 = (span_height as f32) * 0.5 / half_h.max(0.05);
        let draw_dist_sq: f32 = quality.get_draw_distance() * quality.get_draw_distance();
        let frustum_on: bool = quality.get_frustum_culling();
        let chunk_on: bool = quality.get_chunk_streaming();
        let lod_bias: f32 = quality.get_lod_bias();
        let aa_mode: AntiAliasingMode = quality.get_anti_aliasing();
        let mut visible_objects: usize = 0;
        let mut culled_objects: usize = 0;
        let mut lod_simplified_objects: usize = 0;
        let mut meshlets_drawn: usize = 0;
        let mut meshlets_culled: usize = 0;
        let mut hiz_culled_objects: usize = 0;
        let use_vsm: bool = quality.get_virtual_shadow_maps() && rt_mode == RayTracingMode::Off;
        if use_vsm {
            let Self {
                virtual_shadow_map, ..
            } = self;
            virtual_shadow_map.update_from_world(world);
        }
        let has_world_local_lights: bool = quality.get_clustered_lighting()
            && (!world.get_point_lights().is_empty() || !world.get_spot_lights().is_empty());
        let active_local_lights: usize = if has_world_local_lights {
            let Self { light_clusters, .. } = self;
            light_clusters.build_clusters(
                &cam,
                aspect,
                world.get_point_lights().as_slice(),
                world.get_spot_lights().as_slice(),
            );
            light_clusters.get_active_light_count()
        } else {
            0
        };
        let rt_stride_bias: usize = self.get_rt_stride_bias().min(2);
        let static_bvh: &Bvh3D = world.get_bvh();
        let dyn_instances: &[DynamicRayInstance] = world.dynamic_instances.as_slice();
        let local_bvhs: &[Option<Bvh3D>] = world.mesh_local_bvhs.as_slice();
        let total_bvh_nodes: usize = world.total_bvh_nodes();
        let world_rev: u64 = world.get_world_revision();
        let quality_fp: u64 = Self::quality_fingerprint(viewport_w, viewport_h, quality);
        let objects: &[SceneObject3D] = world.get_objects().as_slice();
        let mesh_lib: &[MeshLodChain] = world.get_mesh_library().as_slice();
        let cam_pos: Vec3 = cam.get_position();
        let sun_dir: Vec3 = sun.get_direction();
        let sky_horizon: Vec3 = sun.get_sky_horizon();
        let sky_zenith: Vec3 = sun.get_sky_zenith();
        let use_rt_refl: bool = matches!(
            rt_mode,
            RayTracingMode::ShadowsAndReflections | RayTracingMode::FullPathTracedGi
        );
        let base_rt_step: usize = if rt_mode == RayTracingMode::Off {
            0
        } else if cfg!(target_arch = "wasm32") {
            if w_usize >= 440 {
                7
            } else if w_usize >= 300 {
                6
            } else {
                4
            }
        } else if w_usize >= 780 {
            6
        } else if w_usize >= 460 {
            5
        } else if w_usize >= 300 {
            4
        } else {
            2
        };
        let rt_step: usize = if base_rt_step > 0 {
            (base_rt_step + rt_stride_bias).min(8)
        } else {
            0
        };
        let gw: usize = if rt_step > 0 {
            w_usize.div_ceil(rt_step)
        } else {
            0
        };
        let gh: usize = if rt_step > 0 {
            h_usize.div_ceil(rt_step)
        } else {
            0
        };
        let tile_px: usize = ENGINE3D_TILE_MAX_PX
            .checked_div(rt_step)
            .map_or(ENGINE3D_TILE_MAX_PX, |entry_index: usize| {
                entry_index.max(1) * rt_step
            });
        let tiles_x: usize = w_usize.div_ceil(tile_px);
        let tiles_y: usize = h_usize.div_ceil(tile_px);
        let total_tiles: usize = tiles_x * tiles_y;
        let Self {
            color_buffer,
            aa_buffer,
            depth_buffer,
            g_tri_idx,
            luma_buffer,
            shaded_tris,
            rt_probes,
            prev_rt_probes,
            has_probe_history,
            prev_probe_gw,
            prev_probe_gh,
            prev_probe_rt_mode,
            prev_sun_dir,
            rt_probes_wide_denoised,
            bloom_a,
            bloom_b,
            bloom_tile_active,
            visible_scratch,
            cluster_ranges_scratch,
            projected_verts_scratch,
            unique_meshes_scratch,
            raster_tris_scratch,
            tile_counts_scratch,
            tile_offsets_scratch,
            tile_cursors_scratch,
            tile_tri_indices_scratch,
            has_taa_history,
            prev_vp_m0,
            prev_view_proj,
            has_prev_vp,
            prev_render_dims,
            prev_rt_step,
            hiz_pyramid,
            hiz_occluder_flags_scratch,
            lumen_cache,
            light_clusters,
            virtual_shadow_map,
            tsr_upscaler,
            tsr_internal_scratch,
            geom_chunks_scratch,
            adapted_exposure,
            frame_index,
            ..
        } = self;
        let cur_frame_idx: usize = *frame_index as usize;
        let (jitter_x, jitter_y): (f32, f32) =
            if matches!(aa_mode, AntiAliasingMode::Taa | AntiAliasingMode::Tsr) {
                HALTON_JITTER_8[cur_frame_idx & 7]
            } else {
                (0.0, 0.0)
            };
        *frame_index = frame_index.wrapping_add(1);
        visible_scratch.clear();
        if visible_scratch.capacity() < objects.len() {
            visible_scratch.reserve(objects.len() - visible_scratch.capacity());
        }
        unique_meshes_scratch.clear();
        if unique_meshes_scratch.capacity() < mesh_lib.len() {
            unique_meshes_scratch.reserve(mesh_lib.len() - unique_meshes_scratch.capacity());
        }
        if shaded_tris.capacity() < 4_096 {
            shaded_tris.reserve(4_096 - shaded_tris.capacity());
        }
        if raster_tris_scratch.capacity() < 4_096 {
            raster_tris_scratch.reserve(4_096 - raster_tris_scratch.capacity());
        }
        if tile_tri_indices_scratch.capacity() < total_tiles.saturating_mul(64) {
            let need: usize = total_tiles.saturating_mul(64);
            tile_tri_indices_scratch.reserve(need - tile_tri_indices_scratch.capacity());
        }
        for (obj_idx, obj) in objects.iter().enumerate() {
            let bounds: AxisAlignedBox3D = obj.get_world_bounds();
            let dist_sq: f32 = bounds.center().sub(cam_pos).length_sq();
            if chunk_on && dist_sq > draw_dist_sq {
                culled_objects += 1;
                continue;
            }
            if frustum_on && !frustum.intersects_bounds(&bounds) {
                culled_objects += 1;
                continue;
            }
            visible_scratch.push((dist_sq, obj_idx));
        }
        visible_scratch.sort_unstable_by(|alpha_val: &(f32, usize), blue_val: &(f32, usize)| {
            alpha_val.0.total_cmp(&blue_val.0)
        });
        shaded_tris.clear();
        raster_tris_scratch.clear();
        let near_plane: f32 = cam.get_near().max(0.15);
        let w_f: f32 = span_width as f32;
        let h_f: f32 = span_height as f32;
        let w_max_i: i32 = (span_width as i32) - 1;
        let h_max_i: i32 = (span_height as i32) - 1;
        let hiz_active: bool = quality.get_occlusion_culling() && visible_scratch.len() >= 48;
        if hiz_active {
            hiz_pyramid.ensure_dimensions(w_usize, h_usize);
            hiz_pyramid.clear_for_prepass();
            hiz_occluder_flags_scratch.clear();
            hiz_occluder_flags_scratch.resize(visible_scratch.len(), 0);
            let mut stamped_occluders: usize = 0;
            let mut stamped_tris: usize = 0;
            for (vis_slot, &(dist_sq, obj_idx)) in visible_scratch.iter().enumerate() {
                if stamped_occluders >= HIZ_MAX_PREPASS_OCCLUDERS
                    || stamped_tris >= HIZ_MAX_OCCLUDER_TRIS
                {
                    break;
                }
                if dist_sq < 16.0 {
                    continue;
                }
                let obj: &SceneObject3D = &objects[obj_idx];
                if !obj.get_ray_trace_caster() || obj.get_world_bounds().radius() < 4.0 {
                    continue;
                }
                let Some(chain) = mesh_lib.get(obj.get_mesh_id()) else {
                    continue;
                };
                let Some(mesh) = chain.get_levels().first() else {
                    continue;
                };
                let indices: &[[u32; 3]] = mesh.get_indices().as_slice();
                let invalid_occ: bool = !mesh.get_is_closed() || indices.is_empty();
                if invalid_occ || indices.len() > 24 {
                    continue;
                }
                let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
                let mvp_occ: Mat4 = matrix_value.mul(obj.get_transform().to_mat4());
                projected_verts_scratch.clear();
                projected_verts_scratch.reserve(verts.len());
                for item_val in verts.iter() {
                    let cp: [f32; 4] = mvp_occ.mul_point4(item_val.get_position());
                    projected_verts_scratch.push((cp, Vec3::zero()));
                }
                let vlen: usize = projected_verts_scratch.len();
                for tri in indices.iter() {
                    let (i0, i1, i2): (usize, usize, usize) =
                        (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    let out_01: bool = i0 >= vlen || i1 >= vlen;
                    if out_01 || i2 >= vlen {
                        continue;
                    }
                    let c0: [f32; 4] = projected_verts_scratch[i0].0;
                    let c1: [f32; 4] = projected_verts_scratch[i1].0;
                    let c2: [f32; 4] = projected_verts_scratch[i2].0;
                    let clipped_01: bool = c0[3] < near_plane || c1[3] < near_plane;
                    if clipped_01 || c2[3] < near_plane {
                        continue;
                    }
                    let iw0: f32 = 1.0 / c0[3];
                    let iw1: f32 = 1.0 / c1[3];
                    let iw2: f32 = 1.0 / c2[3];
                    let sx0: f32 = (c0[0] * iw0 * 0.5 + 0.5) * w_f;
                    let sy0: f32 = (0.5 - c0[1] * iw0 * 0.5) * h_f;
                    let sx1: f32 = (c1[0] * iw1 * 0.5 + 0.5) * w_f;
                    let sy1: f32 = (0.5 - c1[1] * iw1 * 0.5) * h_f;
                    let sx2: f32 = (c2[0] * iw2 * 0.5 + 0.5) * w_f;
                    let sy2: f32 = (0.5 - c2[1] * iw2 * 0.5) * h_f;
                    hiz_pyramid.stamp_occluder_triangle_conservative(
                        [sx0, sx1, sx2],
                        [sy0, sy1, sy2],
                        [iw0, iw1, iw2],
                    );
                    stamped_tris += 1;
                }
                hiz_occluder_flags_scratch[vis_slot] = 1;
                stamped_occluders += 1;
            }
            hiz_pyramid.rebuild_mips();
        }
        let geom_ctx: GeomPassContext<'_> = GeomPassContext {
            objects,
            mesh_lib,
            hiz_pyramid: &*hiz_pyramid,
            hiz_occluder_flags: hiz_occluder_flags_scratch.as_slice(),
            frustum,
            view_proj: matrix_value,
            cam_pos,
            sun_dir,
            sky_horizon,
            sky_zenith,
            focal_px,
            lod_bias,
            near_plane,
            w_f,
            h_f,
            w_max_i,
            h_max_i,
            jitter_x,
            jitter_y,
            frustum_on,
            hiz_active,
            use_rt_refl,
        };
        let vis_len: usize = visible_scratch.len();
        if vis_len >= GEOM_PARALLEL_MIN_OBJECTS {
            if geom_chunks_scratch.len() != GEOM_PARALLEL_CHUNKS {
                geom_chunks_scratch.resize_with(GEOM_PARALLEL_CHUNKS, || GeomChunkScratch {
                    shaded_tris: Vec::with_capacity(512),
                    raster_tris: Vec::with_capacity(512),
                    mesh_ids: Vec::with_capacity(64),
                    projected_verts: Vec::with_capacity(512),
                    cluster_ranges: Vec::with_capacity(64),
                    visible_objects: 0,
                    hiz_culled_objects: 0,
                    lod_simplified_objects: 0,
                    meshlets_drawn: 0,
                    meshlets_culled: 0,
                });
            }
            let vis_slice: &[(f32, usize)] = visible_scratch.as_slice();
            let chunks_base: usize = geom_chunks_scratch.as_mut_ptr() as usize;
            parallel_for_ranges(GEOM_PARALLEL_CHUNKS, 1, |c0: usize, c1: usize| {
                for ci in c0..c1 {
                    // SAFETY: `parallel_for_ranges` partitions `0..GEOM_PARALLEL_CHUNKS` into strictly disjoint indices.
                    let chunk: &mut GeomChunkScratch =
                        unsafe { &mut *(chunks_base as *mut GeomChunkScratch).add(ci) };
                    chunk.shaded_tris.clear();
                    chunk.raster_tris.clear();
                    chunk.mesh_ids.clear();
                    chunk.visible_objects = 0;
                    chunk.hiz_culled_objects = 0;
                    chunk.lod_simplified_objects = 0;
                    chunk.meshlets_drawn = 0;
                    chunk.meshlets_culled = 0;
                    let mut out_view: GeomPassOut<'_> = GeomPassOut {
                        shaded_tris: &mut chunk.shaded_tris,
                        raster_tris: &mut chunk.raster_tris,
                        projected_verts: &mut chunk.projected_verts,
                        cluster_ranges: &mut chunk.cluster_ranges,
                        mesh_ids: Some(&mut chunk.mesh_ids),
                        unique_meshes: None,
                        visible_objects: 0,
                        hiz_culled_objects: 0,
                        lod_simplified_objects: 0,
                        meshlets_drawn: 0,
                        meshlets_culled: 0,
                    };
                    let vis_start: usize = (ci * vis_len) / GEOM_PARALLEL_CHUNKS;
                    let vis_end: usize = ((ci + 1) * vis_len) / GEOM_PARALLEL_CHUNKS;
                    for (offset, &(dist_sq, obj_idx)) in
                        vis_slice[vis_start..vis_end].iter().enumerate()
                    {
                        let vis_slot: usize = vis_start + offset;
                        Self::process_visible_object_geom(
                            &geom_ctx,
                            vis_slot,
                            dist_sq,
                            obj_idx,
                            &mut out_view,
                        );
                    }
                    chunk.visible_objects = out_view.visible_objects;
                    chunk.hiz_culled_objects = out_view.hiz_culled_objects;
                    chunk.lod_simplified_objects = out_view.lod_simplified_objects;
                    chunk.meshlets_drawn = out_view.meshlets_drawn;
                    chunk.meshlets_culled = out_view.meshlets_culled;
                }
            });
            let mut total_chunk_tris: usize = 0;
            for chunk in geom_chunks_scratch.iter() {
                total_chunk_tris += chunk.shaded_tris.len();
            }
            if shaded_tris.capacity() < total_chunk_tris {
                shaded_tris.reserve(total_chunk_tris - shaded_tris.capacity());
            }
            if raster_tris_scratch.capacity() < total_chunk_tris {
                raster_tris_scratch.reserve(total_chunk_tris - raster_tris_scratch.capacity());
            }
            for chunk in geom_chunks_scratch.iter() {
                let base_tri_id: u32 = shaded_tris.len() as u32;
                shaded_tris.extend_from_slice(chunk.shaded_tris.as_slice());
                for &rt in chunk.raster_tris.iter() {
                    let mut shifted: RasterTri2D = rt;
                    shifted.tri_id += base_tri_id;
                    raster_tris_scratch.push(shifted);
                }
                visible_objects += chunk.visible_objects;
                hiz_culled_objects += chunk.hiz_culled_objects;
                culled_objects += chunk.hiz_culled_objects;
                lod_simplified_objects += chunk.lod_simplified_objects;
                meshlets_drawn += chunk.meshlets_drawn;
                meshlets_culled += chunk.meshlets_culled;
                for &mesh_id in chunk.mesh_ids.iter() {
                    let _: bool = unique_meshes_scratch.insert(mesh_id);
                }
            }
        } else {
            let mut seq_out: GeomPassOut<'_> = GeomPassOut {
                shaded_tris,
                raster_tris: raster_tris_scratch,
                projected_verts: projected_verts_scratch,
                cluster_ranges: cluster_ranges_scratch,
                mesh_ids: None,
                unique_meshes: Some(unique_meshes_scratch),
                visible_objects: 0,
                hiz_culled_objects: 0,
                lod_simplified_objects: 0,
                meshlets_drawn: 0,
                meshlets_culled: 0,
            };
            for (vis_slot, &(dist_sq, obj_idx)) in visible_scratch.iter().enumerate() {
                Self::process_visible_object_geom(
                    &geom_ctx,
                    vis_slot,
                    dist_sq,
                    obj_idx,
                    &mut seq_out,
                );
            }
            visible_objects += seq_out.visible_objects;
            hiz_culled_objects += seq_out.hiz_culled_objects;
            culled_objects += seq_out.hiz_culled_objects;
            lod_simplified_objects += seq_out.lod_simplified_objects;
            meshlets_drawn += seq_out.meshlets_drawn;
            meshlets_culled += seq_out.meshlets_culled;
        }
        let triangles_drawn: usize = shaded_tris.len();
        tile_counts_scratch.clear();
        tile_counts_scratch.resize(total_tiles, 0);
        let tile_px_i: i32 = tile_px as i32;
        let tiles_x_max: usize = tiles_x.saturating_sub(1);
        let tiles_y_max: usize = tiles_y.saturating_sub(1);
        for tri in raster_tris_scratch.iter() {
            let tx0: usize = (tri.min_x / tile_px_i) as usize;
            let tx1: usize = (((tri.min_x + tri.span_max) / tile_px_i) as usize).min(tiles_x_max);
            let ty0: usize = (tri.min_y / tile_px_i) as usize;
            let ty1: usize = ((tri.max_y / tile_px_i) as usize).min(tiles_y_max);
            for ty in ty0..=ty1 {
                let row_t: usize = ty * tiles_x;
                for tx in tx0..=tx1 {
                    tile_counts_scratch[row_t + tx] += 1;
                }
            }
        }
        tile_offsets_scratch.clear();
        tile_offsets_scratch.reserve(total_tiles + 1);
        let mut prefix_sum: u32 = 0;
        tile_offsets_scratch.push(0);
        for &cnt in tile_counts_scratch.iter() {
            prefix_sum += cnt;
            tile_offsets_scratch.push(prefix_sum);
        }
        tile_cursors_scratch.clear();
        tile_cursors_scratch.extend_from_slice(&tile_offsets_scratch[..total_tiles]);
        tile_tri_indices_scratch.resize(prefix_sum as usize, 0);
        for (slot, tri) in raster_tris_scratch.iter().enumerate() {
            let slot_u32: u32 = slot as u32;
            let tx0: usize = (tri.min_x / tile_px_i) as usize;
            let tx1: usize = (((tri.min_x + tri.span_max) / tile_px_i) as usize).min(tiles_x_max);
            let ty0: usize = (tri.min_y / tile_px_i) as usize;
            let ty1: usize = ((tri.max_y / tile_px_i) as usize).min(tiles_y_max);
            for ty in ty0..=ty1 {
                let row_t: usize = ty * tiles_x;
                for tx in tx0..=tx1 {
                    let t_idx: usize = row_t + tx;
                    let dst_pos: usize = tile_cursors_scratch[t_idx] as usize;
                    tile_cursors_scratch[t_idx] = (dst_pos as u32) + 1;
                    tile_tri_indices_scratch[dst_pos] = slot_u32;
                }
            }
        }
        let bloom_on: bool = matches!(
            quality.get_preset(),
            QualityPreset::High | QualityPreset::Ultra | QualityPreset::Cinematic
        );
        if bloom_on {
            let bloom_cells: usize = border_width * bh;
            if bloom_a.len() != bloom_cells {
                bloom_a.resize(bloom_cells, [0.0; 4]);
                bloom_b.resize(bloom_cells, [0.0; 4]);
                bloom_tile_active.resize(bloom_cells, 0);
            }
        }
        let sun_inv_dir: Vec3 = Ray3D::safe_inv_vec(sun_dir);
        let soft_shadow_rays: [(Vec3, Vec3); 16] = if rt_mode == RayTracingMode::FullPathTracedGi {
            let sun_t1: Vec3 = sun_dir.cross(Vec3::new(0.0, 1.0, 0.0)).normalize();
            let sun_t2: Vec3 = sun_dir.cross(sun_t1).normalize();
            let mut table: [(Vec3, Vec3); 16] = [(sun_dir, sun_inv_dir); 16];
            for (slot, &(ox, oy)) in table.iter_mut().zip(SOFT_SHADOW_RING_16.iter()) {
                let jittered: Vec3 = sun_dir
                    .add(sun_t1.scale(ox))
                    .add(sun_t2.scale(oy))
                    .normalize();
                *slot = (jittered, Ray3D::safe_inv_vec(jittered));
            }
            table
        } else {
            [(sun_dir, sun_inv_dir); 16]
        };
        let frame_context: DeferredFrameContext = DeferredFrameContext {
            width: w_usize,
            height: h_usize,
            grid_width: gw,
            grid_height: gh,
            bloom_width: border_width,
            raytrace_step: rt_step,
            inv_width: 1.0 / (span_width as f32).max(1.0),
            inv_height: 1.0 / (span_height as f32).max(1.0),
            camera_position: cam_pos,
            camera_forward: cam_fwd,
            camera_right_scaled: cam_right.scale(half_w),
            camera_up_scaled: cam_up.scale(half_h),
            sun,
            inv_sun_dir: sun_inv_dir,
            soft_shadow_rays,
            frame_index: cur_frame_idx,
            raytrace_mode: rt_mode,
            reflection_bounces: quality.get_reflection_bounces(),
            fog_on: quality.get_volumetric_fog(),
            inv_fog_distance: 1.45 / quality.get_draw_distance().max(40.0),
            exposure_scale: *adapted_exposure,
            bloom_on,
            has_clustered_lights: active_local_lights > 0,
            probe_frame_generation: PROBE_SCRATCH_FRAME_GEN.fetch_add(1, Ordering::Relaxed),
        };
        let vp_m0: f32 = matrix_value.get_elements()[0]
            + matrix_value.get_elements()[12] * 0.01
            + matrix_value.get_elements()[14] * 0.01;
        let cam_stable: bool = (*prev_vp_m0 - vp_m0).abs() < 0.35;
        let sun_stable: bool = prev_sun_dir.dot(sun_dir) > 0.9999;
        let probe_hist_valid: bool = *has_probe_history
            && *has_prev_vp
            && rt_step > 0
            && *prev_probe_rt_mode == rt_mode
            && sun_stable;
        if rt_step > 0 {
            rt_probes.resize(gw * gh);
            prev_rt_probes.resize(gw * gh);
        }
        let use_lumen_cache: bool = quality.get_lumen_radiance_cache()
            && rt_step > 0
            && rt_mode == RayTracingMode::FullPathTracedGi;
        if use_lumen_cache && !sun_stable {
            lumen_cache.invalidate();
        }
        let rays_atom: AtomicUsize = AtomicUsize::new(0);
        let reproj_hits_atom: AtomicUsize = AtomicUsize::new(0);
        {
            let prev_probes_ref: Option<&RtProbeGridSoa> = if probe_hist_valid {
                Some(&*prev_rt_probes)
            } else {
                None
            };
            let lumen_ref: Option<&LumenRadianceCache> =
                if use_lumen_cache && lumen_cache.get_active_cells() > 0 {
                    Some(&*lumen_cache)
                } else {
                    None
                };
            let clusters_ref: Option<&LightClusterGrid3D> = if active_local_lights > 0 {
                Some(&*light_clusters)
            } else {
                None
            };
            let vsm_ref: Option<&VirtualShadowMap> = if use_vsm {
                Some(&*virtual_shadow_map)
            } else {
                None
            };
            let tile_inputs: TileRasterProbeInputs<'_> = TileRasterProbeInputs {
                raster_tris: raster_tris_scratch.as_slice(),
                tile_offsets: tile_offsets_scratch.as_slice(),
                tile_tri_indices: tile_tri_indices_scratch.as_slice(),
                shaded_tris: shaded_tris.as_slice(),
                static_bvh,
                dyn_instances,
                local_bvhs,
                prev_probes: prev_probes_ref,
                prev_view_proj: *prev_view_proj,
                prev_render_dims: *prev_render_dims,
                prev_rt_step: *prev_rt_step,
                prev_gw: *prev_probe_gw,
                prev_gh: *prev_probe_gh,
                lumen_cache: lumen_ref,
                light_clusters: clusters_ref,
                vsm: vsm_ref,
                use_vsm_far_shadows: use_vsm,
                probe_checker_parity: cur_frame_idx & 1,
                tile_px,
                tiles_x,
            };
            let depth_base: usize = depth_buffer.as_mut_ptr() as usize;
            let gtri_base: usize = g_tri_idx.as_mut_ptr() as usize;
            let probe_ptrs: RtProbeGridMutPtrs = rt_probes.mut_ptrs();
            let tile_grain: usize = (total_tiles / 96).clamp(1, 2);
            parallel_for_ranges(total_tiles, tile_grain, |t0: usize, t1: usize| {
                // SAFETY: `parallel_for_ranges` partitions `0..total_tiles` into strictly disjoint screen tiles and probe blocks.
                let (red_val, hit_val): (usize, usize) = unsafe {
                    Self::raster_and_trace_tiles(
                        &frame_context,
                        &tile_inputs,
                        t0,
                        t1,
                        (depth_base, gtri_base, probe_ptrs),
                    )
                };
                if red_val > 0 {
                    let _: usize = rays_atom.fetch_add(red_val, Ordering::Relaxed);
                }
                if hit_val > 0 {
                    let _: usize = reproj_hits_atom.fetch_add(hit_val, Ordering::Relaxed);
                }
            });
        }
        if use_lumen_cache {
            lumen_cache.begin_frame(sun_dir);
            let total_probes: usize = gw * gh;
            let probe_stride: usize = (total_probes / 384).max(1).next_power_of_two();
            let mut p_cursor: usize = cur_frame_idx & (probe_stride - 1);
            while p_cursor < total_probes {
                if rt_probes.valid[p_cursor] != 0 {
                    lumen_cache.accumulate_sample(
                        Vec3::new(
                            rt_probes.world_x[p_cursor],
                            rt_probes.world_y[p_cursor],
                            rt_probes.world_z[p_cursor],
                        ),
                        Vec3::new(
                            rt_probes.nx[p_cursor],
                            rt_probes.ny[p_cursor],
                            rt_probes.nz[p_cursor],
                        ),
                        cam_pos,
                        Vec3::new(
                            rt_probes.gi_r[p_cursor],
                            rt_probes.gi_g[p_cursor],
                            rt_probes.gi_b[p_cursor],
                        ),
                        rt_probes.ao[p_cursor],
                        rt_probes.shadow[p_cursor],
                    );
                }
                p_cursor += probe_stride;
            }
        }
        let lumen_cache_cells: usize = lumen_cache.get_active_cells();
        let probe_reproj_hits: usize = reproj_hits_atom.load(Ordering::Relaxed);
        let denoise_probes: bool = rt_step > 0
            && matches!(
                rt_mode,
                RayTracingMode::ShadowsAndReflections | RayTracingMode::FullPathTracedGi
            );
        if denoise_probes && gw > PROBE_ROW_STACK_CAP {
            Self::denoise_wide_grid(rt_probes, gw, gh, rt_probes_wide_denoised);
        }
        let bloom_any_atom: AtomicUsize = AtomicUsize::new(0);
        let bloom_row_bits: [AtomicU64; 9] = [const { AtomicU64::new(0) }; 9];
        {
            let shade_inputs: ShadeBandInputs<'_> = ShadeBandInputs {
                depth_buf: depth_buffer.as_slice(),
                g_tri_idx: g_tri_idx.as_slice(),
                shaded_tris: shaded_tris.as_slice(),
                raw_probes: rt_probes,
                wide_denoised_probes: rt_probes_wide_denoised,
                denoise_probes,
                denoise_gi_channels: rt_mode == RayTracingMode::FullPathTracedGi,
                static_bvh,
                dyn_instances,
                local_bvhs,
                bloom_row_bits: &bloom_row_bits,
            };
            let color_base: usize = color_buffer.as_mut_ptr() as usize;
            let luma_base: usize = luma_buffer.as_mut_ptr() as usize;
            let bloom_base: usize = bloom_a.as_mut_ptr() as usize;
            let bloom_total_len: usize = bloom_a.len();
            let shade_grain: usize = 12;
            parallel_for_ranges(h_usize, shade_grain, |y0: usize, y1: usize| {
                let rows: usize = y1 - y0;
                // SAFETY: `shade_grain` is a multiple of 4 and `parallel_for_ranges` yields disjoint row bands.
                let c_band: &mut [u8] = unsafe {
                    from_raw_parts_mut(
                        (color_base as *mut u8).add(y0 * w_usize * 4),
                        rows * w_usize * 4,
                    )
                };
                // SAFETY: Disjoint luma row band for `[y0, y1)`.
                let l_band: &mut [u8] = unsafe {
                    from_raw_parts_mut((luma_base as *mut u8).add(y0 * w_usize), rows * w_usize)
                };
                let b_start: usize = (y0 / 4) * border_width;
                let b_end: usize = ((y1.div_ceil(4)) * border_width).min(bloom_total_len);
                let b_band: &mut [[f32; 4]] = if b_start < b_end {
                    // SAFETY: Since `y0` and non-final `y1` are multiples of 4, `[b_start, b_end)` ranges are disjoint.
                    unsafe {
                        from_raw_parts_mut(
                            (bloom_base as *mut [f32; 4]).add(b_start),
                            b_end - b_start,
                        )
                    }
                } else {
                    &mut []
                };
                let (radius_val, has_bloom_band): (usize, bool) = Self::shade_deferred_band(
                    &frame_context,
                    &shade_inputs,
                    (y0, c_band, l_band, b_band),
                );
                if radius_val > 0 {
                    let _: usize = rays_atom.fetch_add(radius_val, Ordering::Relaxed);
                }
                if has_bloom_band {
                    bloom_any_atom.store(1, Ordering::Relaxed);
                }
            });
        }
        let rays_traced: usize = rays_atom.load(Ordering::Relaxed);
        let luma_len: usize = luma_buffer.len();
        if luma_len >= 64 {
            let sample_stride: usize = (luma_len / 128).max(1);
            let mut luma_sum: u32 = 0;
            let mut sample_cnt: u32 = 0;
            let mut sample_idx: usize = sample_stride >> 1;
            while sample_idx < luma_len {
                luma_sum += luma_buffer[sample_idx] as u32;
                sample_cnt += 1;
                sample_idx += sample_stride;
            }
            if sample_cnt > 0 {
                let avg_luma: f32 = ((luma_sum as f32) / ((sample_cnt as f32) * 255.0)).max(0.06);
                let desired_exp: f32 = ((*adapted_exposure)
                    * (AUTO_EXPOSURE_TARGET_LUMA / avg_luma))
                    .clamp(AUTO_EXPOSURE_MIN, AUTO_EXPOSURE_MAX);
                *adapted_exposure += (desired_exp - *adapted_exposure) * AUTO_EXPOSURE_ADAPT_RATE;
            }
        }
        let particles_drawn: usize = if world.get_niagara().get_active_count() > 0 {
            world.get_niagara().composite_depth_tested(
                &matrix_value,
                focal_px,
                (w_usize, h_usize),
                depth_buffer.as_slice(),
                color_buffer.as_mut_slice(),
            )
        } else {
            0
        };
        let bloom_effective: bool = if bloom_on && bloom_any_atom.load(Ordering::Relaxed) != 0 {
            let mut row_bits_snap: [u64; 9] = [0; 9];
            for (dst, src_atom) in row_bits_snap.iter_mut().zip(bloom_row_bits.iter()) {
                *dst = src_atom.load(Ordering::Relaxed);
            }
            Self::blur_bloom_and_mask(
                border_width,
                bh,
                bloom_a.as_mut_slice(),
                bloom_b.as_mut_slice(),
                bloom_tile_active.as_mut_slice(),
                &row_bits_snap,
            )
        } else {
            false
        };
        let byte_len: usize = pixel_count * 4;
        if aa_mode == AntiAliasingMode::Tsr {
            let tsr_params: TsrFrameParams = TsrFrameParams {
                src_width: w_usize,
                src_height: h_usize,
                dst_width: w_usize,
                dst_height: h_usize,
                camera_position: cam_pos,
                camera_forward: cam_fwd,
                camera_right_scaled: cam_right.scale(half_w),
                camera_up_scaled: cam_up.scale(half_h),
                view_projection: matrix_value,
                jitter_offset: (jitter_x, jitter_y),
                sharpness: TSR_DEFAULT_SHARPNESS,
            };
            if bloom_effective {
                tsr_internal_scratch.clear();
                if tsr_internal_scratch.capacity() < byte_len {
                    tsr_internal_scratch.reserve_exact(byte_len - tsr_internal_scratch.capacity());
                }
                let post_inputs: PostProcessInputs<'_> = PostProcessInputs {
                    color_src: color_buffer.as_slice(),
                    luma: luma_buffer.as_slice(),
                    g_tri_idx: g_tri_idx.as_slice(),
                    bloom: bloom_a.as_slice(),
                    bloom_tile_active: bloom_tile_active.as_slice(),
                    taa_history: aa_buffer.as_slice(),
                };
                let tmp_base: usize = tsr_internal_scratch.as_mut_ptr() as usize;
                let post_grain: usize = 8;
                parallel_for_ranges(h_usize, post_grain, |y0: usize, y1: usize| {
                    // SAFETY: `tsr_internal_scratch` has capacity `>= byte_len` and row ranges are disjoint.
                    unsafe {
                        let band_ptr: *mut u8 = (tmp_base as *mut u8).add(y0 * w_usize * 4);
                        Self::post_process_band(
                            (w_usize, h_usize, border_width, bh),
                            &post_inputs,
                            (false, false, true),
                            (y0, band_ptr, y1 - y0),
                        );
                    }
                });
                // SAFETY: `parallel_for_ranges` initialized every byte in `0..byte_len`.
                unsafe {
                    tsr_internal_scratch.set_len(byte_len);
                }
                tsr_upscaler.upscale_rgba(
                    tsr_internal_scratch.as_slice(),
                    depth_buffer.as_slice(),
                    &tsr_params,
                    out_pixels,
                );
            } else {
                tsr_upscaler.upscale_rgba(
                    color_buffer.as_slice(),
                    depth_buffer.as_slice(),
                    &tsr_params,
                    out_pixels,
                );
            }
        } else {
            let use_fxaa: bool = aa_mode != AntiAliasingMode::Off;
            let use_taa: bool = aa_mode == AntiAliasingMode::Taa && *has_taa_history && cam_stable;
            out_pixels.clear();
            if out_pixels.capacity() < byte_len {
                out_pixels.reserve_exact(byte_len);
            }
            {
                let post_inputs: PostProcessInputs<'_> = PostProcessInputs {
                    color_src: color_buffer.as_slice(),
                    luma: luma_buffer.as_slice(),
                    g_tri_idx: g_tri_idx.as_slice(),
                    bloom: bloom_a.as_slice(),
                    bloom_tile_active: bloom_tile_active.as_slice(),
                    taa_history: aa_buffer.as_slice(),
                };
                let out_base: usize = out_pixels.as_mut_ptr() as usize;
                let post_grain: usize = 8;
                parallel_for_ranges(h_usize, post_grain, |y0: usize, y1: usize| {
                    // SAFETY: `out_pixels` has capacity `>= byte_len`, `parallel_for_ranges` partitions `0..h_usize`
                    // into disjoint row ranges, and `post_process_band` writes all `(y1 - y0) * w_usize * 4` bytes.
                    unsafe {
                        let band_ptr: *mut u8 = (out_base as *mut u8).add(y0 * w_usize * 4);
                        Self::post_process_band(
                            (w_usize, h_usize, border_width, bh),
                            &post_inputs,
                            (use_fxaa, use_taa, bloom_effective),
                            (y0, band_ptr, y1 - y0),
                        );
                    }
                });
            }
            // SAFETY: `parallel_for_ranges` has joined and initialized every byte in `0..byte_len`.
            unsafe {
                out_pixels.set_len(byte_len);
            }
        }
        if rt_step > 0 {
            swap(rt_probes, prev_rt_probes);
            *has_probe_history = true;
            *prev_probe_gw = gw;
            *prev_probe_gh = gh;
            *prev_probe_rt_mode = rt_mode;
            *prev_sun_dir = sun_dir;
        } else {
            *has_probe_history = false;
        }
        *prev_vp_m0 = vp_m0;
        *prev_view_proj = matrix_value;
        *has_prev_vp = true;
        *prev_render_dims = (w_usize, h_usize);
        *prev_rt_step = rt_step;
        if aa_mode == AntiAliasingMode::Taa {
            if aa_buffer.len() != byte_len {
                aa_buffer.resize(byte_len, 0);
            }
            swap(aa_buffer, color_buffer);
            *has_taa_history = true;
        } else {
            *has_taa_history = false;
        }
        let instanced_batches: usize = if quality.get_gpu_instancing() {
            unique_meshes_scratch.len()
        } else {
            visible_objects
        };
        let stats: RenderStats3D = RenderStats3D {
            render_width: span_width,
            render_height: span_height,
            visible_objects,
            culled_objects,
            instanced_batches,
            triangles_drawn,
            rays_traced,
            bvh_nodes: total_bvh_nodes,
            lod_simplified_objects,
            meshlets_drawn,
            meshlets_culled,
            hiz_culled_objects,
            lumen_cache_cells,
            active_local_lights,
            particles_drawn,
            probe_reproj_hits,
        };
        let same_world_and_cfg: bool = self.get_last_world_revision() == world_rev && {
            let Self {
                last_quality_fingerprint,
                ..
            } = self;
            *last_quality_fingerprint == quality_fp
        };
        let next_taa_count: u32 =
            if matches!(aa_mode, AntiAliasingMode::Taa | AntiAliasingMode::Tsr) {
                if same_world_and_cfg {
                    self.get_taa_accumulated_frames().saturating_add(1).min(8)
                } else {
                    1
                }
            } else {
                0
            };
        self.set_taa_accumulated_frames(next_taa_count);
        self.set_last_world_revision(world_rev);
        let Self {
            last_quality_fingerprint,
            ..
        } = self;
        *last_quality_fingerprint = quality_fp;
        self.set_last_stats(stats);
        (span_width, span_height)
    }

    /// Computes a stable configuration fingerprint covering viewport dimensions and visual quality knobs.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target viewport width.
    /// - `u32` - Target viewport height.
    /// - `&RenderQualityConfig` - Active quality settings.
    ///
    /// # Returns
    ///
    /// - `u64` - Combined configuration fingerprint.
    #[must_use]
    fn quality_fingerprint(viewport_w: u32, viewport_h: u32, quality: &RenderQualityConfig) -> u64 {
        let mut height_val: u64 = 0xCBF2_9CE4_8422_2325;
        let parts: [u64; 8] = [
            viewport_w as u64,
            viewport_h as u64,
            quality.get_resolution_scale().to_bits() as u64,
            quality.get_draw_distance().to_bits() as u64,
            quality.get_lod_bias().to_bits() as u64,
            quality.get_reflection_bounces() as u64,
            (quality.get_ray_tracing() as u64)
                | ((quality.get_anti_aliasing() as u64) << 8)
                | ((quality.get_preset() as u64) << 16)
                | ((quality.get_upscaler() as u64) << 24),
            u64::from(quality.get_volumetric_fog())
                | (u64::from(quality.get_frustum_culling()) << 1)
                | (u64::from(quality.get_chunk_streaming()) << 2)
                | (u64::from(quality.get_occlusion_culling()) << 3)
                | (u64::from(quality.get_virtual_shadow_maps()) << 4)
                | (u64::from(quality.get_clustered_lighting()) << 5)
                | (u64::from(quality.get_lumen_radiance_cache()) << 6),
        ];
        for point_val in parts.into_iter() {
            height_val ^= point_val;
            height_val = height_val.wrapping_mul(0x0100_0000_01B3);
        }
        height_val
    }

    /// Attaches a shared-device GPU 3D render target texture handle for zero-readback single-pass UI+3D compositing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `GpuTextureHandle` - Shared-device GPU texture backing the 3D render target.
    /// - `Rect` - Viewport rectangle in logical UI pixels.
    pub fn attach_gpu_target(&mut self, handle: GpuTextureHandle, rect: Rect) {
        let Self { gpu_target, .. } = self;
        gpu_target.attach_handle(handle, rect);
    }

    /// Prepares a `GpuCompositeDescriptor` referencing the attached shared-device GPU 3D render target for single-pass UI+3D compositing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `u64` - Monotonic compositor frame index.
    ///
    /// # Returns
    ///
    /// - `Option<GpuCompositeDescriptor>` - Single-pass composite descriptor when a GPU target is attached.
    #[must_use]
    pub fn prepare_gpu_composite_descriptor(
        &mut self,
        frame_index: u64,
    ) -> Option<GpuCompositeDescriptor> {
        let Self { gpu_target, .. } = self;
        gpu_target.record_composite_present(frame_index)
    }

    /// Explicitly resets temporal anti-aliasing history on camera cuts or world teleports without touching unrelated HUD state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    pub fn invalidate_taa_history(&mut self) {
        let Self {
            has_taa_history,
            has_probe_history,
            has_prev_vp,
            tsr_upscaler,
            lumen_cache,
            adapted_exposure,
            ..
        } = self;
        *has_taa_history = false;
        *has_probe_history = false;
        *has_prev_vp = false;
        *adapted_exposure = 1.0;
        tsr_upscaler.invalidate_history();
        lumen_cache.invalidate();
        self.set_taa_accumulated_frames(0);
    }

    /// Returns `true` when the cached 3D framebuffer can be reused across a HUD-only dirty frame without re-running 3D rasterization or starving TAA accumulation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - 3D renderer reference.
    /// - `&World3D` - Active 3D world.
    /// - `u32` - Viewport width in pixels.
    /// - `u32` - Viewport height in pixels.
    /// - `&RenderQualityConfig` - Active quality settings.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the cached 3D frame is valid and TAA accumulation does not require another sample.
    #[must_use]
    pub fn can_reuse_cached_world(
        &self,
        world: &World3D,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
    ) -> bool {
        let Self {
            rgba_scratch,
            last_quality_fingerprint,
            ..
        } = self;
        if rgba_scratch.is_empty() {
            return false;
        }
        let fp: u64 = Self::quality_fingerprint(viewport_w, viewport_h, quality);
        if self.get_last_world_revision() != world.get_world_revision()
            || *last_quality_fingerprint != fp
        {
            return false;
        }
        if matches!(
            quality.get_anti_aliasing(),
            AntiAliasingMode::Taa | AntiAliasingMode::Tsr
        ) {
            self.get_taa_accumulated_frames() >= 8
        } else {
            true
        }
    }

    /// Renders `world` into `rgba_scratch` only when 3D state changed or TAA needs another temporal sample, otherwise reusing the cached 3D buffer across HUD-only dirty updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `&mut World3D` - Open-world 3D scene graph.
    /// - `u32` - Target viewport width in logical pixels.
    /// - `u32` - Target viewport height in logical pixels.
    /// - `&RenderQualityConfig` - Runtime quality settings.
    ///
    /// # Returns
    ///
    /// - `(&[u8], bool)` - Borrowed RGBA8 pixel slice and `true` if satisfied from cache without re-rasterization.
    #[must_use]
    pub fn render_world_or_reuse_cached(
        &mut self,
        world: &mut World3D,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
    ) -> (&[u8], bool) {
        if self.can_reuse_cached_world(world, viewport_w, viewport_h, quality) {
            let next_reuses: u64 = self.get_cached_world_reuses().saturating_add(1);
            self.set_cached_world_reuses(next_reuses);
            let Self { rgba_scratch, .. } = self;
            return (rgba_scratch.as_slice(), true);
        }
        let pixels: &[u8] = self.render_world_rgba(world, viewport_w, viewport_h, quality);
        (pixels, false)
    }

    /// Renders `world` directly into a bounded zero-allocation `RenderBufferPool` slot tagged with `fence_id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `&mut World3D` - Open-world 3D scene graph.
    /// - `u32` - Target viewport width in logical pixels.
    /// - `u32` - Target viewport height in logical pixels.
    /// - `&RenderQualityConfig` - Runtime quality settings.
    /// - `&RenderBufferPool` - Bounded CPU output buffer pool.
    /// - `u64` - Submission fence value guarding reclamation.
    ///
    /// # Returns
    ///
    /// - `Option<PooledFrameLease>` - Populated pooled RGBA8 lease, or `None` if all bounded pool slots are in flight.
    #[must_use]
    pub fn render_world_into_pool(
        &mut self,
        world: &mut World3D,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
        pool: &RenderBufferPool,
        fence_id: u64,
    ) -> Option<PooledFrameLease> {
        let scale: f32 = quality.get_resolution_scale().clamp(0.40, 4.0);
        let width_val: u32 = ((viewport_w as f32 * scale).round() as u32).clamp(240, 3840);
        let height_val: u32 = ((viewport_h as f32 * scale).round() as u32).clamp(144, 2160);
        let mut lease: PooledFrameLease = pool.acquire(width_val, height_val, fence_id)?;
        let (rw, rh): (u32, u32) = self.render_world_into_vec(
            world,
            viewport_w,
            viewport_h,
            quality,
            lease.get_mut_pixels(),
        );
        lease.set_dimensions(rw, rh);
        Some(lease)
    }

    /// Renders `world` using a discontinuity-safe interpolated `World3DSnapshot` sampled at `alpha` with object-space inverse-interpolated dynamic RT (zero `dynamic_bvh` rebuilds per VSync).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `&mut World3D` - 3D world holding shared mesh library, lighting, and BVH acceleration structures.
    /// - `&DoubleBufferedSnapshot<World3DSnapshot>` - Immutable `(prev_state, curr_state)` snapshot buffer.
    /// - `f32` - Normalized interpolation alpha in `[0.0, 1.0]`.
    /// - `(u32, u32)` - Target viewport `(width, height)` in logical pixels.
    /// - `&RenderQualityConfig` - Runtime quality settings.
    /// - `(&RenderBufferPool, u64)` - Bounded CPU output buffer pool and submission fence value.
    ///
    /// # Returns
    ///
    /// - `Option<PooledFrameLease>` - Rendered interpolated frame lease, or `None` under pool backpressure.
    #[must_use]
    pub fn render_world_interpolated_into_pool(
        &mut self,
        world: &mut World3D,
        snapshots: &DoubleBufferedSnapshot<World3DSnapshot>,
        alpha: f32,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        target_pool: (&RenderBufferPool, u64),
    ) -> Option<PooledFrameLease> {
        let (viewport_w, viewport_h): (u32, u32) = viewport;
        let (pool, fence_id): (&RenderBufferPool, u64) = target_pool;
        if quality.get_ray_tracing() != RayTracingMode::Off
            && (world.get_bvh_dirty() || world.get_dynamic_bvh_dirty())
        {
            world.ensure_bvh();
        }
        let entry_index: f32 = alpha.clamp(0.0, 1.0);
        let prev_snap: &World3DSnapshot = snapshots.get_prev_state();
        let curr_snap: &World3DSnapshot = snapshots.get_curr_state();
        let cam_cut: bool = curr_snap.get_camera_cut();
        if cam_cut {
            self.invalidate_taa_history();
        }
        let interp_cam: Camera3D = if cam_cut {
            curr_snap.get_camera()
        } else {
            prev_snap
                .get_camera()
                .lerp(curr_snap.get_camera(), entry_index)
        };
        let saved_cam: Camera3D = world.get_camera();
        let mut saved_objs: Vec<(usize, Transform3D, AxisAlignedBox3D)> = {
            let Self {
                saved_objs_scratch, ..
            } = self;
            take(saved_objs_scratch)
        };
        saved_objs.clear();
        world.set_camera(interp_cam);
        let prev_objs: &[ObjectPose3D] = prev_snap.get_objects().as_slice();
        let next_objs: &[ObjectPose3D] = curr_snap.get_objects().as_slice();
        for (slot_idx, curr) in next_objs.iter().copied().enumerate() {
            let obj_idx: usize = curr.get_object_index();
            let mut blended_tr: Transform3D = curr.get_transform();
            if curr.get_visible()
                && let Some(prev) = prev_objs.get(slot_idx).copied()
            {
                let continuous: bool = prev.get_visible()
                    && prev.get_object_index() == obj_idx
                    && prev.get_teleport_epoch() == curr.get_teleport_epoch();
                if continuous {
                    blended_tr = prev
                        .get_transform()
                        .lerp_shortest_angle(curr.get_transform(), entry_index);
                }
            }
            let Some((orig_tr, orig_wb, mesh_id, is_dyn)) =
                world
                    .get_objects()
                    .get(obj_idx)
                    .map(|output_val: &SceneObject3D| {
                        (
                            output_val.get_transform(),
                            output_val.get_world_bounds(),
                            output_val.get_mesh_id(),
                            output_val.get_is_dynamic(),
                        )
                    })
            else {
                continue;
            };
            if orig_tr == blended_tr {
                continue;
            }
            saved_objs.push((obj_idx, orig_tr, orig_wb));
            let local_bounds: AxisAlignedBox3D = world
                .get_mesh_library()
                .get(mesh_id)
                .and_then(|char_item: &MeshLodChain| char_item.get_levels().first())
                .map(Mesh3D::get_bounds)
                .unwrap_or_else(|| AxisAlignedBox3D::new(Vec3::splat(-1.0), Vec3::splat(1.0)));
            let world_b: AxisAlignedBox3D = blended_tr.transform_bounds(local_bounds);
            if let Some(obj_mut) = world.get_mut_objects().get_mut(obj_idx) {
                obj_mut.set_transform(blended_tr);
                obj_mut.set_world_bounds(world_b);
            }
            if is_dyn {
                world.override_dynamic_instance_pose(obj_idx, blended_tr, world_b);
            }
        }
        let result: Option<PooledFrameLease> =
            self.render_world_into_pool(world, viewport_w, viewport_h, quality, pool, fence_id);
        world.set_camera(saved_cam);
        for &(idx, transform_val, wb) in saved_objs.iter() {
            let is_dyn: bool = world
                .get_objects()
                .get(idx)
                .is_some_and(SceneObject3D::get_is_dynamic);
            if let Some(obj_mut) = world.get_mut_objects().get_mut(idx) {
                obj_mut.set_transform(transform_val);
                obj_mut.set_world_bounds(wb);
            }
            if is_dyn {
                world.override_dynamic_instance_pose(idx, transform_val, wb);
            }
        }
        saved_objs.clear();
        let Self {
            saved_objs_scratch, ..
        } = self;
        *saved_objs_scratch = saved_objs;
        result
    }

    /// Renders `world` at runtime-configured `quality` into an `ImageBuffer` without zero-filling output memory.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `&mut World3D` - Open-world 3D scene graph.
    /// - `u32` - Target viewport width in logical pixels.
    /// - `u32` - Target viewport height in logical pixels.
    /// - `&RenderQualityConfig` - Live runtime quality, resolution scale, LOD, and ray-tracing settings.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Ready RGBA8 rendered 3D frame for immediate presentation.
    pub fn render_world(
        &mut self,
        world: &mut World3D,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
    ) -> ImageBuffer {
        let mut out_pixels: Vec<u8> = Vec::new();
        let (width_val, height_val): (u32, u32) =
            self.render_world_into_vec(world, viewport_w, viewport_h, quality, &mut out_pixels);
        ImageBuffer::new(width_val, height_val, out_pixels)
    }

    /// Renders `world` into the persistent internal `rgba_scratch` buffer, eliminating per-frame output heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `&mut World3D` - Open-world 3D scene graph.
    /// - `u32` - Target viewport width in logical pixels.
    /// - `u32` - Target viewport height in logical pixels.
    /// - `&RenderQualityConfig` - Live runtime quality, resolution scale, LOD, and ray-tracing settings.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Borrowed RGBA8 pixel slice of the rendered 3D frame.
    #[must_use]
    pub fn render_world_rgba(
        &mut self,
        world: &mut World3D,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
    ) -> &[u8] {
        let mut scratch: Vec<u8> = {
            let Self { rgba_scratch, .. } = self;
            take(rgba_scratch)
        };
        let _: (u32, u32) =
            self.render_world_into_vec(world, viewport_w, viewport_h, quality, &mut scratch);
        let Self { rgba_scratch, .. } = self;
        *rgba_scratch = scratch;
        rgba_scratch.as_slice()
    }

    /// Renders `world` at sub-native resolution and reconstructs a sharp native `(viewport_w, viewport_h)` frame via UE5 Temporal Super Resolution (TSR).
    ///
    /// # Arguments
    ///
    /// - `&mut World3D` - Open-world 3D scene graph.
    /// - `u32` - Target native output width in pixels.
    /// - `u32` - Target native output height in pixels.
    /// - `&RenderQualityConfig` - Runtime quality settings supplying internal `resolution_scale`.
    /// - `&mut Vec<u8>` - Reusable full-resolution destination RGBA8 buffer.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Actual reconstructed output dimensions `(dst_w, dst_h)`.
    pub fn render_world_tsr_into_vec(
        &mut self,
        world: &mut World3D,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
        out_pixels: &mut Vec<u8>,
    ) -> (u32, u32) {
        let dst_w: u32 = viewport_w.clamp(240, 3840);
        let dst_h: u32 = viewport_h.clamp(144, 2160);
        let mut internal_quality: RenderQualityConfig = *quality;
        internal_quality.set_anti_aliasing(AntiAliasingMode::Off);
        let mut internal_buf: Vec<u8> = {
            let Self {
                tsr_internal_scratch,
                ..
            } = self;
            take(tsr_internal_scratch)
        };
        let (src_w, src_h): (u32, u32) =
            self.render_world_into_vec(world, dst_w, dst_h, &internal_quality, &mut internal_buf);
        let cam: Camera3D = world.get_camera();
        let aspect: f32 = (src_w as f32) / (src_h as f32).max(1.0);
        let view_proj: Mat4 = cam.view_projection(aspect);
        let cam_fwd: Vec3 = cam.forward();
        let cam_right: Vec3 = cam.right();
        let cam_up: Vec3 = cam_right.cross(cam_fwd).normalize();
        let half_h: f32 = (cam.get_fov_deg().to_radians() * 0.5).tan();
        let half_w: f32 = half_h * aspect;
        let jitter_slot: usize = {
            let Self { frame_index, .. } = self;
            frame_index.wrapping_sub(1) as usize
        };
        let tsr_params: TsrFrameParams = TsrFrameParams {
            src_width: src_w as usize,
            src_height: src_h as usize,
            dst_width: dst_w as usize,
            dst_height: dst_h as usize,
            camera_position: cam.get_position(),
            camera_forward: cam_fwd,
            camera_right_scaled: cam_right.scale(half_w),
            camera_up_scaled: cam_up.scale(half_h),
            view_projection: view_proj,
            jitter_offset: HALTON_JITTER_8[jitter_slot & 7],
            sharpness: TSR_DEFAULT_SHARPNESS,
        };
        {
            let Self {
                depth_buffer,
                tsr_upscaler,
                ..
            } = self;
            tsr_upscaler.upscale_rgba(
                internal_buf.as_slice(),
                depth_buffer.as_slice(),
                &tsr_params,
                out_pixels,
            );
        }
        let Self {
            tsr_internal_scratch,
            ..
        } = self;
        *tsr_internal_scratch = internal_buf;
        (dst_w, dst_h)
    }

    /// Renders `world` using UE5 Temporal Super Resolution (TSR) upscaling and returns a full-resolution `ImageBuffer`.
    ///
    /// # Arguments
    ///
    /// - `&mut World3D` - Open-world 3D scene graph.
    /// - `u32` - Target native output width in pixels.
    /// - `u32` - Target native output height in pixels.
    /// - `&RenderQualityConfig` - Runtime quality settings supplying internal scale and RT/Lumen toggles.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Reconstructed native-resolution RGBA8 frame.
    pub fn render_world_tsr(
        &mut self,
        world: &mut World3D,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
    ) -> ImageBuffer {
        let mut out_pixels: Vec<u8> = Vec::new();
        let (dst_w, dst_h): (u32, u32) =
            self.render_world_tsr_into_vec(world, viewport_w, viewport_h, quality, &mut out_pixels);
        ImageBuffer::new(dst_w, dst_h, out_pixels)
    }

    /// Renders `world` at sub-native resolution and writes the TSR-reconstructed native frame directly into a bounded zero-allocation `RenderBufferPool` slot.
    ///
    /// # Arguments
    ///
    /// - `&mut World3D` - Open-world 3D scene graph.
    /// - `(u32, u32)` - Target native output `(viewport_w, viewport_h)` in pixels.
    /// - `&RenderQualityConfig` - Runtime quality configuration controlling internal TSR scale.
    /// - `(&RenderBufferPool, u64)` - Bounded output frame pool and fence value.
    ///
    /// # Returns
    ///
    /// - `Option<PooledFrameLease>` - Populated native-resolution TSR frame lease, or `None` under pool backpressure.
    #[must_use]
    pub fn render_world_tsr_into_pool(
        &mut self,
        world: &mut World3D,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        target_pool: (&RenderBufferPool, u64),
    ) -> Option<PooledFrameLease> {
        let (viewport_w, viewport_h): (u32, u32) = viewport;
        let (pool, fence_id): (&RenderBufferPool, u64) = target_pool;
        let dst_w: u32 = viewport_w.clamp(240, 3840);
        let dst_h: u32 = viewport_h.clamp(144, 2160);
        let mut lease: PooledFrameLease = pool.acquire(dst_w, dst_h, fence_id)?;
        let (rw, rh): (u32, u32) =
            self.render_world_tsr_into_vec(world, dst_w, dst_h, quality, lease.get_mut_pixels());
        lease.set_dimensions(rw, rh);
        Some(lease)
    }

    /// Feeds measured `frame_ms` into the damped PI `AdaptiveFrameGovernor` and applies smooth DRS scale, LOD bias, and RT probe stride adjustments to `quality` without FPS oscillation.
    ///
    /// # Arguments
    ///
    /// - `f32` - Measured render duration of the most recent frame in milliseconds.
    /// - `&mut RenderQualityConfig` - Mutable runtime quality settings updated when `dynamic_resolution` is enabled.
    ///
    /// # Returns
    ///
    /// - `FramePacingTelemetry3D` - Updated smoothed frame-time and stability telemetry.
    pub fn apply_frame_pacing_feedback(
        &mut self,
        frame_ms: f32,
        quality: &mut RenderQualityConfig,
    ) -> FramePacingTelemetry3D {
        let target_hz: f32 = quality.get_target_fps().clamp(30.0, 1000.0);
        let governor: &mut AdaptiveFrameGovernor = self.get_mut_frame_governor();
        if (governor.get_target_hz() - target_hz).abs() > 0.5 {
            governor.set_target_hz(target_hz);
        }
        let telemetry: FramePacingTelemetry3D = governor.record_frame(frame_ms, quality);
        if quality.get_dynamic_resolution() {
            self.set_rt_stride_bias(telemetry.get_effective_rt_stride_bias());
        } else {
            self.set_rt_stride_bias(0);
        }
        telemetry
    }

    /// Builds and compiles the UE5 Render Dependency Graph (RDG) for `(viewport_w, viewport_h)` and `quality`, reporting dead-pass culling and transient memory aliasing savings.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target viewport width in pixels.
    /// - `u32` - Target viewport height in pixels.
    /// - `&RenderQualityConfig` - Active quality configuration controlling RT, Lumen, VSM, and TSR passes.
    ///
    /// # Returns
    ///
    /// - `RenderGraphSchedule3D` - Compiled pass schedule with transient memory aliasing telemetry.
    #[must_use]
    pub fn compile_frame_graph(
        &mut self,
        viewport_w: u32,
        viewport_h: u32,
        quality: &RenderQualityConfig,
    ) -> RenderGraphSchedule3D {
        let built: RenderGraph3D =
            RenderGraph3D::build_ue5_frame_graph(viewport_w, viewport_h, quality);
        let schedule: RenderGraphSchedule3D = built.compile();
        self.set_render_graph(built);
        schedule
    }

    /// Clips a triangle against the camera near plane `w >= near_w` (Sutherland-Hodgman), returning 0, 1, or 2 triangles packed into 6 clip vertices.
    ///
    /// # Arguments
    ///
    /// - `([f32; 4], Vec3)` - First clip-space and world-space vertex.
    /// - `([f32; 4], Vec3)` - Second clip-space and world-space vertex.
    /// - `([f32; 4], Vec3)` - Third clip-space and world-space vertex.
    /// - `f32` - Positive near-plane clip `w` threshold.
    ///
    /// # Returns
    ///
    /// - `([([f32; 4], Vec3); 6], usize)` - Packed output triangles (`0..3`, `3..6`) and valid triangle count (`0..=2`).
    #[must_use]
    fn clip_triangle_near(
        v0: ([f32; 4], Vec3),
        v1: ([f32; 4], Vec3),
        v2: ([f32; 4], Vec3),
        near_w: f32,
    ) -> ([([f32; 4], Vec3); 6], usize) {
        let zero_v: ([f32; 4], Vec3) = ([0.0; 4], Vec3::zero());
        let mut out_tris: [([f32; 4], Vec3); 6] = [zero_v; 6];
        let input: [([f32; 4], Vec3); 3] = [v0, v1, v2];
        let mut poly: [([f32; 4], Vec3); 4] = [zero_v; 4];
        let mut count: usize = 0;
        for item_index in 0..3 {
            let cur: ([f32; 4], Vec3) = input[item_index];
            let nxt: ([f32; 4], Vec3) = input[(item_index + 1) % 3];
            let cur_in: bool = cur.0[3] >= near_w;
            let nxt_in: bool = nxt.0[3] >= near_w;
            if cur_in && count < 4 {
                poly[count] = cur;
                count += 1;
            }
            if cur_in != nxt_in && count < 4 {
                let denom: f32 = nxt.0[3] - cur.0[3];
                let blend_factor: f32 = if denom.abs() > 1e-6 {
                    ((near_w - cur.0[3]) / denom).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                let ic: [f32; 4] = [
                    cur.0[0] + (nxt.0[0] - cur.0[0]) * blend_factor,
                    cur.0[1] + (nxt.0[1] - cur.0[1]) * blend_factor,
                    cur.0[2] + (nxt.0[2] - cur.0[2]) * blend_factor,
                    near_w,
                ];
                let iw: Vec3 = cur.1.lerp(nxt.1, blend_factor);
                poly[count] = (ic, iw);
                count += 1;
            }
        }
        if count < 3 {
            return (out_tris, 0);
        }
        out_tris[0] = poly[0];
        out_tris[1] = poly[1];
        out_tris[2] = poly[2];
        if count == 4 {
            out_tris[3] = poly[0];
            out_tris[4] = poly[2];
            out_tris[5] = poly[3];
            (out_tris, 2)
        } else {
            (out_tris, 1)
        }
    }
}
