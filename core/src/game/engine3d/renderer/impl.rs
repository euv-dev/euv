use super::*;

/// Persistent work-stealing multi-core thread pool for `Engine3dWorkerPool`.
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`Engine3dWorkerPool`].
impl Engine3dWorkerPool {
    /// Creates a warm persistent worker pool sized to host CPU cores (`1..=24` total threads including caller) with extended lock-free spin-before-park dispatch.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized worker pool with zero per-frame thread spawn overhead.
    #[must_use]
    pub(crate) fn new() -> Self {
        elevate_engine3d_worker_qos();
        let hw_cpus: usize = available_parallelism().map(usize::from).unwrap_or(4);
        let target_threads: usize = if hw_cpus >= 12 { hw_cpus - 2 } else { hw_cpus };
        let total: usize = target_threads.clamp(1, ENGINE3D_WORKER_MAX_THREADS);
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
                    elevate_engine3d_worker_qos();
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
                let fx_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(fx_4[0]),
                    core::arch::aarch64::vdupq_n_f32(fx_4[1] - fx_4[0]),
                    core::arch::aarch64::vld1q_f32(LANE_IDX_0123.as_ptr()),
                );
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
                let all_hi_4: bool = vmask == 0x0F
                    && cell.tol_scale[0] > 0.4
                    && cell.tol_scale[1] > 0.4
                    && cell.tol_scale[2] > 0.4
                    && cell.tol_scale[3] > 0.4;
                if all_hi_4 {
                    let dd0: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                            d_4,
                            core::arch::aarch64::vdupq_n_f32(cell.depth[0]),
                        ));
                    let dd1: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                            d_4,
                            core::arch::aarch64::vdupq_n_f32(cell.depth[1]),
                        ));
                    let dd2: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                            d_4,
                            core::arch::aarch64::vdupq_n_f32(cell.depth[2]),
                        ));
                    let dd3: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                            d_4,
                            core::arch::aarch64::vdupq_n_f32(cell.depth[3]),
                        ));
                    let m0: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcleq_f32(dd0, tol_hi);
                    let m1: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcleq_f32(dd1, tol_hi);
                    let m2: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcleq_f32(dd2, tol_hi);
                    let m3: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcleq_f32(dd3, tol_hi);
                    let wt0: core::arch::aarch64::float32x4_t = core::arch::aarch64::vbslq_f32(
                        m0,
                        core::arch::aarch64::vfmaq_f32(
                            eps,
                            bw0,
                            core::arch::aarch64::vfmsq_f32(one, dd0, inv_tol_hi),
                        ),
                        zero,
                    );
                    let wt1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vbslq_f32(
                        m1,
                        core::arch::aarch64::vfmaq_f32(
                            eps,
                            bw1,
                            core::arch::aarch64::vfmsq_f32(one, dd1, inv_tol_hi),
                        ),
                        zero,
                    );
                    let wt2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vbslq_f32(
                        m2,
                        core::arch::aarch64::vfmaq_f32(
                            eps,
                            bw2,
                            core::arch::aarch64::vfmsq_f32(one, dd2, inv_tol_hi),
                        ),
                        zero,
                    );
                    let wt3: core::arch::aarch64::float32x4_t = core::arch::aarch64::vbslq_f32(
                        m3,
                        core::arch::aarch64::vfmaq_f32(
                            eps,
                            bw3,
                            core::arch::aarch64::vfmsq_f32(one, dd3, inv_tol_hi),
                        ),
                        zero,
                    );
                    w_sum = core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vaddq_f32(wt0, wt1),
                        core::arch::aarch64::vaddq_f32(wt2, wt3),
                    );
                    let sh0: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vdupq_n_f32(cell.shadow[0]);
                    let sh1: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vdupq_n_f32(cell.shadow[1]);
                    let sh2: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vdupq_n_f32(cell.shadow[2]);
                    let sh3: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vdupq_n_f32(cell.shadow[3]);
                    s_sum = core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vmulq_f32(wt0, sh0),
                            wt1,
                            sh1,
                        ),
                        core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vmulq_f32(wt2, sh2),
                            wt3,
                            sh3,
                        ),
                    );
                    if check_shadow_edge {
                        let hi_sent: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vdupq_n_f32(2.0);
                        let lo_sent: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vdupq_n_f32(-1.0);
                        s_min = core::arch::aarch64::vminq_f32(
                            core::arch::aarch64::vminq_f32(
                                core::arch::aarch64::vbslq_f32(m0, sh0, hi_sent),
                                core::arch::aarch64::vbslq_f32(m1, sh1, hi_sent),
                            ),
                            core::arch::aarch64::vminq_f32(
                                core::arch::aarch64::vbslq_f32(m2, sh2, hi_sent),
                                core::arch::aarch64::vbslq_f32(m3, sh3, hi_sent),
                            ),
                        );
                        s_max = core::arch::aarch64::vmaxq_f32(
                            core::arch::aarch64::vmaxq_f32(
                                core::arch::aarch64::vbslq_f32(m0, sh0, lo_sent),
                                core::arch::aarch64::vbslq_f32(m1, sh1, lo_sent),
                            ),
                            core::arch::aarch64::vmaxq_f32(
                                core::arch::aarch64::vbslq_f32(m2, sh2, lo_sent),
                                core::arch::aarch64::vbslq_f32(m3, sh3, lo_sent),
                            ),
                        );
                    }
                    if do_refl {
                        rr_sum = core::arch::aarch64::vaddq_f32(
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt0, cell.refl_r[0]),
                                wt1,
                                core::arch::aarch64::vdupq_n_f32(cell.refl_r[1]),
                            ),
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt2, cell.refl_r[2]),
                                wt3,
                                core::arch::aarch64::vdupq_n_f32(cell.refl_r[3]),
                            ),
                        );
                        rg_sum = core::arch::aarch64::vaddq_f32(
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt0, cell.refl_g[0]),
                                wt1,
                                core::arch::aarch64::vdupq_n_f32(cell.refl_g[1]),
                            ),
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt2, cell.refl_g[2]),
                                wt3,
                                core::arch::aarch64::vdupq_n_f32(cell.refl_g[3]),
                            ),
                        );
                        rb_sum = core::arch::aarch64::vaddq_f32(
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt0, cell.refl_b[0]),
                                wt1,
                                core::arch::aarch64::vdupq_n_f32(cell.refl_b[1]),
                            ),
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt2, cell.refl_b[2]),
                                wt3,
                                core::arch::aarch64::vdupq_n_f32(cell.refl_b[3]),
                            ),
                        );
                    }
                    if gi_active {
                        gr_sum = core::arch::aarch64::vaddq_f32(
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt0, cell.gi_r[0]),
                                wt1,
                                core::arch::aarch64::vdupq_n_f32(cell.gi_r[1]),
                            ),
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt2, cell.gi_r[2]),
                                wt3,
                                core::arch::aarch64::vdupq_n_f32(cell.gi_r[3]),
                            ),
                        );
                        gg_sum = core::arch::aarch64::vaddq_f32(
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt0, cell.gi_g[0]),
                                wt1,
                                core::arch::aarch64::vdupq_n_f32(cell.gi_g[1]),
                            ),
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt2, cell.gi_g[2]),
                                wt3,
                                core::arch::aarch64::vdupq_n_f32(cell.gi_g[3]),
                            ),
                        );
                        gb_sum = core::arch::aarch64::vaddq_f32(
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt0, cell.gi_b[0]),
                                wt1,
                                core::arch::aarch64::vdupq_n_f32(cell.gi_b[1]),
                            ),
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt2, cell.gi_b[2]),
                                wt3,
                                core::arch::aarch64::vdupq_n_f32(cell.gi_b[3]),
                            ),
                        );
                        ao_sum = core::arch::aarch64::vaddq_f32(
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt0, cell.ao[0]),
                                wt1,
                                core::arch::aarch64::vdupq_n_f32(cell.ao[1]),
                            ),
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vmulq_n_f32(wt2, cell.ao[2]),
                                wt3,
                                core::arch::aarch64::vdupq_n_f32(cell.ao[3]),
                            ),
                        );
                    }
                } else {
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
                        let wt_raw: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vfmaq_f32(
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
            smooth_tris: Vec::new(),
            nanite_dags_cache: Vec::new(),
            cached_rdg_schedule: RenderGraphSchedule3D::default(),
            cached_rdg_key: 0,
            last_executed_rdg_passes: 0,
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
            sky_lut: Vec::new(),
            sky_lut_key: 0,
            aces_lut: Self::build_aces3d_lut(),
            reserved_object_cap: 0,
            reserved_mesh_cap: 0,
        }
    }
}

/// High-FPS UE5-class Deferred GGX PBR + Persistent Multi-Core Tiled SIMD BVH4/BVH8 + Lumen GI + Volumetric Fog + SIMD Bloom + Morphological AA/TAA renderer.
impl Renderer3D {
    /// Builds the 1025-entry L1-resident ACES filmic + sRGB gamma LUT for zero-`powf` sky and scalar tonemapping.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Precomputed sRGB byte LUT of length `ACES3D_LUT_SIZE`.
    #[must_use]
    fn build_aces3d_lut() -> Vec<u8> {
        let mut table: Vec<u8> = Vec::with_capacity(ACES3D_LUT_SIZE);
        let max_idx_f: f32 = (ACES3D_LUT_SIZE - 1) as f32;
        for slot in 0..ACES3D_LUT_SIZE {
            if slot + 1 >= ACES3D_LUT_SIZE {
                table.push(255);
            } else {
                let norm_u: f32 = (slot as f32) / max_idx_f;
                let linear_val: f32 = ACES3D_LUT_KNEE * norm_u / (1.0 - norm_u);
                let num: f32 = linear_val * (2.51 * linear_val + 0.03);
                let den: f32 = linear_val * (2.43 * linear_val + 0.59) + 0.14;
                let mapped: f32 = (num / den).clamp(0.0, 1.0);
                let srgb: f32 = mapped.powf(1.0 / 2.2);
                table.push((srgb.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            }
        }
        table
    }

    /// Maps a linear HDR RGB triple to RGBA8 via `aces_lut` with zero `powf` calls.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Precomputed ACES+sRGB LUT (`ACES3D_LUT_SIZE`).
    /// - `Vec3` - Exposed linear HDR radiance.
    ///
    /// # Returns
    ///
    /// - `[u8; 4]` - Tone-mapped RGBA8 pixel with opaque alpha `255`.
    #[inline(always)]
    #[must_use]
    fn lut_aces3d_rgba8(aces_lut: &[u8], exposed: Vec3) -> [u8; 4] {
        let max_idx: usize = ACES3D_LUT_SIZE - 1;
        let max_f: f32 = max_idx as f32;
        let rx: f32 = exposed.get_x().max(0.0);
        let gx: f32 = exposed.get_y().max(0.0);
        let bx: f32 = exposed.get_z().max(0.0);
        let ri: usize = (((rx / (rx + ACES3D_LUT_KNEE)) * max_f + 0.5) as usize).min(max_idx);
        let gi: usize = (((gx / (gx + ACES3D_LUT_KNEE)) * max_f + 0.5) as usize).min(max_idx);
        let bi: usize = (((bx / (bx + ACES3D_LUT_KNEE)) * max_f + 0.5) as usize).min(max_idx);
        [aces_lut[ri], aces_lut[gi], aces_lut[bi], 255]
    }

    /// Deterministic fast 2D hash returning `[0.0, 1.0]` for procedural 3D atmospheric cloud strata and night stars.
    ///
    /// # Arguments
    ///
    /// - `i32` - Integer cell X coordinate.
    /// - `i32` - Integer cell Y coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Pseudo-random scalar in `[0.0, 1.0]`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn sky_hash_2d(ix: i32, iy: i32) -> f32 {
        let mut bits: u32 = (ix as u32)
            .wrapping_mul(374_761_393)
            .wrapping_add((iy as u32).wrapping_mul(668_265_263));
        bits = (bits ^ (bits >> 13)).wrapping_mul(1_274_126_177);
        bits ^= bits >> 16;
        ((bits & 0x00FF_FFFF) as f32) * (1.0 / 16_777_215.0)
    }

    /// Smooth cubic Hermite value noise for layered volumetric-look sky clouds.
    ///
    /// # Arguments
    ///
    /// - `f32` - Continuous U coordinate.
    /// - `f32` - Continuous V coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Interpolated noise sample in `[0.0, 1.0]`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn sky_value_noise(coord_u: f32, coord_v: f32) -> f32 {
        let fu: f32 = coord_u.floor();
        let fv: f32 = coord_v.floor();
        let iu: i32 = fu as i32;
        let iv: i32 = fv as i32;
        let tu: f32 = coord_u - fu;
        let tv: f32 = coord_v - fv;
        let su: f32 = tu * tu * (3.0 - 2.0 * tu);
        let sv: f32 = tv * tv * (3.0 - 2.0 * tv);
        #[cfg(target_arch = "aarch64")]
        let [v00, v10, v01, v11]: [f32; 4] = {
            let u0: u32 = iu as u32;
            let y0: u32 = iv as u32;
            // SAFETY: Static 4-element offset tables are valid; NEON is mandatory on `aarch64`.
            unsafe {
                let ix_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vaddq_u32(
                    core::arch::aarch64::vdupq_n_u32(u0),
                    core::arch::aarch64::vld1q_u32(SKY_NOISE_DX_OFF.as_ptr()),
                );
                let iy_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vaddq_u32(
                    core::arch::aarch64::vdupq_n_u32(y0),
                    core::arch::aarch64::vld1q_u32(SKY_NOISE_DY_OFF.as_ptr()),
                );
                let mut bits: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vaddq_u32(
                    core::arch::aarch64::vmulq_n_u32(ix_v, 374_761_393),
                    core::arch::aarch64::vmulq_n_u32(iy_v, 668_265_263),
                );
                bits = core::arch::aarch64::vmulq_n_u32(
                    core::arch::aarch64::veorq_u32(
                        bits,
                        core::arch::aarch64::vshrq_n_u32::<13>(bits),
                    ),
                    1_274_126_177,
                );
                bits = core::arch::aarch64::veorq_u32(
                    bits,
                    core::arch::aarch64::vshrq_n_u32::<16>(bits),
                );
                bits = core::arch::aarch64::vandq_u32(
                    bits,
                    core::arch::aarch64::vdupq_n_u32(0x00FF_FFFF),
                );
                let fv_out: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_n_f32(
                    core::arch::aarch64::vcvtq_f32_u32(bits),
                    1.0 / 16_777_215.0,
                );
                [
                    core::arch::aarch64::vgetq_lane_f32::<0>(fv_out),
                    core::arch::aarch64::vgetq_lane_f32::<1>(fv_out),
                    core::arch::aarch64::vgetq_lane_f32::<2>(fv_out),
                    core::arch::aarch64::vgetq_lane_f32::<3>(fv_out),
                ]
            }
        };
        #[cfg(not(target_arch = "aarch64"))]
        let [v00, v10, v01, v11]: [f32; 4] = [
            Self::sky_hash_2d(iu, iv),
            Self::sky_hash_2d(iu + 1, iv),
            Self::sky_hash_2d(iu, iv + 1),
            Self::sky_hash_2d(iu + 1, iv + 1),
        ];
        let top: f32 = v00 + (v10 - v00) * su;
        let bot: f32 = v01 + (v11 - v01) * su;
        top + (bot - top) * sv
    }

    /// Evaluates 4 independent 2D bilinear value-noise samples simultaneously in pure ARM64 NEON registers with zero stack spills.
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::float32x4_t` - 4-lane U coordinates.
    /// - `core::arch::aarch64::float32x4_t` - 4-lane V coordinates.
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::float32x4_t` - 4-lane interpolated noise values in `[0.0, 1.0]`.
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    #[must_use]
    unsafe fn sky_value_noise_4x(
        coord_u: core::arch::aarch64::float32x4_t,
        coord_v: core::arch::aarch64::float32x4_t,
    ) -> core::arch::aarch64::float32x4_t {
        // SAFETY: Caller guarantees ARM64 NEON availability; all intrinsics operate purely on SIMD registers.
        unsafe {
            let fu: core::arch::aarch64::float32x4_t = core::arch::aarch64::vrndmq_f32(coord_u);
            let fv: core::arch::aarch64::float32x4_t = core::arch::aarch64::vrndmq_f32(coord_v);
            let tu: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(coord_u, fu);
            let tv: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(coord_v, fv);
            let three: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(3.0);
            let two: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(2.0);
            let su: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                core::arch::aarch64::vmulq_f32(tu, tu),
                core::arch::aarch64::vfmsq_f32(three, two, tu),
            );
            let sv: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                core::arch::aarch64::vmulq_f32(tv, tv),
                core::arch::aarch64::vfmsq_f32(three, two, tv),
            );
            let one_u: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vdupq_n_u32(1);
            let u0: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vreinterpretq_u32_s32(core::arch::aarch64::vcvtq_s32_f32(fu));
            let u1: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vaddq_u32(u0, one_u);
            let y0: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vreinterpretq_u32_s32(core::arch::aarch64::vcvtq_s32_f32(fv));
            let y1: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vaddq_u32(y0, one_u);
            let u0_m: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vmulq_n_u32(u0, 374_761_393);
            let u1_m: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vmulq_n_u32(u1, 374_761_393);
            let y0_m: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vmulq_n_u32(y0, 668_265_263);
            let y1_m: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vmulq_n_u32(y1, 668_265_263);
            let finish_hash: fn(
                core::arch::aarch64::uint32x4_t,
            ) -> core::arch::aarch64::float32x4_t =
                |mut bits: core::arch::aarch64::uint32x4_t| -> core::arch::aarch64::float32x4_t {
                    bits = core::arch::aarch64::vmulq_n_u32(
                        core::arch::aarch64::veorq_u32(
                            bits,
                            core::arch::aarch64::vshrq_n_u32::<13>(bits),
                        ),
                        1_274_126_177,
                    );
                    bits = core::arch::aarch64::vandq_u32(
                        core::arch::aarch64::veorq_u32(
                            bits,
                            core::arch::aarch64::vshrq_n_u32::<16>(bits),
                        ),
                        core::arch::aarch64::vdupq_n_u32(0x00FF_FFFF),
                    );
                    core::arch::aarch64::vmulq_n_f32(
                        core::arch::aarch64::vcvtq_f32_u32(bits),
                        1.0 / 16_777_215.0,
                    )
                };
            let v00: core::arch::aarch64::float32x4_t =
                finish_hash(core::arch::aarch64::vaddq_u32(u0_m, y0_m));
            let v10: core::arch::aarch64::float32x4_t =
                finish_hash(core::arch::aarch64::vaddq_u32(u1_m, y0_m));
            let v01: core::arch::aarch64::float32x4_t =
                finish_hash(core::arch::aarch64::vaddq_u32(u0_m, y1_m));
            let v11: core::arch::aarch64::float32x4_t =
                finish_hash(core::arch::aarch64::vaddq_u32(u1_m, y1_m));
            let top: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vfmaq_f32(v00, core::arch::aarch64::vsubq_f32(v10, v00), su);
            let bot: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vfmaq_f32(v01, core::arch::aarch64::vsubq_f32(v11, v01), su);
            core::arch::aarch64::vfmaq_f32(top, core::arch::aarch64::vsubq_f32(bot, top), sv)
        }
    }

    /// Multi-octave domain-rotated fractional Brownian motion for layered cirrus and backlit cumulus clouds.
    ///
    /// # Arguments
    ///
    /// - `f32` - Cloud dome X coordinate.
    /// - `f32` - Cloud dome Z coordinate.
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized cloud density in `[0.0, 1.0]`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn sky_cloud_fbm(coord_x: f32, coord_z: f32) -> f32 {
        let mut sum: f32 = 0.0;
        let mut amp: f32 = 0.54;
        let mut norm: f32 = 0.0;
        let mut px: f32 = coord_x;
        let mut pz: f32 = coord_z;
        for _ in 0..4usize {
            sum += Self::sky_value_noise(px, pz) * amp;
            norm += amp;
            let nx: f32 = px * 1.72 - pz * 0.58 + 11.4;
            let nz: f32 = px * 0.58 + pz * 1.72 + 6.7;
            px = nx;
            pz = nz;
            amp *= 0.50;
        }
        if norm > 0.0 { sum / norm } else { 0.0 }
    }

    /// Computes a deterministic 64-bit key fingerprinting `sun` lighting and atmosphere colors.
    ///
    /// # Arguments
    ///
    /// - `&DirectionalLight3D` - Active directional sun & sky configuration.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero fingerprint invalidating the sky LUT on atmosphere changes.
    #[must_use]
    fn sky_sun_fingerprint(sun: &DirectionalLight3D) -> u64 {
        let dir: Vec3 = sun.get_direction();
        let hor: Vec3 = sun.get_sky_horizon();
        let zen: Vec3 = sun.get_sky_zenith();
        let col: Vec3 = sun.get_color();
        let words: [u32; 13] = [
            dir.get_x().to_bits(),
            dir.get_y().to_bits(),
            dir.get_z().to_bits(),
            hor.get_x().to_bits(),
            hor.get_y().to_bits(),
            hor.get_z().to_bits(),
            zen.get_x().to_bits(),
            zen.get_y().to_bits(),
            zen.get_z().to_bits(),
            col.get_x().to_bits(),
            col.get_y().to_bits(),
            col.get_z().to_bits(),
            sun.get_time_of_day().to_bits(),
        ];
        let mut hash: u64 = 0xCBF2_9CE4_8422_2325;
        for word in words.into_iter() {
            hash ^= word as u64;
            hash = hash.wrapping_mul(0x0100_0000_01B3);
        }
        hash.max(1)
    }

    /// Evaluates physically inspired Rayleigh + Mie sky radiance with layered backlit clouds and night starfield along `dir` (excluding the sharp solar core added at full pixel resolution).
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Unit view or reflection direction.
    /// - `&DirectionalLight3D` - Active sky & sun lighting parameters.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR atmospheric dome radiance.
    #[must_use]
    fn eval_atmospheric_dome(dir: Vec3, sun: &DirectionalLight3D) -> Vec3 {
        let up: f32 = dir.get_y().clamp(0.0, 1.0);
        let elev_mix: f32 = up.powf(0.58);
        let horizon_band: f32 = (1.0 - up) * (1.0 - up) * (1.0 - up);
        let sun_dir: Vec3 = sun.get_direction();
        let sun_col: Vec3 = sun.get_color();
        let sun_dot: f32 = dir.dot(sun_dir).max(0.0);
        let sd2: f32 = sun_dot * sun_dot;
        let sd4: f32 = sd2 * sd2;
        let sd8: f32 = sd4 * sd4;
        let hour: f32 = sun.get_time_of_day().rem_euclid(24.0);
        let is_night: bool = !(5.8..=19.2).contains(&hour);
        let is_sunset: bool = (5.5..7.5).contains(&hour) || (16.5..19.5).contains(&hour);
        let mut col: Vec3 = sun
            .get_sky_horizon()
            .lerp(sun.get_sky_zenith(), elev_mix)
            .add(sun.get_sky_horizon().scale(horizon_band * 0.22));
        let mie_strength: f32 = if is_sunset {
            0.55
        } else if is_night {
            0.18
        } else {
            0.34
        };
        col = col.add(
            sun_col.scale((sd4 * 0.24 + sd8 * 0.42 + horizon_band * sd2 * 0.38) * mie_strength),
        );
        if is_night && up > 0.08 {
            let star_u: f32 = (dir.get_x() / (up + 0.35)) * 42.0;
            let star_v: f32 = (dir.get_z() / (up + 0.35)) * 42.0;
            let star_h: f32 = Self::sky_hash_2d(star_u.floor() as i32, star_v.floor() as i32);
            if star_h > 0.992 {
                let star_bright: f32 = ((star_h - 0.992) * 125.0) * (up * 1.4).clamp(0.0, 1.0);
                col = col.add(Vec3::new(0.85, 0.92, 1.15).scale(star_bright * 1.45));
            }
        }
        if up > 0.012 {
            let proj_inv: f32 = 1.0 / (up + 0.16);
            let cloud_east: f32 = dir.get_x() * proj_inv * 0.72;
            let cloud_north: f32 = dir.get_z() * proj_inv * 0.72;
            let warp_east: f32 =
                Self::sky_value_noise(cloud_east * 0.72 + 2.3, cloud_north * 0.72 - 1.9) - 0.5;
            let warp_north: f32 =
                Self::sky_value_noise(cloud_east * 0.72 - 4.1, cloud_north * 0.72 + 3.6) - 0.5;
            let warped_east: f32 = cloud_east + warp_east * 0.82;
            let warped_north: f32 = cloud_north + warp_north * 0.68;
            let fbm_cloud: f32 = Self::sky_cloud_fbm(warped_east, warped_north);
            let detail_noise: f32 =
                Self::sky_value_noise(warped_east * 4.6 - 2.7, warped_north * 4.6 + 6.3);
            let billow: f32 = 1.0 - (detail_noise * 2.0 - 1.0).abs();
            let raw_cloud: f32 = fbm_cloud * 0.78 + billow * 0.22;
            let rim_near: f32 = Self::sky_cloud_fbm(
                warped_east + sun_dir.get_x() * 0.16,
                warped_north + sun_dir.get_z() * 0.16,
            );
            let rim_far: f32 = Self::sky_cloud_fbm(
                warped_east + sun_dir.get_x() * 0.36,
                warped_north + sun_dir.get_z() * 0.36,
            );
            let horizon_fade: f32 =
                ((up - 0.012) * 8.5).clamp(0.0, 1.0) * (1.0 - ((up - 0.74) * 4.0).clamp(0.0, 1.0));
            let density_thresh: f32 = if is_night { 0.40 } else { 0.45 };
            let cov: f32 = ((raw_cloud - density_thresh) * 3.1).clamp(0.0, 1.0);
            let density: f32 = cov * cov * (3.0 - 2.0 * cov);
            let cloud_alpha: f32 = density * horizon_fade * 0.84;
            if cloud_alpha > 0.005 {
                let od_sun: f32 =
                    (rim_near - 0.43).max(0.0) * 1.65 + (rim_far - 0.43).max(0.0) * 1.15;
                let beer: f32 = (-od_sun * 2.2).exp();
                let powder: f32 = 1.0 - (-density * 3.6).exp();
                let silver_rim: f32 = (beer * (0.62 + 0.56 * powder)
                    + (raw_cloud - rim_near) * 1.55
                    + 0.18
                    + sd4 * 0.35)
                    .clamp(0.0, 1.0);
                let cloud_col: Vec3 = if is_sunset {
                    let base_shadow: Vec3 = Vec3::new(0.14, 0.17, 0.24);
                    let warm_belly: Vec3 = Vec3::new(1.05, 0.62, 0.34);
                    let gold_rim: Vec3 = Vec3::new(2.05, 1.38, 0.72);
                    base_shadow
                        .lerp(
                            warm_belly,
                            (0.25 + 0.75 * horizon_band + sd2 * 0.45).clamp(0.0, 1.0),
                        )
                        .add(gold_rim.scale(silver_rim * 0.88))
                } else if is_night {
                    let storm_core: Vec3 = Vec3::new(0.022, 0.028, 0.044);
                    let urban_glow: Vec3 = Vec3::new(0.068, 0.062, 0.056).lerp(
                        Vec3::new(0.048, 0.058, 0.078),
                        (dir.get_x() * 0.5 + 0.5).clamp(0.0, 1.0),
                    );
                    storm_core
                        .lerp(urban_glow, (horizon_band * 0.85 + 0.18).clamp(0.0, 1.0))
                        .add(sun_col.scale(silver_rim * 0.35))
                } else {
                    let cool_base: Vec3 = Vec3::new(0.42, 0.52, 0.68);
                    let bright_top: Vec3 = Vec3::new(1.32, 1.30, 1.26);
                    cool_base.lerp(bright_top, silver_rim)
                };
                col = col.lerp(cloud_col, cloud_alpha);
            }
            let cirrus_east: f32 = dir.get_x() * proj_inv * 1.85;
            let cirrus_north: f32 = dir.get_z() * proj_inv * 0.54;
            let cirrus_warp: f32 =
                Self::sky_value_noise(cirrus_east * 0.9, cirrus_north * 0.9) - 0.5;
            let cirrus_noise: f32 = Self::sky_value_noise(
                (cirrus_east + cirrus_warp * 0.85) * 1.6,
                (cirrus_north + cirrus_warp * 0.22) * 1.6,
            ) * 0.62
                + Self::sky_value_noise(
                    (cirrus_east + cirrus_warp * 0.85) * 3.8 + 3.7,
                    (cirrus_north + cirrus_warp * 0.22) * 3.8 - 1.5,
                ) * 0.38;
            let cirrus_ratio: f32 = ((cirrus_noise - 0.56) * 3.4).clamp(0.0, 1.0);
            let cirrus_alpha: f32 = cirrus_ratio
                * cirrus_ratio
                * (3.0 - 2.0 * cirrus_ratio)
                * ((up - 0.08) * 5.0).clamp(0.0, 1.0)
                * 0.24;
            if cirrus_alpha > 0.005 {
                let cir_col: Vec3 = Vec3::new(0.92, 0.94, 0.98).lerp(sun_col, 0.24);
                col = col.lerp(cir_col, cirrus_alpha);
            }
        }
        col
    }

    /// Rebuilds the pre-baked hemi-octahedral `sky_lut` only when `sun` changes (`0.00 ms` steady state).
    ///
    /// # Arguments
    ///
    /// - `&DirectionalLight3D` - Active directional sun & sky configuration.
    fn ensure_sky_lut(&mut self, sun: &DirectionalLight3D) {
        let key: u64 = Self::sky_sun_fingerprint(sun);
        let needed: usize = SKY3D_LUT_W * SKY3D_LUT_H;
        let Self {
            sky_lut,
            sky_lut_key,
            ..
        } = self;
        if *sky_lut_key == key && sky_lut.len() == needed {
            return;
        }
        if sky_lut.len() != needed {
            sky_lut.resize(needed, [0.0; 3]);
        }
        let inv_w: f32 = 1.0 / ((SKY3D_LUT_W - 1) as f32);
        let inv_h: f32 = 1.0 / ((SKY3D_LUT_H - 1) as f32);
        let lut_ptr: usize = sky_lut.as_mut_ptr() as usize;
        let sun_copy: DirectionalLight3D = *sun;
        parallel_for_ranges(SKY3D_LUT_H, 16, |y0: usize, y1: usize| {
            let base: *mut [f32; 3] = lut_ptr as *mut [f32; 3];
            for row_idx in y0..y1 {
                let sv: f32 = (row_idx as f32) * inv_h * 2.0 - 1.0;
                // SAFETY: `parallel_for_ranges` partitions `[0, SKY3D_LUT_H)` into disjoint rows of `sky_lut`.
                let row: &mut [[f32; 3]] =
                    unsafe { from_raw_parts_mut(base.add(row_idx * SKY3D_LUT_W), SKY3D_LUT_W) };
                for (col_idx, dst) in row.iter_mut().enumerate() {
                    let su: f32 = (col_idx as f32) * inv_w * 2.0 - 1.0;
                    let oct_px: f32 = 0.5 * (su + sv);
                    let oct_pz: f32 = 0.5 * (su - sv);
                    let oct_py: f32 = (1.0 - oct_px.abs() - oct_pz.abs()).max(0.0);
                    let dir: Vec3 = Vec3::new(oct_px, oct_py, oct_pz).normalize();
                    let col: Vec3 = Self::eval_atmospheric_dome(dir, &sun_copy);
                    *dst = [col.get_x(), col.get_y(), col.get_z()];
                }
            }
        });
        *sky_lut_key = key;
    }

    /// Bilinearly samples the pre-baked hemi-octahedral `sky_lut` along unnormalized or unit ray `dir` and adds full-resolution solar/lunar disk radiance.
    ///
    /// # Arguments
    ///
    /// - `&[[f32; 3]]` - Pre-baked hemi-octahedral sky dome LUT (`SKY3D_LUT_W * SKY3D_LUT_H`).
    /// - `Vec3` - View or reflection ray direction.
    /// - `&DirectionalLight3D` - Active directional sun & sky configuration.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR sky radiance including clouds, stars, and crisp sun/moon disk.
    #[inline(always)]
    #[must_use]
    fn sample_sky_lut(sky_lut: &[[f32; 3]], dir: Vec3, sun: &DirectionalLight3D) -> Vec3 {
        if sky_lut.len() < SKY3D_LUT_W * SKY3D_LUT_H {
            return Self::sample_sky(dir, sun);
        }
        let rx: f32 = dir.get_x();
        let ry: f32 = dir.get_y().max(0.0);
        let rz: f32 = dir.get_z();
        let inv_l1: f32 = 1.0 / (rx.abs() + ry + rz.abs()).max(1.0e-5);
        let oct_px: f32 = rx * inv_l1;
        let oct_pz: f32 = rz * inv_l1;
        let max_x: usize = SKY3D_LUT_W - 1;
        let max_y: usize = SKY3D_LUT_H - 1;
        let lut_u: f32 =
            ((0.5 * (oct_px + oct_pz) + 0.5) * (max_x as f32)).clamp(0.0, max_x as f32);
        let lut_v: f32 =
            ((0.5 * (oct_px - oct_pz) + 0.5) * (max_y as f32)).clamp(0.0, max_y as f32);
        let x0: usize = (lut_u as usize).min(max_x);
        let y0: usize = (lut_v as usize).min(max_y);
        let x1: usize = (x0 + 1).min(max_x);
        let y1: usize = (y0 + 1).min(max_y);
        let tx: f32 = lut_u - (x0 as f32);
        let ty: f32 = lut_v - (y0 as f32);
        let om_tx: f32 = 1.0 - tx;
        let om_ty: f32 = 1.0 - ty;
        let w00: f32 = om_tx * om_ty;
        let w10: f32 = tx * om_ty;
        let w01: f32 = om_tx * ty;
        let w11: f32 = tx * ty;
        let r0: usize = y0 * SKY3D_LUT_W;
        let r1: usize = y1 * SKY3D_LUT_W;
        let c00: [f32; 3] = sky_lut[r0 + x0];
        let c10: [f32; 3] = sky_lut[r0 + x1];
        let c01: [f32; 3] = sky_lut[r1 + x0];
        let c11: [f32; 3] = sky_lut[r1 + x1];
        let mut col: Vec3 = Vec3::new(
            c00[0] * w00 + c10[0] * w10 + c01[0] * w01 + c11[0] * w11,
            c00[1] * w00 + c10[1] * w10 + c01[1] * w01 + c11[1] * w11,
            c00[2] * w00 + c10[2] * w10 + c01[2] * w01 + c11[2] * w11,
        );
        let sun_dir: Vec3 = sun.get_direction();
        let raw_dot: f32 = dir.dot(sun_dir);
        if raw_dot > 0.0 {
            let dir_len_sq: f32 = dir.length_sq();
            if raw_dot * raw_dot > (0.94 * 0.94) * dir_len_sq {
                let sun_dot: f32 = raw_dot / dir_len_sq.sqrt().max(1.0e-5);
                if sun_dot > 0.9945 {
                    let disk: f32 = ((sun_dot - 0.9945) * (1.0 / 0.0055)).clamp(0.0, 1.0);
                    let disk_s: f32 = disk * disk * (3.0 - 2.0 * disk);
                    col = col.add(sun.get_color().scale(disk_s * 4.2 + 0.55));
                } else if sun_dot > 0.94 {
                    let halo: f32 = ((sun_dot - 0.94) * (1.0 / 0.06)).clamp(0.0, 1.0);
                    let h2: f32 = halo * halo;
                    col = col.add(sun.get_color().scale(h2 * h2 * 0.65));
                }
            }
        }
        col
    }

    /// Evaluates physically inspired Rayleigh + Mie atmospheric sky, clouds, and HDR solar disk radiance along `dir`.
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
        let mut col: Vec3 = Self::eval_atmospheric_dome(dir, sun);
        let sun_dot: f32 = dir.dot(sun.get_direction()).max(0.0);
        if sun_dot > 0.9945 {
            let disk: f32 = ((sun_dot - 0.9945) * (1.0 / 0.0055)).clamp(0.0, 1.0);
            let disk_s: f32 = disk * disk * (3.0 - 2.0 * disk);
            col = col.add(sun.get_color().scale(disk_s * 4.2 + 0.55));
        } else if sun_dot > 0.94 {
            let halo: f32 = ((sun_dot - 0.94) * (1.0 / 0.06)).clamp(0.0, 1.0);
            let h2: f32 = halo * halo;
            col = col.add(sun.get_color().scale(h2 * h2 * 0.65));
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
                let mut v_w: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                    core::arch::aarch64::vdupq_n_f32(inv_w),
                    core::arch::aarch64::vdupq_n_f32(d_inv_w_dx),
                    core::arch::aarch64::vld1q_f32(LANE_IDX_0123.as_ptr()),
                );
                let v_step: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(d_inv_w_dx * 4.0);
                let v_tid: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vdupq_n_u32(tri_id);
                while idx + 4 <= len {
                    let cur_d: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vld1q_f32(d_ptr.add(idx));
                    let cmp: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vcgtq_f32(v_w, cur_d);
                    if core::arch::aarch64::vmaxvq_u32(cmp) != 0 {
                        wrote = true;
                        if core::arch::aarch64::vminvq_u32(cmp) != 0 {
                            core::arch::aarch64::vst1q_f32(d_ptr.add(idx), v_w);
                            core::arch::aarch64::vst1q_u32(g_ptr.add(idx), v_tid);
                        } else {
                            let cur_g: core::arch::aarch64::uint32x4_t =
                                core::arch::aarch64::vld1q_u32(g_ptr.add(idx));
                            let next_d: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vbslq_f32(cmp, v_w, cur_d);
                            let next_g: core::arch::aarch64::uint32x4_t =
                                core::arch::aarch64::vbslq_u32(cmp, v_tid, cur_g);
                            core::arch::aarch64::vst1q_f32(d_ptr.add(idx), next_d);
                            core::arch::aarch64::vst1q_u32(g_ptr.add(idx), next_g);
                        }
                    }
                    v_w = core::arch::aarch64::vaddq_f32(v_w, v_step);
                    idx += 4;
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
        let _: usize = frame_idx_cur;
        let gi_ring_offset: usize = 0;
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
            let bin_start: usize = inputs.tile_offsets[tile_id] as usize;
            let bin_end: usize = inputs.tile_offsets[tile_id + 1] as usize;
            if bin_start == bin_end {
                for ly in 0..th {
                    let dst_off: usize = (py0 + ly) * width_val + px0;
                    // SAFETY: Tiles cover strictly disjoint `(px0..px1) x (py0..py1)` rectangles inside the global G-Buffer.
                    unsafe {
                        from_raw_parts_mut((depth_base as *mut f32).add(dst_off), tw).fill(0.0);
                        from_raw_parts_mut((gtri_base as *mut u32).add(dst_off), tw).fill(u32::MAX);
                    }
                }
                if let (Some(gx0), Some(gy0)) = (px0.checked_div(step), py0.checked_div(step)) {
                    let gx1: usize = px1.div_ceil(step).min(gw);
                    let gy1: usize = py1.div_ceil(step).min(gh);
                    for gy in gy0..gy1 {
                        let row_p: usize = gy * gw;
                        for gx in gx0..gx1 {
                            // SAFETY: Probe rectangle `(gx0..gx1) x (gy0..gy1)` is strictly disjoint across tiles.
                            unsafe {
                                probe_ptrs.write_invalid(row_p + gx);
                            }
                        }
                    }
                }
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
                let w0_row: f32 = tri.dw_dy[0].mul_add(dy, tri.w_start[0]);
                let w1_row: f32 = tri.dw_dy[1].mul_add(dy, tri.w_start[1]);
                let w2_row: f32 = tri.dw_dy[2].mul_add(dy, tri.w_start[2]);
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
                let mut edge_kind: [i8; 3] = [0; 3];
                let mut k_edge: [f32; 3] = [w0_row + 1e-5, w1_row + 1e-5, w2_row + 1e-5];
                let mut dk_edge: [f32; 3] = tri.dw_dy;
                for event_ref in 0..3usize {
                    let slope: f32 = slopes[event_ref];
                    if slope > 1e-9 {
                        edge_kind[event_ref] = 1;
                        k_edge[event_ref] *= neg_inv_slopes[event_ref];
                        dk_edge[event_ref] *= neg_inv_slopes[event_ref];
                    } else if slope < -1e-9 {
                        edge_kind[event_ref] = -1;
                        k_edge[event_ref] *= neg_inv_slopes[event_ref];
                        dk_edge[event_ref] *= neg_inv_slopes[event_ref];
                    }
                }
                for _py in py_start..=py_end {
                    let mut k_lo: f32 = k_tile_min_f;
                    let mut k_hi: f32 = k_tile_max_f;
                    let mut valid_span: bool = true;
                    for event_ref in 0..3usize {
                        let kind: i8 = edge_kind[event_ref];
                        if kind > 0 {
                            k_lo = k_lo.max(k_edge[event_ref].ceil());
                        } else if kind < 0 {
                            k_hi = k_hi.min(k_edge[event_ref].floor());
                        } else if k_edge[event_ref] < 0.0 {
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
                    k_edge[0] += dk_edge[0];
                    k_edge[1] += dk_edge[1];
                    k_edge[2] += dk_edge[2];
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
                    let mut tid_raw_4: [u32; 4] = [u32::MAX; 4];
                    let mut p_idx_4: [usize; 4] = [0; 4];
                    let mut l_off_4: [usize; 4] = [0; 4];
                    let mut px_4: [usize; 4] = [0; 4];
                    let mut py_4: [usize; 4] = [0; 4];
                    let mut any_geom_4: bool = false;
                    for lane in 0..4 {
                        let (gx, gy): (usize, usize) = coords[lane];
                        if gx >= gx1 || gy >= gy1 {
                            continue;
                        }
                        let pidx: usize = gy * gw + gx;
                        let px: usize = (gx * step + half_step).min(width_val - 1);
                        let py: usize = (gy * step + half_step).min(height_val - 1);
                        let l_off: usize = (py - py0) * tw + (px - px0);
                        let tid: u32 = local_gtri[l_off];
                        p_idx_4[lane] = pidx;
                        l_off_4[lane] = l_off;
                        px_4[lane] = px;
                        py_4[lane] = py;
                        tid_raw_4[lane] = tid;
                        if tid == u32::MAX {
                            // SAFETY: Probe index `(gx, gy)` belongs exclusively to this tile.
                            unsafe {
                                probe_ptrs.write_invalid(pidx);
                            }
                        } else {
                            any_geom_4 = true;
                        }
                    }
                    if !any_geom_4 {
                        gx_base += 2;
                        continue;
                    }
                    let mut valid_mask: u8 = 0;
                    let mut shadow_mask: u8 = 0;
                    let mut refl_mask: u8 = 0;
                    let mut gi_mask: u8 = 0;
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
                    let mut prev_valid_mask: u8 = 0;
                    let mut prev_shadow_4: [f32; 4] = [1.0; 4];
                    let mut prev_refl_4: [Vec3; 4] = [frame_context.sun.get_sky_horizon(); 4];
                    let mut prev_gi_4: [Vec3; 4] = [Vec3::zero(); 4];
                    let mut prev_ao_4: [f32; 4] = [1.0; 4];
                    for lane in 0..4 {
                        let tid: u32 = tid_raw_4[lane];
                        if tid == u32::MAX {
                            continue;
                        }
                        let (gx, gy): (usize, usize) = coords[lane];
                        let pidx: usize = p_idx_4[lane];
                        let px: usize = px_4[lane];
                        let py: usize = py_4[lane];
                        let l_off: usize = l_off_4[lane];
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
                        if (reuse_block || inputs.same_camera_pose)
                            && let Some(prev) = inputs.prev_probes
                        {
                            let reproj_cand: Option<(usize, f32)> = if inputs.same_camera_pose {
                                Some((pidx, depth))
                            } else {
                                LumenRadianceCache::reproject_world_to_prev_probe(
                                    world_p,
                                    &inputs.prev_view_proj,
                                    inputs.prev_render_dims,
                                    (inputs.prev_rt_step, inputs.prev_gw, inputs.prev_gh),
                                )
                                .map(
                                    |reproj: LumenReprojectedProbe| {
                                        (reproj.get_prev_index(), reproj.get_prev_depth())
                                    },
                                )
                            };
                            if let Some((prev_idx, reproj_depth)) = reproj_cand
                                && prev_idx < prev.valid.len()
                                && prev.valid[prev_idx] != 0
                            {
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
                                let d_tol: f32 = reproj_depth.mul_add(0.08, 0.25);
                                if wdist_sq <= max_wdist * max_wdist
                                    && ndot >= 0.94
                                    && (reproj_depth - prev.depth[prev_idx]).abs() <= d_tol
                                {
                                    let p_sh: f32 = prev.shadow[prev_idx];
                                    let p_rf: Vec3 = Vec3::new(
                                        prev.refl_r[prev_idx],
                                        prev.refl_g[prev_idx],
                                        prev.refl_b[prev_idx],
                                    );
                                    let p_gi: Vec3 = Vec3::new(
                                        prev.gi_r[prev_idx],
                                        prev.gi_g[prev_idx],
                                        prev.gi_b[prev_idx],
                                    );
                                    let p_ao: f32 = prev.ao[prev_idx];
                                    if reuse_block {
                                        out_shadow[lane] = p_sh;
                                        out_refl[lane] = p_rf;
                                        out_gi[lane] = p_gi;
                                        out_ao[lane] = p_ao;
                                        reproj_hits += 1;
                                        continue;
                                    }
                                    prev_valid_mask |= bit;
                                    prev_shadow_4[lane] = p_sh;
                                    prev_refl_4[lane] = p_rf;
                                    prev_gi_4[lane] = p_gi;
                                    prev_ao_4[lane] = p_ao;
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
                        let blue_slot: usize = (gx.wrapping_mul(73) ^ gy.wrapping_mul(151)) & 15;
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
                            if depth > 52.0 || (tri.mat_refl < 0.30 && depth > 34.0) {
                                out_refl[lane] =
                                    Self::sample_sky_lut(inputs.sky_lut, rdir, &frame_context.sun);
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
                            if depth > 48.0 {
                                out_gi[lane] = out_gi[lane]
                                    .add(frame_context.sun.get_sky_horizon().scale(0.18));
                                out_ao[lane] = 0.88;
                            } else if depth > 22.0
                                && let Some(cache) = inputs.lumen_cache
                                && let Some((cached_irrad, cached_ao, _)) = cache.lookup(
                                    world_p,
                                    tri.shade_n,
                                    frame_context.camera_position,
                                )
                            {
                                out_gi[lane] = out_gi[lane].add(cached_irrad.scale(0.36));
                                out_ao[lane] = cached_ao;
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
                                                None => Self::sample_sky_lut(
                                                    inputs.sky_lut,
                                                    r2,
                                                    &frame_context.sun,
                                                ),
                                            };
                                        hit_rad = hit_rad.lerp(
                                            bounce2,
                                            (hit_mat.get_reflectivity() * 0.45).clamp(0.0, 0.5),
                                        );
                                    }
                                    hit_rad
                                }
                                None => {
                                    Self::sample_sky_lut(inputs.sky_lut, rdir, &frame_context.sun)
                                }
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
                                        Self::sample_sky_lut(
                                            inputs.sky_lut,
                                            gdir,
                                            &frame_context.sun,
                                        )
                                        .scale(0.20),
                                    );
                                    out_ao[lane] = 1.0;
                                }
                            }
                        }
                    }
                    let mut blend_m: u8 = prev_valid_mask;
                    while blend_m != 0 {
                        let lane: usize = blend_m.trailing_zeros() as usize;
                        blend_m &= blend_m - 1;
                        let sh_diff: f32 = (out_shadow[lane] - prev_shadow_4[lane]).abs();
                        let sh_w: f32 = if sh_diff > 0.35 { 0.85 } else { 0.42 };
                        out_shadow[lane] =
                            prev_shadow_4[lane] + (out_shadow[lane] - prev_shadow_4[lane]) * sh_w;
                        let rf_delta: f32 = out_refl[lane].sub(prev_refl_4[lane]).length_sq();
                        let rf_w: f32 = if rf_delta > 0.45 { 0.85 } else { 0.45 };
                        out_refl[lane] = prev_refl_4[lane].lerp(out_refl[lane], rf_w);
                        out_gi[lane] = prev_gi_4[lane].lerp(out_gi[lane], 0.42);
                        out_ao[lane] = prev_ao_4[lane] + (out_ao[lane] - prev_ao_4[lane]) * 0.42;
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
        if !raw_valid[row_start..row_end].contains(&1) {
            dst.valid[..gw].fill(0);
            return;
        }
        let need_len: usize = (y1 + 1) * gw;
        let ptr_safe: bool = gw <= PROBE_ROW_STACK_CAP
            && raw_valid.len() >= need_len
            && raw_depth.len() >= need_len
            && raw_nx.len() >= need_len
            && raw_ny.len() >= need_len
            && raw_nz.len() >= need_len
            && raw_shadow.len() >= need_len
            && raw_rr.len() >= need_len
            && raw_rg.len() >= need_len
            && raw_rb.len() >= need_len
            && raw_gr.len() >= need_len
            && raw_gg.len() >= need_len
            && raw_gb.len() >= need_len
            && raw_ao.len() >= need_len;
        if ptr_safe {
            let p_val: *const u8 = raw_valid.as_ptr();
            let p_dep: *const f32 = raw_depth.as_ptr();
            let p_nx: *const f32 = raw_nx.as_ptr();
            let p_ny: *const f32 = raw_ny.as_ptr();
            let p_nz: *const f32 = raw_nz.as_ptr();
            let p_sh: *const f32 = raw_shadow.as_ptr();
            let p_rr: *const f32 = raw_rr.as_ptr();
            let p_rg: *const f32 = raw_rg.as_ptr();
            let p_rb: *const f32 = raw_rb.as_ptr();
            let p_gr: *const f32 = raw_gr.as_ptr();
            let p_gg: *const f32 = raw_gg.as_ptr();
            let p_gb: *const f32 = raw_gb.as_ptr();
            let p_ao: *const f32 = raw_ao.as_ptr();
            // SAFETY: `ptr_safe` proves all 13 `raw_*` slices have `len >= (y1 + 1) * gw` and `gw <= PROBE_ROW_STACK_CAP == dst.*.len()`.
            unsafe {
                for gx in 0..gw {
                    let idx: usize = row_start + gx;
                    if *p_val.add(idx) == 0 {
                        *dst.valid.as_mut_ptr().add(gx) = 0;
                        continue;
                    }
                    let c_depth: f32 = *p_dep.add(idx);
                    let c_nx: f32 = *p_nx.add(idx);
                    let c_ny: f32 = *p_ny.add(idx);
                    let c_nz: f32 = *p_nz.add(idx);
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
                            if *p_val.add(nb_i) == 0 {
                                continue;
                            }
                            let ndot: f32 = c_nx.mul_add(
                                *p_nx.add(nb_i),
                                c_ny.mul_add(*p_ny.add(nb_i), c_nz * (*p_nz.add(nb_i))),
                            );
                            if ndot < 0.75 {
                                continue;
                            }
                            let d_diff: f32 = (c_depth - *p_dep.add(nb_i)).abs();
                            if d_diff > depth_tol {
                                continue;
                            }
                            let spatial: f32 = if nx == gx { row_wt_center } else { row_wt_diag };
                            let width_val: f32 = spatial * (1.0 - d_diff * inv_depth_tol);
                            w_sum += width_val;
                            s_sum = (*p_sh.add(nb_i)).mul_add(width_val, s_sum);
                            rr_sum = (*p_rr.add(nb_i)).mul_add(width_val, rr_sum);
                            rg_sum = (*p_rg.add(nb_i)).mul_add(width_val, rg_sum);
                            rb_sum = (*p_rb.add(nb_i)).mul_add(width_val, rb_sum);
                            gi_r = (*p_gr.add(nb_i)).mul_add(width_val, gi_r);
                            gi_g = (*p_gg.add(nb_i)).mul_add(width_val, gi_g);
                            gi_b = (*p_gb.add(nb_i)).mul_add(width_val, gi_b);
                            ao_sum = (*p_ao.add(nb_i)).mul_add(width_val, ao_sum);
                        }
                    }
                    *dst.valid.as_mut_ptr().add(gx) = 1;
                    *dst.depth.as_mut_ptr().add(gx) = c_depth;
                    *dst.nx.as_mut_ptr().add(gx) = c_nx;
                    *dst.ny.as_mut_ptr().add(gx) = c_ny;
                    *dst.nz.as_mut_ptr().add(gx) = c_nz;
                    if w_sum > 1e-4 {
                        let inv_w: f32 = 1.0 / w_sum;
                        *dst.shadow.as_mut_ptr().add(gx) = s_sum * inv_w;
                        *dst.refl_r.as_mut_ptr().add(gx) = rr_sum * inv_w;
                        *dst.refl_g.as_mut_ptr().add(gx) = rg_sum * inv_w;
                        *dst.refl_b.as_mut_ptr().add(gx) = rb_sum * inv_w;
                        *dst.gi_r.as_mut_ptr().add(gx) = gi_r * inv_w;
                        *dst.gi_g.as_mut_ptr().add(gx) = gi_g * inv_w;
                        *dst.gi_b.as_mut_ptr().add(gx) = gi_b * inv_w;
                        *dst.ao.as_mut_ptr().add(gx) = ao_sum * inv_w;
                    } else {
                        *dst.shadow.as_mut_ptr().add(gx) = *p_sh.add(idx);
                        *dst.refl_r.as_mut_ptr().add(gx) = *p_rr.add(idx);
                        *dst.refl_g.as_mut_ptr().add(gx) = *p_rg.add(idx);
                        *dst.refl_b.as_mut_ptr().add(gx) = *p_rb.add(idx);
                        *dst.gi_r.as_mut_ptr().add(gx) = *p_gr.add(idx);
                        *dst.gi_g.as_mut_ptr().add(gx) = *p_gg.add(idx);
                        *dst.gi_b.as_mut_ptr().add(gx) = *p_gb.add(idx);
                        *dst.ao.as_mut_ptr().add(gx) = *p_ao.add(idx);
                    }
                }
            }
            return;
        }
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
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn recip_4x(item_val: [f32; 4]) -> [f32; 4] {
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

    /// Evaluates architectural curtain-wall mullions, multi-hue interior office depth gradients, and illuminated ground-floor retail storefronts for one world point.
    ///
    /// Analytically integrates a periodic unit-period pulse `[edge_a, edge_b)` over a pixel footprint `filter_w` so high-frequency stripes and window grids converge smoothly to their exact average coverage `edge_b - edge_a` at Nyquist without shimmering.
    ///
    /// # Arguments
    ///
    /// - `f32` - Continuous periodic pattern coordinate.
    /// - `f32` - Pulse rising edge inside `[0.0, 1.0)`.
    /// - `f32` - Pulse falling edge inside `(edge_a, 1.0]`.
    /// - `f32` - Screen-space derivative width in pattern-space units.
    ///
    /// # Returns
    ///
    /// - `f32` - Analytical box-filtered coverage in `[0.0, 1.0]`.
    #[inline(always)]
    #[must_use]
    fn box_pulse(coord: f32, edge_a: f32, edge_b: f32, filter_w: f32) -> f32 {
        let width: f32 = edge_b - edge_a;
        if filter_w >= 1.0 {
            return width.clamp(0.0, 1.0);
        }
        let fw: f32 = filter_w.max(1.0e-4);
        let x0: f32 = coord - 0.5 * fw;
        let x1: f32 = coord + 0.5 * fw;
        let f0: f32 = x0.floor();
        let f1: f32 = x1.floor();
        let i0: f32 = f0 * width + (x0 - f0 - edge_a).clamp(0.0, width);
        let i1: f32 = f1 * width + (x1 - f1 - edge_a).clamp(0.0, width);
        ((i1 - i0) / fw).clamp(0.0, 1.0)
    }

    /// Analytically integrates a single non-periodic interval `[lo, hi]` over a pixel footprint `filter_w`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Continuous coordinate.
    /// - `f32` - Interval lower bound.
    /// - `f32` - Interval upper bound.
    /// - `f32` - Pixel footprint width in coordinate units.
    ///
    /// # Returns
    ///
    /// - `f32` - Analytical box-filtered interval coverage in `[0.0, 1.0]`.
    #[inline(always)]
    #[must_use]
    fn box_band(coord: f32, lo: f32, hi: f32, filter_w: f32) -> f32 {
        let fw: f32 = filter_w.max(1.0e-4);
        let x0: f32 = coord - 0.5 * fw;
        let x1: f32 = coord + 0.5 * fw;
        ((x1.min(hi) - x0.max(lo)) / fw).clamp(0.0, 1.0)
    }

    /// Analytically integrates a step transition at `edge` over a pixel footprint `filter_w`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Continuous coordinate.
    /// - `f32` - Step transition position.
    /// - `f32` - Pixel footprint width in coordinate units.
    ///
    /// # Returns
    ///
    /// - `f32` - Analytical box-filtered step coverage in `[0.0, 1.0]`.
    #[inline(always)]
    #[must_use]
    fn box_step(coord: f32, edge: f32, filter_w: f32) -> f32 {
        let fw: f32 = filter_w.max(1.0e-4);
        ((coord - edge) / fw + 0.5).clamp(0.0, 1.0)
    }

    /// Computes the continuous unit horizontal wall tangent `(-nz, nx) / hypot(nx, nz)` eliminating 45-degree axis flips on chamfered, twisted, cylindrical, and rotated facades.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space shading normal of the building wall facet.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Normalized horizontal tangent `(tangent_x, tangent_z)` along the wall plane.
    #[inline(always)]
    #[must_use]
    fn facade_wall_tangent(shade_normal: Vec3) -> (f32, f32) {
        let nx: f32 = shade_normal.get_x();
        let nz: f32 = shade_normal.get_z();
        let horiz_len: f32 = (nx * nx + nz * nz).sqrt().max(1.0e-4);
        let inv_horiz: f32 = 1.0 / horiz_len;
        (-nz * inv_horiz, nx * inv_horiz)
    }

    /// Evaluates architectural curtain-wall glazing, sunlit office interiors, metallic mullions, and warm storefront bays with analytical Nyquist box-filter anti-aliasing and per-cell coherence blending.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32, f32, f32)` - `(u_coord, world_y, depth, inv_height)`.
    /// - `(Vec3, Vec3, f32)` - Base `(albedo, emissive, reflectivity)`.
    ///
    /// # Returns
    ///
    /// - `(Vec3, Vec3, f32)` - Updated `(albedo, emissive, reflectivity)`.
    #[inline(always)]
    #[must_use]
    fn eval_facade_detail(
        coords: (f32, f32, f32, f32),
        surf: (Vec3, Vec3, f32),
    ) -> (Vec3, Vec3, f32) {
        let (u_coord, world_y, depth, inv_height): (f32, f32, f32, f32) = coords;
        let (base, emissive, refl): (Vec3, Vec3, f32) = surf;
        let world_px_size: f32 = (depth * inv_height * 2.10).max(0.015);
        let spec_aa_damp: f32 = (1.0 - world_px_size * 0.22).clamp(0.45, 1.0);
        if world_y > 0.25 && world_y < 3.25 {
            let su: f32 = u_coord * 0.34;
            let su_fl: f32 = su.floor();
            let fy: f32 = (world_y - 0.25) * (1.0 / 3.0);
            let fw_su: f32 = world_px_size * 0.34;
            let fw_fy: f32 = world_px_size * (1.0 / 3.0);
            let pu: f32 = Self::box_pulse(su, 0.08, 0.92, fw_su);
            let pv: f32 = Self::box_band(fy, 0.08, 0.92, fw_fy);
            let pane_w: f32 = (pu * pv).clamp(0.0, 1.0);
            let frame_col: Vec3 = base.scale(0.55);
            if pane_w > 0.01 {
                let shop_t: f32 = ((fw_su.max(fw_fy) - 0.08) * (1.0 / 0.14)).clamp(0.0, 1.0);
                let cell_coh: f32 = 1.0 - shop_t * shop_t * (3.0 - 2.0 * shop_t);
                let (grad, eff_glow): (f32, Vec3) = if cell_coh <= 0.001 {
                    (0.84, Vec3::new(0.52, 0.43, 0.31))
                } else {
                    let shop_h: u32 = ((su_fl as i32).wrapping_mul(73_856_093)) as u32;
                    let raw_grad: f32 = (1.12 - fy * 0.52).clamp(0.45, 1.15);
                    let shop_glow: Vec3 = match shop_h % 5 {
                        0 | 1 => Vec3::new(0.92, 0.64, 0.34),
                        2 => Vec3::new(0.76, 0.78, 0.80),
                        3 => Vec3::new(0.84, 0.54, 0.26),
                        _ => Vec3::new(0.0, 0.0, 0.0),
                    };
                    (
                        0.84 + (raw_grad - 0.84) * cell_coh,
                        Vec3::new(0.52, 0.43, 0.31).lerp(shop_glow, cell_coh),
                    )
                };
                let next_base: Vec3 = frame_col.lerp(base.scale(0.42), pane_w);
                let next_em: Vec3 = emissive.add(eff_glow.scale(pane_w * grad * 0.92));
                return (
                    next_base,
                    next_em,
                    ((refl + 0.34 * pane_w) * spec_aa_damp).min(0.92),
                );
            }
            return (frame_col, emissive, refl * 0.65 * spec_aa_damp);
        }
        if world_y < 3.45 {
            return (base.scale(0.68), emissive, refl * 0.75 * spec_aa_damp);
        }
        let su: f32 = u_coord * 0.48;
        let su_fl: f32 = su.floor();
        let sy: f32 = world_y * 0.33;
        let sy_fl: f32 = sy.floor();
        let fy_win: f32 = sy - sy_fl;
        let fw_su: f32 = world_px_size * 0.48;
        let fw_sy: f32 = world_px_size * 0.33;
        let is_glass: bool = refl >= 0.55;
        let is_brick: bool = !is_glass && base.get_x() > base.get_y() * 1.20;
        let is_stone: bool = !is_glass && !is_brick && base.get_x() >= base.get_z() * 1.04;
        let mat_t: f32 = ((depth - 45.0) * (1.0 / 120.0)).clamp(0.0, 1.0);
        let mat_fade: f32 = 1.0 - mat_t * mat_t * (3.0 - 2.0 * mat_t);
        let (win_lo_u, win_hi_u, win_lo_v, win_hi_v): (f32, f32, f32, f32) = if is_glass {
            (0.11, 0.89, 0.15, 0.87)
        } else {
            (0.22, 0.78, 0.24, 0.82)
        };
        let pane_u: f32 = Self::box_pulse(su, win_lo_u, win_hi_u, fw_su);
        let pane_v: f32 = Self::box_pulse(sy, win_lo_v, win_hi_v, fw_sy);
        let mullion_cut: f32 = if is_glass && mat_fade > 0.01 {
            1.0 - Self::box_pulse(su, 0.48, 0.52, fw_su) * mat_fade * 0.75
        } else {
            1.0
        };
        let pane_w: f32 = (pane_u * pane_v * mullion_cut).clamp(0.0, 1.0);
        let wall_base: Vec3 = if pane_w >= 0.999 {
            Vec3::zero()
        } else if is_glass || mat_fade <= 0.01 {
            let spandrel_cov: f32 = Self::box_pulse(sy, 0.14, 0.88, fw_sy);
            let spandrel_shade: f32 = 0.70 + 0.18 * spandrel_cov;
            base.scale(spandrel_shade)
        } else if is_brick {
            let b_row: f32 = (world_y * 6.2).floor();
            let b_u: f32 = u_coord * 2.1 + 0.5 * (b_row * 0.5).fract();
            let m_u: f32 = Self::box_pulse(b_u, 0.0, 0.085, world_px_size * 2.1);
            let m_v: f32 = Self::box_pulse(world_y * 6.2, 0.0, 0.14, world_px_size * 6.2);
            let mortar: f32 = (m_u + m_v - m_u * m_v).clamp(0.0, 1.0) * mat_fade;
            let b_ct: f32 = ((world_px_size * 6.2 - 0.14) * (1.0 / 0.22)).clamp(0.0, 1.0);
            let brick_t: Vec3 = if b_ct >= 1.0 {
                base
            } else {
                let b_h: f32 = Self::sky_hash_2d(b_u.floor() as i32, b_row as i32);
                let b_coh: f32 = 1.0 - b_ct * b_ct * (3.0 - 2.0 * b_ct);
                base.scale(0.84 + 0.32 * (0.5 + (b_h - 0.5) * b_coh))
            };
            brick_t.lerp(Vec3::new(0.26, 0.24, 0.21), mortar * 0.72)
        } else if is_stone {
            let s_row: f32 = (world_y * 1.35).floor();
            let s_u: f32 = u_coord * 0.72 + 0.5 * (s_row * 0.5).fract();
            let j_u: f32 = Self::box_pulse(s_u, 0.0, 0.045, world_px_size * 0.72);
            let j_v: f32 = Self::box_pulse(world_y * 1.35, 0.0, 0.060, world_px_size * 1.35);
            let joint: f32 = (j_u + j_v - j_u * j_v).clamp(0.0, 1.0) * mat_fade;
            let s_h: f32 = Self::sky_hash_2d(s_u.floor() as i32, s_row as i32);
            let cornice: f32 = Self::box_pulse(sy, 0.0, 0.09, fw_sy) * mat_fade;
            let stone_c: Vec3 = base.scale(0.88 + 0.22 * s_h).scale(1.0 - 0.32 * joint);
            stone_c.lerp(stone_c.scale(1.18), cornice * 0.65)
        } else {
            let flute: f32 =
                Self::box_pulse(u_coord * 2.4, 0.0, 0.32, world_px_size * 2.4) * mat_fade;
            let panel_v: f32 = Self::box_pulse(sy, 0.0, 0.05, fw_sy) * mat_fade;
            base.scale((0.88 + 0.18 * flute) * (1.0 - 0.30 * panel_v))
        };
        if pane_w <= 0.01 {
            return (wall_base, emissive, refl * 0.72 * spec_aa_damp);
        }
        let cell_fw: f32 = fw_su.max(fw_sy);
        let ct: f32 = ((cell_fw - 0.10) * (1.0 / 0.18)).clamp(0.0, 1.0);
        let cell_coh: f32 = 1.0 - ct * ct * (3.0 - 2.0 * ct);
        let (eff_tint, eff_em, eff_refl_add): (f32, Vec3, f32) = if cell_coh <= 0.001 {
            (0.64, Vec3::new(0.26, 0.22, 0.16), 0.27)
        } else {
            let cell_x: i32 = su_fl as i32;
            let cell_y: i32 = sy_fl as i32;
            let h_bits: u32 = ((cell_x.wrapping_mul(73_856_093))
                ^ (cell_y.wrapping_mul(19_349_663))
                ^ ((cell_x.wrapping_add(cell_y)).wrapping_mul(83_492_791)))
                as u32;
            let bucket: u32 = h_bits % 11;
            let room_level: f32 = 0.68 + (((h_bits >> 8) & 15) as f32) * 0.032;
            let blind_grad: f32 = (0.48 + 0.66 * (1.0 - fy_win)).clamp(0.38, 1.14);
            let room_scale: f32 = room_level * (0.78 + (blind_grad - 0.78) * cell_coh);
            let (cell_tint, cell_em, cell_refl_add): (f32, Vec3, f32) = match bucket {
                0 | 4 => (0.86, Vec3::new(0.96, 0.72, 0.40).scale(room_scale), 0.14),
                1 => (0.84, Vec3::new(0.78, 0.82, 0.86).scale(room_scale), 0.18),
                2 => (
                    0.88,
                    Vec3::new(0.86, 0.58, 0.30).scale(room_scale * 0.82),
                    0.16,
                ),
                3 => (
                    0.84,
                    Vec3::new(0.58, 0.64, 0.68).scale(room_scale * 0.86),
                    0.18,
                ),
                _ => (
                    (0.36 + 0.22 * fy_win).clamp(0.32, 0.62),
                    Vec3::new(0.0, 0.0, 0.0),
                    0.36,
                ),
            };
            let avg_tint: f32 = 0.64;
            let avg_em: Vec3 = Vec3::new(0.26, 0.22, 0.16);
            let avg_refl_add: f32 = 0.27;
            (
                avg_tint + (cell_tint - avg_tint) * cell_coh,
                avg_em.lerp(cell_em, cell_coh),
                avg_refl_add + (cell_refl_add - avg_refl_add) * cell_coh,
            )
        };
        (
            wall_base.lerp(base.scale(eff_tint), pane_w),
            emissive.add(eff_em.scale(pane_w)),
            ((refl + eff_refl_add * pane_w) * spec_aa_damp).min(0.92),
        )
    }

    /// Evaluates continuous closed-loop stadium arc length for boulevard markings and streetlights.
    ///
    /// # Arguments
    ///
    /// - `f32` - World X coordinate in meters.
    /// - `f32` - World Z coordinate in meters.
    ///
    /// # Returns
    ///
    /// - `f32` - Continuous arc-length coordinate `road_s` along the 962.12m closed loop.
    #[inline(always)]
    #[must_use]
    fn eval_loop_arc_s(wpx: f32, wpz: f32) -> f32 {
        if wpz < -140.0 {
            let ry: f32 = -(wpz + 140.0);
            let rx: f32 = -(wpx - 64.0);
            let rx_safe: f32 = if rx.abs() < 1.0e-5 && ry.abs() < 1.0e-5 {
                1.0
            } else {
                rx
            };
            return 140.0 + 64.0 * ry.atan2(rx_safe);
        }
        if wpz > 140.0 {
            let ry: f32 = wpz - 140.0;
            let rx: f32 = wpx - 64.0;
            let rx_safe: f32 = if rx.abs() < 1.0e-5 && ry.abs() < 1.0e-5 {
                1.0
            } else {
                rx
            };
            return 621.06193 + 64.0 * ry.atan2(rx_safe);
        }
        if wpx <= 64.0 { -wpz } else { 481.06193 + wpz }
    }

    /// Evaluates physically-based closed-loop wet boulevard asphalt with a 3-zone wetness model (dry matte aggregate, capillary-darkened porous damp halo, and crisp meniscus standing water with Beer-Lambert depth tint, Snell refraction parallax, animated micro-ripples, and physical `F0 = 0.02` Schlick Fresnel), seamless stadium markings, tiled sidewalks, and the eastern sunlit coastal ocean bay.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32, f32, f32)` - `(world_x, world_z, depth, inv_height)`.
    /// - `(Vec3, f32, f32, f32)` - `(view_dir, fresnel_t, metallic, world_time_secs)`.
    /// - `Vec3` - Base road material albedo.
    ///
    /// # Returns
    ///
    /// - `(Vec3, f32)` - Updated `(albedo, calibrated_reflectivity)`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(never))]
    #[must_use]
    fn eval_road_detail(
        coords: (f32, f32, f32, f32),
        optics: (Vec3, f32, f32, f32),
        base: Vec3,
    ) -> (Vec3, f32) {
        let (wpx, wpz, depth, inv_height): (f32, f32, f32, f32) = coords;
        let (view_dir, fresnel_t, metallic, world_time): (Vec3, f32, f32, f32) = optics;
        let world_px_size: f32 = (depth * inv_height * 2.10).max(0.018);
        let fw_x: f32 = world_px_size * 1.15;
        let fw_z: f32 = world_px_size * 2.35;
        let fw_xz: f32 = world_px_size * 2.616_295;
        let rel_x: f32 = wpx - 64.0;
        let abs_wpz: f32 = wpz.abs();
        let (d_spine, rad_x, rad_z, arc_scale): (f32, f32, f32, f32) = if abs_wpz <= 140.0 {
            let abs_rx: f32 = rel_x.abs();
            let rx_dir: f32 = if rel_x >= 0.0 { 1.0 } else { -1.0 };
            (abs_rx, rx_dir, 0.0, 1.0)
        } else {
            let rel_z: f32 = wpz - wpz.clamp(-140.0, 140.0);
            let dist_sp: f32 = (rel_x * rel_x + rel_z * rel_z).sqrt();
            let (rx_u, rz_u): (f32, f32) = if dist_sp > 1.0e-4 {
                let inv_sp: f32 = 1.0 / dist_sp;
                (rel_x * inv_sp, rel_z * inv_sp)
            } else {
                (-1.0, 0.0)
            };
            (dist_sp, rx_u, rz_u, 64.0 / dist_sp.max(16.0))
        };
        let road_u: f32 = d_spine - 64.0;
        let abs_u: f32 = road_u.abs();
        let tan_x: f32 = -rad_z;
        let tan_z: f32 = rad_x;
        let fw_u: f32 = (rad_x.abs() * fw_x + rad_z.abs() * fw_z).max(0.015);
        let fw_s: f32 = ((tan_x.abs() * fw_x + tan_z.abs() * fw_z) * arc_scale).max(0.015);
        let refl_fresnel: f32 = (0.18 + 0.82 * fresnel_t + metallic * 0.25).clamp(0.18, 0.95);
        let inv_refl_f: f32 = 1.0 / refl_fresnel;
        let f_water: f32 = 0.02 + 0.98 * fresnel_t;
        let d_bay_t: f32 = ((d_spine - 77.8) * (1.0 / 0.6)).clamp(0.0, 1.0);
        let bay_w: f32 =
            Self::box_step(wpx, 144.0, fw_x) * (d_bay_t * d_bay_t * (3.0 - 2.0 * d_bay_t));
        if bay_w >= 0.999 {
            let shore_d: f32 = (wpx - 144.0).max(0.0);
            let shallow_t: f32 = Self::fast_exp_neg_3d(shore_d * 0.055);
            let deep_col: Vec3 = Vec3::new(0.005, 0.044, 0.118);
            let shallow_col: Vec3 = Vec3::new(0.018, 0.165, 0.205);
            let warp_a: f32 = Self::sky_value_noise(
                wpx * 0.075 - world_time * 0.14,
                wpz * 0.065 + world_time * 0.09,
            ) * 2.4;
            let wave_p: f32 =
                Self::fast_sin_cos_3d(wpx * 0.23 + wpz * 0.11 + warp_a - world_time * 1.35).0 * 0.5
                    + 0.5;
            let cloud_var: f32 = 0.84
                + 0.24
                    * Self::sky_value_noise(
                        wpx * 0.018 - world_time * 0.025,
                        wpz * 0.018 + world_time * 0.015,
                    );
            let sw_t: f32 = (shore_d * (1.0 / 1.8)).clamp(0.0, 1.0);
            let seawall_shadow: f32 = 0.46 + 0.54 * (sw_t * sw_t * (3.0 - 2.0 * sw_t));
            let body_col: Vec3 = deep_col
                .lerp(shallow_col, shallow_t)
                .scale((0.92 + 0.16 * wave_p) * cloud_var * seawall_shadow);
            let surf_n: f32 = Self::sky_value_noise(
                wpx * 0.48 - world_time * 0.55,
                wpz * 0.34 + world_time * 0.18,
            );
            let surf_n2: f32 =
                Self::sky_value_noise(wpx * 1.35 + 3.1, wpz * 1.15 - world_time * 0.40);
            let surf_wave: f32 =
                Self::fast_sin_cos_3d(shore_d * 1.65 - world_time * 1.95 + surf_n * 3.4).0 * 0.5
                    + 0.5;
            let shore_band: f32 = Self::fast_exp_neg_3d(shore_d * 0.38);
            let lace_t: f32 =
                ((surf_n * 0.62 + surf_n2 * 0.38 + shore_band * 0.42 - 0.32) * 2.5).clamp(0.0, 1.0);
            let lace: f32 = lace_t * lace_t * (3.0 - 2.0 * lace_t);
            let foam_aa: f32 = 1.0 - ((fw_xz - 0.25) * 1.0).clamp(0.0, 1.0);
            let foam_w: f32 = ((shore_band * (0.45 + 0.55 * surf_wave) * lace
                + Self::fast_exp_neg_3d(shore_d * 2.2) * 0.65)
                * foam_aa)
                .clamp(0.0, 0.94);
            let ocean_col: Vec3 = body_col.lerp(Vec3::new(0.84, 0.90, 0.94), foam_w);
            let ocean_refl: f32 = ((f_water * (1.0 - foam_w)) * inv_refl_f).clamp(0.0, 1.0);
            return (ocean_col, ocean_refl);
        }
        let tm: f32 = ((depth - 14.0) * (1.0 / 34.0)).clamp(0.0, 1.0);
        let micro_fade: f32 = (1.0 - tm * tm * (3.0 - 2.0 * tm))
            * (1.0 - ((fw_xz - 0.05) * (1.0 / 0.17)).clamp(0.0, 1.0));
        let agg_h: f32 = if micro_fade > 0.01 {
            let a0: f32 = Self::sky_value_noise(wpx * 8.5, wpz * 8.5);
            if fw_xz < 0.08 {
                let a1: f32 = Self::sky_value_noise(wpx * 24.0 + 7.3, wpz * 24.0 - 4.1);
                a0.mul_add(0.48, a1 * 0.52)
            } else {
                a0
            }
        } else {
            0.5
        };
        let grain_n: f32 = agg_h - 0.5;
        if abs_u > 14.2 {
            let near_river_zone: bool = wpx < -50.0 || abs_wpz > 235.0;
            let (d_river, bridge_deck, riv_water_w, wet_depth): (f32, f32, f32, f32) =
                if near_river_zone {
                    let r_mz: f32 = wpz.clamp(RIVER_JUNCTION_NORTH_Z, RIVER_JUNCTION_SOUTH_Z);
                    let r_cx: f32 = -92.0
                        + 9.0 * Self::fast_sin_cos_3d(r_mz * 0.022).0
                        + 3.5 * Self::fast_sin_cos_3d(r_mz * 0.048).1;
                    let d_ns: f32 = (wpx - r_cx).hypot(wpz - r_mz);
                    let d_riv: f32 = if abs_wpz > 225.0 {
                        let r_enx: f32 = wpx.clamp(RIVER_JUNCTION_NORTH_X, 162.0);
                        let r_enz: f32 = -266.0 + 4.5 * Self::fast_sin_cos_3d(r_enx * 0.032).0;
                        let fl_nt: f32 = ((r_enx - 130.0) * (1.0 / 30.0)).clamp(0.0, 1.0);
                        let fl_n: f32 = fl_nt * fl_nt * (3.0 - 2.0 * fl_nt) * 7.2;
                        let d_en: f32 = ((wpx - r_enx).hypot(wpz - r_enz) - fl_n).max(0.0);
                        let r_esx: f32 = wpx.clamp(RIVER_JUNCTION_SOUTH_X, 162.0);
                        let r_esz: f32 = 266.0 + 4.5 * Self::fast_sin_cos_3d(r_esx * 0.032).0;
                        let fl_st: f32 = ((r_esx - 130.0) * (1.0 / 30.0)).clamp(0.0, 1.0);
                        let fl_s: f32 = fl_st * fl_st * (3.0 - 2.0 * fl_st) * 7.2;
                        let d_es: f32 = ((wpx - r_esx).hypot(wpz - r_esz) - fl_s).max(0.0);
                        let d_est: f32 = d_en.min(d_es);
                        let h_fil: f32 = (0.5 + 0.5 * (d_est - d_ns) / RIVER_BEND_FILLET_RADIUS_M)
                            .clamp(0.0, 1.0);
                        (d_est + (d_ns - d_est) * h_fil
                            - RIVER_BEND_FILLET_RADIUS_M * h_fil * (1.0 - h_fil))
                            .max(0.0)
                    } else {
                        d_ns
                    };
                    let br_deck: f32 = if d_ns < 11.4 {
                        Self::box_band(wpz, -122.4, -113.6, fw_z)
                            .max(Self::box_band(wpz, -4.4, 4.4, fw_z))
                            .max(Self::box_band(wpz, 113.6, 122.4, fw_z))
                    } else {
                        0.0
                    };
                    let rw_w: f32 = (1.0 - Self::box_step(d_riv, 8.6, fw_xz)) * (1.0 - br_deck);
                    let bed_ratio: f32 = ((d_riv - 3.2) * (1.0 / 7.4)).clamp(0.0, 1.0);
                    let bed_elev: f32 =
                        -2.20 * (1.0 - bed_ratio * bed_ratio * (3.0 - 2.0 * bed_ratio));
                    let w_depth: f32 = (-0.34 - bed_elev).clamp(0.0, 2.5);
                    (d_riv, br_deck, rw_w, w_depth)
                } else {
                    (999.0, 0.0, 0.0, 0.0)
                };
            let west_park: f32 = if wpx < -53.0 && wpx > -132.0 && abs_wpz < 286.0 {
                let wp_a: f32 = ((-53.0 - wpx) * (1.0 / 6.0)).clamp(0.0, 1.0);
                let wp_b: f32 = ((wpx + 132.0) * (1.0 / 8.0)).clamp(0.0, 1.0);
                let wp_c: f32 = ((286.0 - abs_wpz) * 0.1).clamp(0.0, 1.0);
                (wp_a * wp_a * (3.0 - 2.0 * wp_a))
                    * (wp_b * wp_b * (3.0 - 2.0 * wp_b))
                    * (wp_c * wp_c * (3.0 - 2.0 * wp_c))
            } else {
                0.0
            };
            let est_park: f32 = if abs_wpz > 242.0 && wpx > -130.0 && wpx < 144.0 {
                let est_d: f32 = (wpz + 266.0).abs().min((wpz - 266.0).abs());
                let ep_a: f32 = ((24.0 - est_d) * (1.0 / 7.0)).clamp(0.0, 1.0);
                let ep_b: f32 = ((wpx + 130.0) * 0.1).clamp(0.0, 1.0);
                let ep_c: f32 = ((144.0 - wpx) * (1.0 / 6.0)).clamp(0.0, 1.0);
                (ep_a * ep_a * (3.0 - 2.0 * ep_a))
                    * (ep_b * ep_b * (3.0 - 2.0 * ep_b))
                    * (ep_c * ep_c * (3.0 - 2.0 * ep_c))
            } else {
                0.0
            };
            let rim_green: f32 = if wpx < -136.0 || abs_wpz > 286.0 {
                let rim_x: f32 = ((-136.0 - wpx) * (1.0 / 9.0)).clamp(0.0, 1.0);
                let rim_z: f32 = ((abs_wpz - 286.0) * 0.1).clamp(0.0, 1.0);
                (rim_x * rim_x * (3.0 - 2.0 * rim_x)).max(rim_z * rim_z * (3.0 - 2.0 * rim_z))
            } else {
                0.0
            };
            let inner_meadow: f32 = if d_spine < 49.0 && abs_wpz < 126.0 {
                let im_s: f32 = ((49.0 - d_spine) * 0.2).clamp(0.0, 1.0);
                let im_a: f32 = (((wpx - 38.0).abs() - 4.0) * (1.0 / 3.5)).clamp(0.0, 1.0);
                let im_b: f32 = (((wpx - 91.0).abs() - 4.0) * (1.0 / 3.5)).clamp(0.0, 1.0);
                let im_z: f32 = ((126.0 - abs_wpz) * 0.125).clamp(0.0, 1.0);
                let im_mask: f32 = im_s * im_a * im_b * im_z;
                if im_mask > 0.001 {
                    let im_n: f32 = ((Self::sky_value_noise(wpx * 0.045 + 1.2, wpz * 0.045 - 2.8)
                        - 0.36)
                        * (1.0 / 0.18))
                        .clamp(0.0, 1.0);
                    im_mask * im_n
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let park_w: f32 = west_park
                .max(est_park)
                .max(rim_green * 0.68)
                .max(inner_meadow)
                .clamp(0.0, 1.0)
                * (1.0 - bridge_deck);
            let shore_sand_weight: f32 = if d_river < 10.8 {
                let shore_ratio: f32 = ((10.8 - d_river) * (1.0 / 3.2)).clamp(0.0, 1.0);
                shore_ratio * shore_ratio * (3.0 - 2.0 * shore_ratio) * (1.0 - bridge_deck)
            } else {
                0.0
            };
            let emb_stone_weight: f32 = if d_river < 12.2 {
                Self::box_band(d_river, 9.6, 11.4, fw_xz) * (1.0 - bridge_deck)
            } else {
                0.0
            };
            let non_park_or_emb: bool = park_w < 0.998 || emb_stone_weight > 0.002;
            let need_cobble: bool = non_park_or_emb || bridge_deck > 0.005;
            let (cobble_col, cob_var, cob_joint): (Vec3, f32, f32) = if need_cobble {
                let cob_row: f32 = (wpz * 1.65).floor();
                let cob_u: f32 = wpx * 1.25 + 0.5 * (cob_row * 0.5).fract();
                let cob_su: f32 = Self::box_pulse(cob_u, 0.0, 0.075, fw_x * 1.25);
                let cob_sv: f32 = Self::box_pulse(wpz * 1.65, 0.0, 0.085, fw_z * 1.65);
                let cj: f32 = (cob_su + cob_sv - cob_su * cob_sv).clamp(0.0, 1.0);
                let cob_ct: f32 = ((fw_xz - 0.08) * (1.0 / 0.18)).clamp(0.0, 1.0);
                let cv: f32 = if cob_ct >= 1.0 {
                    1.0
                } else {
                    let cob_h: f32 = Self::sky_hash_2d(cob_u.floor() as i32, cob_row as i32);
                    0.90 + 0.20
                        * (0.5 + (cob_h - 0.5) * (1.0 - cob_ct * cob_ct * (3.0 - 2.0 * cob_ct)))
                };
                let plaza_base: Vec3 = if d_spine < 64.0 {
                    Vec3::new(0.22, 0.21, 0.195)
                } else {
                    Vec3::new(0.17, 0.175, 0.18)
                };
                let c_col: Vec3 =
                    plaza_base.scale(cv * (1.0 - 0.34 * cj) * (1.0 + grain_n * 0.14 * micro_fade));
                (c_col, cv, cj)
            } else {
                (Vec3::zero(), 1.0, 0.0)
            };
            let need_grass: bool = park_w > 0.002 || emb_stone_weight > 0.002;
            let (grass_col, grass_n2): (Vec3, f32) = if need_grass {
                let grass_n1: f32 = Self::sky_value_noise(wpx * 0.085 + 3.4, wpz * 0.085 - 1.9);
                let grass_n2_val: f32 = Self::sky_value_noise(wpx * 0.42 - 7.1, wpz * 0.42 + 4.8);
                let g_col: Vec3 = Vec3::new(0.034, 0.068, 0.022)
                    .lerp(
                        Vec3::new(0.072, 0.112, 0.036),
                        grass_n1 * 0.62 + grass_n2_val * 0.38,
                    )
                    .scale(0.92 + 0.16 * grain_n * micro_fade);
                (g_col, grass_n2_val)
            } else {
                (cobble_col, 0.5)
            };
            let mut land_col: Vec3 = if park_w > 0.002 {
                cobble_col.lerp(grass_col, park_w)
            } else {
                cobble_col
            };
            let peb_mix: f32 = shore_sand_weight.max(riv_water_w);
            if peb_mix > 0.002 {
                let bed_peb: f32 = Self::sky_value_noise(wpx * 2.4, wpz * 2.4) * 0.6
                    + Self::sky_value_noise(wpx * 7.2 + 3.1, wpz * 7.2 - 1.9) * 0.4;
                let dry_peb: Vec3 = Vec3::new(0.24, 0.22, 0.175).scale(0.76 + 0.44 * bed_peb);
                let sub_bed: Vec3 = Vec3::new(0.16, 0.18, 0.14)
                    .lerp(
                        Vec3::new(0.06, 0.10, 0.09),
                        (wet_depth * (1.0 / 1.8)).clamp(0.0, 1.0),
                    )
                    .scale(0.72 + 0.52 * bed_peb);
                let pebble_col: Vec3 = dry_peb.lerp(sub_bed, riv_water_w);
                land_col = land_col.lerp(pebble_col, peb_mix);
            }
            if emb_stone_weight > 0.002 {
                let emb_col: Vec3 = Vec3::new(0.21, 0.21, 0.195)
                    .lerp(
                        Vec3::new(0.065, 0.105, 0.042),
                        0.35 * cob_joint + 0.25 * grass_n2,
                    )
                    .scale(1.0 - 0.32 * cob_joint);
                land_col = land_col.lerp(emb_col, emb_stone_weight * 0.72);
            }
            if bridge_deck > 0.005 {
                let br_col: Vec3 =
                    Vec3::new(0.22, 0.215, 0.205).scale(cob_var * (1.0 - 0.28 * cob_joint));
                land_col = land_col.lerp(br_col, bridge_deck);
            }
            let mtn_h: f32 = mountain_terrain_height(wpx, wpz);
            if mtn_h > 0.12 {
                let mtn_t: f32 = ((mtn_h - 0.12) * (1.0 / 3.08)).clamp(0.0, 1.0);
                let mtn_w: f32 = mtn_t * mtn_t * (3.0 - 2.0 * mtn_t);
                let rock_n1: f32 =
                    Self::sky_value_noise(wpx * 0.045 + mtn_h * 0.12, wpz * 0.045 - mtn_h * 0.09);
                let rock_n2: f32 =
                    Self::sky_value_noise(wpx * 0.22 - 4.1, wpz * 0.22 + mtn_h * 0.48);
                let strata: f32 = 0.5 + 0.5 * Self::fast_sin_cos_3d(mtn_h * 1.15 + rock_n1 * 3.8).0;
                let veg_t: f32 = ((mtn_h - 10.0) * (1.0 / 18.0)).clamp(0.0, 1.0);
                let veg_col: Vec3 =
                    Vec3::new(0.042, 0.084, 0.028).lerp(Vec3::new(0.028, 0.058, 0.026), veg_t);
                let granite_col: Vec3 = Vec3::new(0.15, 0.155, 0.165)
                    .lerp(Vec3::new(0.28, 0.27, 0.255), rock_n1 * 0.55 + strata * 0.45)
                    .scale(0.85 + 0.28 * rock_n2);
                let rock_w: f32 =
                    ((mtn_h + (rock_n1 - 0.5) * 8.0 - 22.0) * (1.0 / 24.0)).clamp(0.0, 1.0);
                let mut mtn_col: Vec3 = veg_col.lerp(granite_col, rock_w);
                let high_t: f32 = ((mtn_h - 46.0) * (1.0 / 14.0)).clamp(0.0, 1.0);
                mtn_col = mtn_col.lerp(Vec3::new(0.48, 0.49, 0.50), high_t * 0.48);
                land_col = land_col.lerp(mtn_col, mtn_w);
            }
            if wpx > 140.0 {
                let est_off_bay: f32 = 4.5 * Self::fast_sin_cos_3d(wpx * 0.032).0;
                let est_mouth_dist: f32 = (wpz - (-266.0 + est_off_bay))
                    .abs()
                    .min((wpz - (266.0 + est_off_bay)).abs());
                let est_open_ratio: f32 = ((est_mouth_dist - 8.2) / 8.3).clamp(0.0, 1.0);
                let estuary_open: f32 =
                    est_open_ratio * est_open_ratio * (3.0 - 2.0 * est_open_ratio);
                let east_mask: f32 = d_bay_t * d_bay_t * (3.0 - 2.0 * d_bay_t) * estuary_open;
                let seawall_coping: f32 = Self::box_band(wpx, 142.4, 144.0, fw_x) * east_mask;
                if seawall_coping > 0.002 {
                    let seawall_lip: f32 = Self::box_band(wpx, 143.65, 144.0, fw_x) * east_mask;
                    let sea_spray: f32 =
                        Self::fast_exp_neg_3d((144.0 - wpx).max(0.0) * 0.65) * east_mask;
                    let coping_col: Vec3 = Vec3::new(0.27, 0.275, 0.28)
                        .lerp(Vec3::new(0.14, 0.15, 0.16), seawall_lip)
                        .scale(1.0 - 0.28 * sea_spray);
                    land_col = land_col.lerp(coping_col, seawall_coping);
                }
            }
            let land_refl: f32 =
                (((0.025 + 0.04 * fresnel_t) * (1.0 - park_w * 0.7)) * inv_refl_f).clamp(0.0, 1.0);
            if bay_w <= 1.0e-4 {
                return (land_col, land_refl);
            }
            let shallow_col: Vec3 = Vec3::new(0.018, 0.165, 0.205);
            let ocean_refl: f32 = (f_water * inv_refl_f).clamp(0.0, 1.0);
            return (
                land_col.lerp(shallow_col, bay_w),
                land_refl * (1.0 - bay_w) + ocean_refl * bay_w,
            );
        }
        let curb_w: f32 = Self::box_step(abs_u, 10.2, fw_u);
        let walk_w: f32 = Self::box_step(abs_u, 10.8, fw_u);
        let om_curb: f32 = 1.0 - curb_w;
        let inner_lin: f32 = 1.0 - ((abs_u - 3.65).abs() * 0.85).clamp(0.0, 1.0);
        let outer_lin: f32 = 1.0 - ((abs_u - 6.85).abs() * 0.95).clamp(0.0, 1.0);
        let tire_wear: f32 =
            (inner_lin * inner_lin + outer_lin * outer_lin).clamp(0.0, 1.0) * om_curb;
        let gutter_band: f32 = (1.0 - ((abs_u - 9.55).abs() * 2.2).clamp(0.0, 1.0)) * om_curb;
        let cpg_t: f32 = ((10.18 - abs_u) * (1.0 / 0.46)).clamp(0.0, 1.0);
        let curb_pool_guard: f32 = cpg_t * cpg_t * (3.0 - 2.0 * cpg_t);
        let center_crown: f32 = (1.0 - (abs_u * 0.65).clamp(0.0, 1.0)) * om_curb;
        let tp_fade: f32 = ((depth - 54.0) * (1.0 / 86.0)).clamp(0.0, 1.0);
        let puddle_fade: f32 = 1.0 - tp_fade * tp_fade * (3.0 - 2.0 * tp_fade);
        let (wet_porosity, water_mask, water_depth): (f32, f32, f32) = if puddle_fade > 1.0e-3
            && om_curb > 1.0e-3
        {
            let wet_bias: f32 = tire_wear * 0.13 + gutter_band * 0.17 - center_crown * 0.22;
            let n0: f32 = Self::sky_value_noise(wpx * 0.13 + 3.1, wpz * 0.075 - 1.7);
            let base_w0: f32 = n0 * 0.56 + wet_bias;
            if base_w0 + 0.44 <= 0.45 {
                (0.0, 0.0, 0.0)
            } else {
                let n1: f32 = Self::sky_value_noise(wpx * 0.38 - 5.4, wpz * 0.22 + 2.9);
                let base_w1: f32 = base_w0 + n1 * 0.28;
                if base_w1 + 0.16 <= 0.45 {
                    (0.0, 0.0, 0.0)
                } else {
                    let n2: f32 = Self::sky_value_noise(wpx * 1.45 + 8.7, wpz * 1.05 - 4.3);
                    let wet_field: f32 = base_w1 + n2 * 0.16;
                    let wp_t: f32 = ((wet_field - 0.45) * (1.0 / 0.15)).clamp(0.0, 1.0);
                    let wp_val: f32 = wp_t * wp_t * (3.0 - 2.0 * wp_t) * om_curb * puddle_fade;
                    let shore_micro: f32 =
                        grain_n * 0.058 * (0.28 + 0.72 * micro_fade) + (n2 - 0.5) * 0.045;
                    let puddle_h: f32 = wet_field + shore_micro;
                    let shore_w: f32 = (0.020 + fw_xz * 0.042).clamp(0.020, 0.095);
                    let wm_t: f32 =
                        ((puddle_h - (0.60 - shore_w)) / (2.0 * shore_w)).clamp(0.0, 1.0);
                    let wm_val: f32 =
                        wm_t * wm_t * (3.0 - 2.0 * wm_t) * om_curb * curb_pool_guard * puddle_fade;
                    let wd_val: f32 = ((wet_field - 0.58) * 3.8).clamp(0.0, 1.0) * wm_val;
                    (wp_val, wm_val, wd_val)
                }
            }
        } else {
            (0.0, 0.0, 0.0)
        };
        let dry_base: Vec3 = Vec3::new(
            base.get_x().mul_add(1.38, 0.036),
            base.get_y().mul_add(1.38, 0.0365),
            base.get_z().mul_add(1.38, 0.037),
        );
        let dry_scale: f32 = (1.0 + grain_n * 0.50 * micro_fade)
            * (1.0 - 0.22 * tire_wear)
            * (1.0 - 0.24 * gutter_band);
        let mut road_col: Vec3 = dry_base.scale(dry_scale);
        let yellow_w: f32 = if abs_u <= 0.35 + fw_u {
            Self::box_band(abs_u, 0.135, 0.305, fw_u) * om_curb
        } else {
            0.0
        };
        if yellow_w > 0.005 {
            let paint_vis: f32 = 0.94 + grain_n * 0.16 * micro_fade;
            road_col = road_col.lerp(
                Vec3::new(0.64, 0.43, 0.06).scale(paint_vis),
                yellow_w * 0.95,
            );
        }
        let straight_t: f32 = ((134.0 - abs_wpz) * 0.125).clamp(0.0, 1.0);
        let straight_w: f32 = straight_t * straight_t * (3.0 - 2.0 * straight_t);
        let on_lane_band: bool = (abs_u - 4.65).abs() <= 0.12 + fw_u;
        let on_cross_band: bool =
            straight_w > 0.002 && abs_u >= 0.50 - fw_u && abs_u <= 8.70 + fw_u;
        let on_curb_or_walk: bool = curb_w > 1.0e-4 || walk_w > 1.0e-4;
        let on_marking_band: bool = on_lane_band || on_cross_band;
        let on_wet_or_edge: bool = water_mask > 0.005 || on_curb_or_walk;
        let need_arc_s: bool = on_marking_band || on_wet_or_edge;
        let road_s: f32 = if need_arc_s {
            Self::eval_loop_arc_s(wpx, wpz)
        } else {
            0.0
        };
        let lane_w: f32 = if on_lane_band {
            let dash_on: f32 = Self::box_pulse(road_s * 0.12472407, 0.0, 0.42, fw_s * 0.12472407);
            Self::box_band(abs_u, 4.565, 4.735, fw_u) * dash_on * om_curb
        } else {
            0.0
        };
        let shoulder_w: f32 = if (abs_u - 9.25).abs() <= 0.15 + fw_u {
            Self::box_band(abs_u, 9.15, 9.35, fw_u) * om_curb
        } else {
            0.0
        };
        let cross_w: f32 = if on_cross_band {
            let cross_z_w: f32 = Self::box_pulse(
                (road_s + 18.0) * 0.02494481,
                0.455,
                0.545,
                fw_s * 0.02494481,
            ) * straight_w;
            if cross_z_w > 0.002 {
                let cross_x_w: f32 = Self::box_band(abs_u, 0.55, 8.65, fw_u);
                let cross_bar: f32 = Self::box_pulse(road_u * 0.85, 0.0, 0.50, fw_u * 0.85);
                cross_z_w * cross_x_w * cross_bar * 0.88 * om_curb
            } else {
                0.0
            }
        } else {
            0.0
        };
        let white_w: f32 = shoulder_w.max(lane_w).max(cross_w);
        if white_w > 0.005 {
            let paint_vis: f32 = 0.92 + grain_n * 0.14 * micro_fade;
            road_col = road_col.lerp(Vec3::new(0.66, 0.65, 0.62).scale(paint_vis), white_w * 0.92);
        }
        let fast_pow_135: fn(f32) -> f32 = |val: f32| -> f32 {
            let clamped: f32 = val.max(1.0e-4);
            clamped * (0.21 + 0.88 * clamped.sqrt() - 0.09 * clamped)
        };
        let mut final_road_col: Vec3 = if wet_porosity > 0.001 {
            let damp_col: Vec3 = Vec3::new(
                fast_pow_135(road_col.get_x()) * 0.60,
                fast_pow_135(road_col.get_y()) * 0.60,
                fast_pow_135(road_col.get_z()) * 0.60,
            );
            road_col.lerp(damp_col, wet_porosity)
        } else {
            road_col
        };
        let mut ripple_mod: f32 = 0.0;
        if water_mask > 0.005 {
            let rf_d: f32 = 1.0 - ((depth - 24.0) * (1.0 / 48.0)).clamp(0.0, 1.0);
            let rf_w: f32 = ((water_depth - 0.03) * (1.0 / 0.23)).clamp(0.0, 1.0);
            let ripple_fade: f32 = rf_d * rf_d * (3.0 - 2.0 * rf_d) * rf_w;
            let (rx_rip, rz_rip): (f32, f32) = if ripple_fade > 0.005 {
                let rw1: f32 = wpx * 2.4 + wpz * 1.5 - world_time * 1.85;
                let rw2: f32 = -wpx * 1.8 + wpz * 3.1 - world_time * 2.35;
                let c1: f32 = Self::fast_sin_cos_3d(rw1).1;
                let c2: f32 = Self::fast_sin_cos_3d(rw2).1;
                let gx: f32 = ((c1 * 2.4 - c2 * 1.8) * 0.0028 * ripple_fade).clamp(-0.018, 0.018);
                let gz: f32 = ((c1 * 1.5 + c2 * 3.1) * 0.0028 * ripple_fade).clamp(-0.018, 0.018);
                ripple_mod = (gx + gz) * 1.6;
                (gx, gz)
            } else {
                (0.0, 0.0)
            };
            let inv_vy: f32 = 1.0 / (view_dir.get_y() + 0.35).max(0.35);
            let sh_x: f32 =
                -view_dir.get_x() * inv_vy * (water_depth * 0.032) + rx_rip * (water_depth * 1.65);
            let sh_z: f32 =
                -view_dir.get_z() * inv_vy * (water_depth * 0.032) + rz_rip * (water_depth * 1.65);
            let sub_u: f32 = road_u + sh_x * rad_x + sh_z * rad_z;
            let sub_abs_u: f32 = sub_u.abs();
            let sub_s: f32 = road_s + sh_x * tan_x + sh_z * tan_z;
            let mut sub_base: Vec3 = dry_base.scale(dry_scale);
            let sy_w: f32 = if sub_abs_u <= 0.35 + fw_u {
                Self::box_band(sub_abs_u, 0.135, 0.305, fw_u) * om_curb
            } else {
                0.0
            };
            if sy_w > 0.005 {
                sub_base = sub_base.lerp(
                    Vec3::new(0.64, 0.43, 0.06).scale(0.92 + grain_n * 0.14 * micro_fade),
                    sy_w * 0.95,
                );
            }
            let sl_w: f32 = if (sub_abs_u - 4.65).abs() <= 0.12 + fw_u {
                let sd_on: f32 = Self::box_pulse(sub_s * 0.12472407, 0.0, 0.42, fw_s * 0.12472407);
                Self::box_band(sub_abs_u, 4.565, 4.735, fw_u) * sd_on * om_curb
            } else {
                0.0
            };
            let ss_w: f32 = if (sub_abs_u - 9.25).abs() <= 0.15 + fw_u {
                Self::box_band(sub_abs_u, 9.15, 9.35, fw_u) * om_curb
            } else {
                0.0
            };
            let sc_w: f32 = if straight_w > 0.002
                && sub_abs_u >= 0.50 - fw_u
                && sub_abs_u <= 8.70 + fw_u
            {
                let sc_z: f32 =
                    Self::box_pulse((sub_s + 18.0) * 0.02494481, 0.455, 0.545, fw_s * 0.02494481)
                        * straight_w;
                if sc_z > 0.002 {
                    sc_z * Self::box_band(sub_abs_u, 0.55, 8.65, fw_u)
                        * Self::box_pulse(sub_u * 0.85, 0.0, 0.50, fw_u * 0.85)
                        * 0.88
                        * om_curb
                } else {
                    0.0
                }
            } else {
                0.0
            };
            let sw_w: f32 = ss_w.max(sl_w).max(sc_w);
            if sw_w > 0.005 {
                sub_base = sub_base.lerp(
                    Vec3::new(0.66, 0.65, 0.62).scale(0.90 + grain_n * 0.12 * micro_fade),
                    sw_w * 0.92,
                );
            }
            let meniscus_t: f32 = (water_depth * (1.0 / 0.22)).clamp(0.0, 1.0);
            let meniscus_rim: f32 =
                1.0 - 0.18 * (1.0 - meniscus_t * meniscus_t * (3.0 - 2.0 * meniscus_t));
            let sub_col: Vec3 = Vec3::new(
                fast_pow_135(sub_base.get_x())
                    * 0.58
                    * Self::fast_exp_neg_3d(water_depth * 1.15)
                    * meniscus_rim,
                fast_pow_135(sub_base.get_y())
                    * 0.58
                    * Self::fast_exp_neg_3d(water_depth * 0.88)
                    * meniscus_rim,
                fast_pow_135(sub_base.get_z())
                    * 0.58
                    * Self::fast_exp_neg_3d(water_depth * 0.72)
                    * meniscus_rim,
            );
            final_road_col = final_road_col.lerp(sub_col, water_mask);
        }
        let dry_target: f32 = 0.015 + 0.03 * fresnel_t + tire_wear * 0.015;
        let damp_target: f32 = 0.04 + 0.22 * fresnel_t;
        let water_target: f32 = (f_water + ripple_mod).clamp(0.02, 0.82);
        let surf_target: f32 = dry_target * (1.0 - wet_porosity) + damp_target * wet_porosity;
        let road_target_blend: f32 = surf_target * (1.0 - water_mask) + water_target * water_mask;
        let road_refl: f32 = (road_target_blend * inv_refl_f).clamp(0.0, 1.0);
        if curb_w <= 1.0e-4 && walk_w <= 1.0e-4 {
            return (final_road_col, road_refl);
        }
        let curb_joint: f32 = Self::box_pulse(road_s * 0.833, 0.0, 0.045, fw_s * 0.833);
        let curb_bevel: f32 = Self::box_band(abs_u, 10.22, 10.42, fw_u);
        let curb_col: Vec3 = Vec3::new(0.22, 0.22, 0.21)
            .lerp(Vec3::new(0.28, 0.28, 0.27), curb_bevel)
            .scale((1.0 - 0.28 * curb_joint) * (1.0 + grain_n * 0.14 * micro_fade));
        let slab_s: f32 = road_s * 0.50;
        let slab_u: f32 = (abs_u - 10.8) * 0.625;
        let slab_js: f32 = Self::box_pulse(slab_s, 0.0, 0.036, fw_s * 0.50);
        let slab_ju: f32 = Self::box_pulse(slab_u, 0.0, 0.045, fw_u * 0.625);
        let slab_joint: f32 = (slab_js + slab_ju - slab_js * slab_ju).clamp(0.0, 1.0);
        let slab_h: f32 = Self::sky_hash_2d(slab_s.floor() as i32, slab_u.floor() as i32);
        let tactile_w: f32 = Self::box_band(abs_u, 10.84, 11.16, fw_u);
        let walk_slab: Vec3 = Vec3::new(0.19, 0.19, 0.185)
            .scale(
                (0.92 + 0.16 * slab_h)
                    * (1.0 - 0.34 * slab_joint)
                    * (1.0 + grain_n * 0.16 * micro_fade),
            )
            .lerp(
                Vec3::new(0.38, 0.30, 0.13).scale(0.90 + 0.18 * grain_n * micro_fade),
                tactile_w * 0.58,
            );
        let seam_u: f32 = Self::box_pulse(wpx * 0.45, 0.0, 0.045, fw_x * 0.45);
        let seam_v: f32 = Self::box_pulse(wpz * 0.45, 0.0, 0.045, fw_z * 0.45);
        let seam_cov: f32 = (seam_u + seam_v - seam_u * seam_v).clamp(0.0, 1.0);
        let tile_seam: f32 = 1.0 - 0.26 * seam_cov;
        let walk_col: Vec3 = walk_slab.scale(tile_seam * 0.15 + 0.85);
        let final_col: Vec3 = final_road_col.lerp(curb_col, curb_w).lerp(walk_col, walk_w);
        let walk_refl: f32 = ((0.03 + 0.05 * fresnel_t) * inv_refl_f).clamp(0.0, 1.0);
        let final_refl: f32 = road_refl * om_curb + walk_refl * curb_w;
        (final_col, final_refl)
    }

    /// Fast rational approximation of `exp(-x)` for `x >= 0.0` used in 3D coastal ocean optics.
    ///
    /// # Arguments
    ///
    /// - `f32` - Non-negative exponent magnitude `x`.
    ///
    /// # Returns
    ///
    /// - `f32` - Approximate `exp(-x)` in `(0.0, 1.0]`.
    #[inline(always)]
    #[must_use]
    fn fast_exp_neg_3d(pos_x: f32) -> f32 {
        if pos_x <= 0.0 {
            return 1.0;
        }
        let x2: f32 = pos_x * pos_x;
        1.0 / (1.0 + pos_x + 0.48 * x2 + 0.235 * x2 * pos_x)
    }

    /// Branchless minimax polynomial approximation of `(sin(phase), cos(phase))` for animated 3D ocean waves.
    ///
    /// # Arguments
    ///
    /// - `f32` - Input phase angle in radians.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Approximate `(sin(phase), cos(phase))`.
    #[inline(always)]
    #[must_use]
    fn fast_sin_cos_3d(phase: f32) -> (f32, f32) {
        let quad_f: f32 = (phase * (2.0 / PI)).round();
        let rem_rad: f32 = phase - quad_f * FRAC_PI_2;
        let rem_sq: f32 = rem_rad * rem_rad;
        let sin_rem: f32 = rem_rad
            * (1.0 + rem_sq * (-0.166_666_57 + rem_sq * (0.008_333_026 - rem_sq * 0.000_198_074)));
        let cos_rem: f32 = 1.0 + rem_sq * (-0.5 + rem_sq * (0.041_666_64 - rem_sq * 0.001_388_839));
        match (quad_f as i32) & 3 {
            0 => (sin_rem, cos_rem),
            1 => (cos_rem, -sin_rem),
            2 => (-sin_rem, -cos_rem),
            _ => (-cos_rem, sin_rem),
        }
    }

    /// Evaluates photorealistic animated Beer-Lambert liquid ocean radiance matching `/water` optics: 5-octave multi-directional Gerstner waves, Schlick Fresnel reflections, emerald subsurface wave-crest glow, foreground caustics, GGX sun glitter, animated shoreline sea-foam, and marine horizon mist.
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Immutable per-frame camera, sun, and animation clock context.
    /// - `&[[f32; 3]]` - Pre-baked hemi-octahedral sky dome LUT.
    /// - `(Vec3, Vec3, f32)` - `(world_pos, unit_view_to_camera, linear_depth)`.
    /// - `(f32, Vec3)` - `(sun_shadow, rt_probe_reflection)`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR ocean surface radiance prior to exposure and ACES tonemapping.
    #[inline(always)]
    #[must_use]
    fn eval_ocean_water_radiance(
        frame_context: &DeferredFrameContext,
        sky_lut: &[[f32; 3]],
        geom: (Vec3, Vec3, f32),
        lighting: (f32, Vec3),
    ) -> Vec3 {
        let (world_p, view_dir, depth): (Vec3, Vec3, f32) = geom;
        let (shadow, rt_refl): (f32, Vec3) = lighting;
        let sim_t: f32 = frame_context.world_time_secs;
        let wx_orig: f32 = world_p.get_x();
        let wz_orig: f32 = world_p.get_z();
        let pixel_foot: f32 = depth * frame_context.inv_height * 2.15;
        let mut wx: f32 = wx_orig;
        let mut wz: f32 = wz_orig;
        let mut wave_h: f32 = 0.0;
        let mut dh_dx: f32 = 0.0;
        let mut dh_dz: f32 = 0.0;
        for wave in OCEAN3D_WAVE_SPECTRUM.iter() {
            let freq: f32 = wave[2];
            let aa_arg: f32 = pixel_foot * freq * 0.30;
            if aa_arg > 3.8 {
                break;
            }
            let dir_x: f32 = wave[0];
            let dir_z: f32 = wave[1];
            let amp: f32 = wave[3];
            let aa_sq: f32 = aa_arg * aa_arg;
            let aa_w: f32 = 1.0 / (1.0 + aa_sq);
            let phase: f32 = (wx * dir_x + wz * dir_z) * freq + sim_t * wave[4];
            let (sin_p, cos_p): (f32, f32) = Self::fast_sin_cos_3d(phase);
            let sharp_e: f32 = Self::fast_exp_neg_3d(1.0 - sin_p);
            wave_h += amp * (sharp_e - 0.40) * aa_w;
            let slope: f32 = amp * freq * sharp_e * cos_p * aa_w;
            dh_dx += slope * dir_x;
            dh_dz += slope * dir_z;
            let warp_s: f32 = cos_p * amp * 0.78 * aa_w;
            wx += warp_s * dir_x;
            wz += warp_s * dir_z;
        }
        if pixel_foot < 0.90 {
            let cap_aa: f32 = 1.0 / (1.0 + (pixel_foot * 3.8) * (pixel_foot * 3.8));
            let c1: f32 = Self::fast_sin_cos_3d(wx_orig * 2.6 + wz_orig * 3.8 + sim_t * 3.4).1
                * 0.085
                * cap_aa;
            let c2: f32 = Self::fast_sin_cos_3d(-wx_orig * 3.4 + wz_orig * 4.2 - sim_t * 4.1).1
                * 0.068
                * cap_aa;
            dh_dx += c1 * 0.58 - c2 * 0.62;
            dh_dz += c1 * 0.81 + c2 * 0.78;
        }
        let near_steep: f32 = 1.48 + 0.58 * Self::fast_exp_neg_3d(depth * 0.015);
        dh_dx *= near_steep;
        dh_dz *= near_steep;
        let inv_nlen: f32 = 1.0 / (dh_dx * dh_dx + 1.0 + dh_dz * dh_dz).sqrt();
        let nx: f32 = -dh_dx * inv_nlen;
        let ny: f32 = inv_nlen;
        let nz: f32 = -dh_dz * inv_nlen;
        let vx: f32 = view_dir.get_x();
        let vy: f32 = view_dir.get_y();
        let vz: f32 = view_dir.get_z();
        let ndv: f32 = (nx * vx + ny * vy + nz * vz).clamp(0.004, 1.0);
        let om_ndv: f32 = 1.0 - ndv;
        let om2: f32 = om_ndv * om_ndv;
        let fresnel: f32 = (0.0204 + 0.9796 * om2 * om2 * om_ndv).clamp(0.024, 0.84);
        let two_ndv: f32 = 2.0 * ndv;
        let refl_dir: Vec3 = Vec3::new(
            two_ndv * nx - vx,
            (two_ndv * ny - vy).max(0.010),
            two_ndv * nz - vz,
        );
        let sky_raw: Vec3 = Self::sample_sky_lut(sky_lut, refl_dir, &frame_context.sun);
        let sun_dir: Vec3 = frame_context.sun.get_direction();
        let sun_col: Vec3 = frame_context.sun.get_color();
        let sun_luma: f32 =
            (sun_col.get_x() * 0.30 + sun_col.get_y() * 0.55 + sun_col.get_z() * 0.15)
                .clamp(0.45, 1.40);
        let az_dx: f32 = refl_dir.get_x() - sun_dir.get_x();
        let az_dz: f32 = refl_dir.get_z() - sun_dir.get_z();
        let az_dist_sq: f32 = az_dx * az_dx + az_dz * az_dz;
        let sun_az_glow: f32 = Self::fast_exp_neg_3d(az_dist_sq * 48.0);
        let sky_elev: f32 = (refl_dir.get_y() * 2.4).clamp(0.0, 1.0);
        let sky_fade: f32 = 1.0 - sky_elev * 0.72;
        let marine_refl: Vec3 = Vec3::new(
            ((0.003 * sky_fade + 0.18 * sun_az_glow) * sun_luma)
                + sky_raw.get_x().min(1.2) * (0.025 + 0.14 * sun_az_glow),
            ((0.068 * sky_fade + 0.16 * sun_az_glow) * sun_luma)
                + sky_raw.get_y().min(1.2) * (0.12 + 0.10 * sun_az_glow),
            ((0.142 * sky_fade + 0.11 * sun_az_glow) * sun_luma)
                + sky_raw.get_z().min(1.2) * (0.20 + 0.08 * sun_az_glow),
        );
        let near_sss: f32 = 0.24 + 0.76 * Self::fast_exp_neg_3d(depth * 0.0065);
        let crest_elev: f32 = ((wave_h + 0.075) * 3.35).clamp(0.0, 1.0);
        let sss_back: f32 =
            (-(vx * sun_dir.get_x() + vy * sun_dir.get_y() + vz * sun_dir.get_z()) * 0.5 + 0.5)
                .clamp(0.0, 1.0);
        let sss_term: f32 = crest_elev * crest_elev * (0.42 + 0.58 * sss_back) * near_sss;
        let caustic: f32 = if depth < 76.0 {
            let cf: f32 = Self::fast_exp_neg_3d(depth * 0.036) * (1.0 - fresnel);
            let c_warp: f32 =
                Self::sky_value_noise(wx_orig * 0.24 + sim_t * 0.18, wz_orig * 0.24 - sim_t * 0.14)
                    * 2.8;
            let ca: f32 =
                Self::fast_sin_cos_3d(wx_orig * 0.62 + wz_orig * 0.44 + c_warp + sim_t * 1.15).0;
            let cb: f32 = Self::fast_sin_cos_3d(
                -wx_orig * 0.48 + wz_orig * 0.78 - c_warp * 0.7 - sim_t * 0.92,
            )
            .1;
            let cn: f32 = (ca * 0.55 + cb * 0.45).abs();
            cn * cn * cf * 0.16
        } else {
            0.0
        };
        let body_col: Vec3 = Vec3::new(
            (0.0004 + 0.0020 * sss_term) * sun_luma,
            (0.052 + 0.365 * sss_term + caustic * 0.92) * sun_luma,
            (0.105 + 0.480 * sss_term + caustic * 1.14) * sun_luma,
        );
        let hx_u: f32 = vx + sun_dir.get_x();
        let hy_u: f32 = vy + sun_dir.get_y();
        let hz_u: f32 = vz + sun_dir.get_z();
        let inv_hlen: f32 = 1.0 / (hx_u * hx_u + hy_u * hy_u + hz_u * hz_u).sqrt().max(1.0e-5);
        let ndh: f32 = ((nx * hx_u + ny * hy_u + nz * hz_u) * inv_hlen).max(0.0);
        let ndh2: f32 = ndh * ndh;
        let a1_sq: f32 = 0.000_095;
        let d1_den: f32 = ndh2 * (a1_sq - 1.0) + 1.0;
        let ggx_tight: f32 = (a1_sq / (PI * d1_den * d1_den)).min(28.0);
        let a2_sq: f32 = 0.000_52;
        let d2_den: f32 = ndh2 * (a2_sq - 1.0) + 1.0;
        let ggx_mid: f32 = (a2_sq / (PI * d2_den * d2_den)).min(5.2);
        let glint_t: f32 = ((ndh - 0.980) * (1.0 / 0.018)).clamp(0.0, 1.0);
        let glint_sharp: f32 = glint_t * glint_t * (3.0 - 2.0 * glint_t);
        let spec_scale: f32 =
            (ggx_tight * 0.56 + ggx_mid * 0.12 + glint_sharp * 0.68) * (0.45 + 0.55 * shadow);
        let spec_col: Vec3 = sun_col.scale(spec_scale);
        let near_shore_rt: f32 = Self::fast_exp_neg_3d(depth * 0.026) * 0.24;
        let combined_refl: Vec3 = marine_refl.lerp(rt_refl, near_shore_rt);
        let refl_weight: f32 = (fresnel * 0.50 + 0.022).clamp(0.022, 0.58);
        let mut col: Vec3 = body_col.lerp(combined_refl, refl_weight).add(spec_col);
        let dx_shore: f32 = (wx_orig.abs() - CITY_ISLAND_HALF_X).max(0.0);
        let dz_shore: f32 = (CITY_ISLAND_Z_MIN - wz_orig)
            .max(0.0)
            .max((wz_orig - CITY_ISLAND_Z_MAX).max(0.0));
        if dx_shore < 4.8 && dz_shore < 4.8 {
            let shore_dist: f32 = (dx_shore * dx_shore + dz_shore * dz_shore).sqrt();
            if shore_dist < 4.8 {
                let surge: f32 =
                    Self::fast_sin_cos_3d(sim_t * 2.1 + wx_orig * 0.35 + wz_orig * 0.35).0 * 0.55;
                let eff_dist: f32 = (shore_dist + surge).max(0.0);
                let band_lin: f32 = 1.0 - (eff_dist * (1.0 / 3.6)).clamp(0.0, 1.0);
                let foam_band: f32 = band_lin * band_lin;
                let lacy_a: f32 = Self::sky_value_noise(wx_orig * 1.45 + 3.7, wz_orig * 1.45 - 2.1);
                let lacy_b: f32 = Self::sky_value_noise(
                    wx_orig * 3.8 - sim_t * 0.55,
                    wz_orig * 3.8 + sim_t * 0.42,
                );
                let foam_t: f32 = ((lacy_a * 0.55 + lacy_b * 0.45 - 0.36) * 2.4).clamp(0.0, 1.0);
                let foam_alpha: f32 =
                    (foam_band * (0.28 + 0.72 * foam_t * foam_t * (3.0 - 2.0 * foam_t)) * 0.84)
                        .clamp(0.0, 0.85);
                if foam_alpha > 0.01 {
                    let foam_col: Vec3 = Vec3::new(0.84, 0.90, 0.94).scale(0.65 + 0.45 * sun_luma);
                    col = col.lerp(foam_col, foam_alpha);
                }
            }
        }
        if frame_context.fog_on {
            let fog_t: f32 = (1.0 - Self::fast_exp_neg_3d(depth * 0.000_65)).clamp(0.0, 0.22);
            if fog_t > 0.005 {
                let horiz_raw: Vec3 = frame_context.sun.get_sky_horizon();
                let marine_mist: Vec3 = Vec3::new(
                    (0.010 + 0.06 * sun_az_glow) * sun_luma + horiz_raw.get_x().min(1.0) * 0.05,
                    (0.068 + 0.05 * sun_az_glow) * sun_luma + horiz_raw.get_y().min(1.0) * 0.12,
                    (0.118 + 0.04 * sun_az_glow) * sun_luma + horiz_raw.get_z().min(1.0) * 0.18,
                );
                col = col.lerp(marine_mist, fog_t);
            }
        }
        col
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
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    pub(crate) unsafe fn neon_rcp_4x(
        pos_x: core::arch::aarch64::float32x4_t,
    ) -> core::arch::aarch64::float32x4_t {
        // SAFETY: Caller guarantees ARM64 NEON execution context and positive `x`.
        unsafe {
            let est: core::arch::aarch64::float32x4_t = core::arch::aarch64::vrecpeq_f32(pos_x);
            core::arch::aarch64::vmulq_f32(est, core::arch::aarch64::vrecpsq_f32(pos_x, est))
        }
    }

    /// Analytically integrates a periodic `[0, width]` unit-period pulse over a 4-lane pixel footprint `fw`.
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::float32x4_t` - Periodic coordinates for 4 lanes.
    /// - `f32` - Pulse width in `[0.0, 1.0]`.
    /// - `core::arch::aarch64::float32x4_t` - Pixel footprint width per lane.
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::float32x4_t` - Analytical box-filtered pulse coverage in `[0.0, 1.0]`.
    #[cfg(target_arch = "aarch64")]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    unsafe fn neon_box_pulse_0_4x(
        coord: core::arch::aarch64::float32x4_t,
        width: f32,
        filter_w: core::arch::aarch64::float32x4_t,
    ) -> core::arch::aarch64::float32x4_t {
        // SAFETY: Caller guarantees ARM64 NEON execution context.
        unsafe {
            let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
            let one: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
            let width_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(width);
            let wide_mask: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vcgeq_f32(filter_w, one);
            if core::arch::aarch64::vminvq_u32(wide_mask) != 0 {
                return width_v;
            }
            let fw: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vmaxq_f32(filter_w, core::arch::aarch64::vdupq_n_f32(1.0e-4));
            let half_fw: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vmulq_n_f32(fw, 0.5);
            let x0: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vsubq_f32(coord, half_fw);
            let x1: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vaddq_f32(coord, half_fw);
            let f0: core::arch::aarch64::float32x4_t = core::arch::aarch64::vrndmq_f32(x0);
            let f1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vrndmq_f32(x1);
            let r0: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(core::arch::aarch64::vsubq_f32(x0, f0), zero),
                width_v,
            );
            let r1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(core::arch::aarch64::vsubq_f32(x1, f1), zero),
                width_v,
            );
            let i0: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vfmaq_f32(r0, f0, width_v);
            let i1: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vfmaq_f32(r1, f1, width_v);
            let cov: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vsubq_f32(i1, i0),
                        Self::neon_rcp_4x(fw),
                    ),
                    zero,
                ),
                one,
            );
            core::arch::aarch64::vbslq_f32(wide_mask, width_v, cov)
        }
    }

    /// Analytically integrates a periodic `[edge_a, edge_a + width]` unit-period pulse over a 4-lane pixel footprint `filter_w`.
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::float32x4_t` - Periodic coordinates for 4 lanes.
    /// - `(f32, f32)` - Pulse start offset and width `(edge_a, width)` within `[0.0, 1.0]`.
    /// - `core::arch::aarch64::float32x4_t` - Pixel footprint width per lane.
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::float32x4_t` - Analytical box-filtered pulse coverage in `[0.0, 1.0]`.
    #[cfg(target_arch = "aarch64")]
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    unsafe fn neon_box_pulse_4x(
        coord: core::arch::aarch64::float32x4_t,
        pulse: (f32, f32),
        filter_w: core::arch::aarch64::float32x4_t,
    ) -> core::arch::aarch64::float32x4_t {
        let (edge_a, width): (f32, f32) = pulse;
        // SAFETY: Caller guarantees ARM64 NEON execution context.
        unsafe {
            let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
            let one: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
            let edge_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(edge_a);
            let width_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(width);
            let wide_mask: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vcgeq_f32(filter_w, one);
            if core::arch::aarch64::vminvq_u32(wide_mask) != 0 {
                return width_v;
            }
            let fw: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vmaxq_f32(filter_w, core::arch::aarch64::vdupq_n_f32(1.0e-4));
            let half_fw: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vmulq_n_f32(fw, 0.5);
            let x0: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vsubq_f32(coord, half_fw);
            let x1: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vaddq_f32(coord, half_fw);
            let f0: core::arch::aarch64::float32x4_t = core::arch::aarch64::vrndmq_f32(x0);
            let f1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vrndmq_f32(x1);
            let r0: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vsubq_f32(core::arch::aarch64::vsubq_f32(x0, f0), edge_v),
                    zero,
                ),
                width_v,
            );
            let r1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vsubq_f32(core::arch::aarch64::vsubq_f32(x1, f1), edge_v),
                    zero,
                ),
                width_v,
            );
            let i0: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vfmaq_f32(r0, f0, width_v);
            let i1: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vfmaq_f32(r1, f1, width_v);
            let cov: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vsubq_f32(i1, i0),
                        Self::neon_rcp_4x(fw),
                    ),
                    zero,
                ),
                one,
            );
            core::arch::aarch64::vbslq_f32(wide_mask, width_v, cov)
        }
    }

    /// Outlined cold scalar road/curb/crosswalk fallback for 4-pixel ARM64 NEON spans, keeping `shade_run_road_32` stack frames spill-free.
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Shared per-frame camera, resolution, and world time state.
    /// - `&GShadeTri` - Precomputed triangle PBR record.
    /// - `([f32; 4], [f32; 4], [f32; 4])` - Four-lane `(world_x, world_z, linear_depth)`.
    /// - `([[f32; 4]; 4], [u32; 4])` - Four-lane `([ray_x, ray_y, ray_z, fresnel_t], active_mask)`.
    ///
    /// # Returns
    ///
    /// - `([f32; 4], [f32; 4], [f32; 4], [f32; 4])` - Modulated 4-lane `(albedo_r, albedo_g, albedo_b, reflectivity)`.
    #[cfg(target_arch = "aarch64")]
    #[cold]
    #[inline(never)]
    fn eval_road_fallback_4x(
        frame_context: &DeferredFrameContext,
        tri: &GShadeTri,
        pos_d: ([f32; 4], [f32; 4], [f32; 4]),
        ray_m: ([[f32; 4]; 4], [u32; 4]),
    ) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
        let (x_a, z_a, d_a): ([f32; 4], [f32; 4], [f32; 4]) = pos_d;
        let ([rx_a, ry_a, rz_a, ft_a], m_a): ([[f32; 4]; 4], [u32; 4]) = ray_m;
        let mut nr_a: [f32; 4] = [tri.mat_base.get_x(); 4];
        let mut ng_a: [f32; 4] = [tri.mat_base.get_y(); 4];
        let mut nb_a: [f32; 4] = [tri.mat_base.get_z(); 4];
        let mut rf_a: [f32; 4] = [tri.mat_refl; 4];
        for lane in 0..4usize {
            if m_a[lane] != 0 {
                let (sb, rf): (Vec3, f32) = Self::eval_road_detail(
                    (x_a[lane], z_a[lane], d_a[lane], frame_context.inv_height),
                    (
                        Vec3::new(-rx_a[lane], -ry_a[lane], -rz_a[lane]),
                        ft_a[lane],
                        tri.metallic,
                        frame_context.world_time_secs,
                    ),
                    tri.mat_base,
                );
                nr_a[lane] = sb.get_x();
                ng_a[lane] = sb.get_y();
                nb_a[lane] = sb.get_z();
                rf_a[lane] = rf;
            }
        }
        (nr_a, ng_a, nb_a, rf_a)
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
        #[cfg(not(target_arch = "aarch64"))]
        let mut exp_r_arr: [f32; 4] = [0.0; 4];
        #[cfg(not(target_arch = "aarch64"))]
        let mut exp_g_arr: [f32; 4] = [0.0; 4];
        #[cfg(not(target_arch = "aarch64"))]
        let mut exp_b_arr: [f32; 4] = [0.0; 4];
        #[cfg(target_arch = "aarch64")]
        {
            // SAFETY: Stack `[f32; 4]` and 16-byte-aligned `RunScratch32` (`off <= 28`) are valid; NEON is mandatory on `aarch64`.
            unsafe {
                let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
                let one: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
                let two: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(2.0);
                let lane_idx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(LANE_IDX_0123.as_ptr());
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
                    let (wall_tan_x, wall_tan_z): (f32, f32) = Self::facade_wall_tangent(sn);
                    let cam_u: f32 = frame_context.camera_position.get_x().mul_add(
                        wall_tan_x,
                        frame_context.camera_position.get_z() * wall_tan_z,
                    );
                    let ray_u: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        core::arch::aarch64::vmulq_n_f32(rx, wall_tan_x),
                        rz,
                        core::arch::aarch64::vdupq_n_f32(wall_tan_z),
                    );
                    let u_coord_v: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vfmaq_f32(
                            core::arch::aarch64::vdupq_n_f32(cam_u),
                            ray_u,
                            d_v,
                        );
                    let is_glass_tri: bool = tri.mat_refl >= 0.55;
                    let simd_facade_ok: bool = core::arch::aarch64::vminvq_f32(wpy) >= 3.45
                        && (is_glass_tri || core::arch::aarch64::vminvq_f32(d_v) >= 165.0);
                    if simd_facade_ok {
                        let world_px_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmaxq_f32(
                                core::arch::aarch64::vmulq_n_f32(
                                    d_v,
                                    frame_context.inv_height * 2.10,
                                ),
                                core::arch::aarch64::vdupq_n_f32(0.015),
                            );
                        let spec_aa_damp: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vminq_f32(
                                core::arch::aarch64::vmaxq_f32(
                                    core::arch::aarch64::vfmsq_f32(
                                        one,
                                        world_px_v,
                                        core::arch::aarch64::vdupq_n_f32(0.22),
                                    ),
                                    core::arch::aarch64::vdupq_n_f32(0.45),
                                ),
                                one,
                            );
                        let su_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_n_f32(u_coord_v, 0.48);
                        let sy_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_n_f32(wpy, 0.33);
                        let fw_su_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_n_f32(world_px_v, 0.48);
                        let fw_sy_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_n_f32(world_px_v, 0.33);
                        let (lo_u, w_u, lo_v, w_v): (f32, f32, f32, f32) = if is_glass_tri {
                            (0.11, 0.78, 0.15, 0.72)
                        } else {
                            (0.22, 0.56, 0.24, 0.58)
                        };
                        let pane_u: core::arch::aarch64::float32x4_t =
                            Self::neon_box_pulse_4x(su_v, (lo_u, w_u), fw_su_v);
                        let pane_v: core::arch::aarch64::float32x4_t =
                            Self::neon_box_pulse_4x(sy_v, (lo_v, w_v), fw_sy_v);
                        let mut pane_w: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_f32(pane_u, pane_v);
                        if is_glass_tri && core::arch::aarch64::vminvq_f32(d_v) < 165.0 {
                            let mt_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vminq_f32(
                                    core::arch::aarch64::vmaxq_f32(
                                        core::arch::aarch64::vmulq_n_f32(
                                            core::arch::aarch64::vsubq_f32(
                                                d_v,
                                                core::arch::aarch64::vdupq_n_f32(45.0),
                                            ),
                                            1.0 / 120.0,
                                        ),
                                        zero,
                                    ),
                                    one,
                                );
                            let mat_fade: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vfmsq_f32(
                                    one,
                                    core::arch::aarch64::vmulq_f32(mt_v, mt_v),
                                    core::arch::aarch64::vfmsq_f32(
                                        core::arch::aarch64::vdupq_n_f32(3.0),
                                        two,
                                        mt_v,
                                    ),
                                );
                            if core::arch::aarch64::vmaxvq_f32(mat_fade) > 0.01 {
                                let mul_p: core::arch::aarch64::float32x4_t =
                                    Self::neon_box_pulse_4x(su_v, (0.48, 0.04), fw_su_v);
                                let mul_cut: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vfmsq_f32(
                                        one,
                                        core::arch::aarch64::vmulq_f32(mul_p, mat_fade),
                                        core::arch::aarch64::vdupq_n_f32(0.75),
                                    );
                                pane_w = core::arch::aarch64::vmulq_f32(pane_w, mul_cut);
                            }
                        }
                        pane_w = core::arch::aarch64::vminq_f32(
                            core::arch::aarch64::vmaxq_f32(pane_w, zero),
                            one,
                        );
                        let spandrel_shade: core::arch::aarch64::float32x4_t =
                            if core::arch::aarch64::vminvq_f32(pane_w) >= 0.999 {
                                zero
                            } else {
                                core::arch::aarch64::vfmaq_f32(
                                    core::arch::aarch64::vdupq_n_f32(0.70),
                                    Self::neon_box_pulse_4x(sy_v, (0.14, 0.74), fw_sy_v),
                                    core::arch::aarch64::vdupq_n_f32(0.18),
                                )
                            };
                        let wb_r: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_n_f32(spandrel_shade, tri.mat_base.get_x());
                        let wb_g: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_n_f32(spandrel_shade, tri.mat_base.get_y());
                        let wb_b: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vmulq_n_f32(spandrel_shade, tri.mat_base.get_z());
                        if core::arch::aarch64::vmaxvq_f32(pane_w) <= 0.01 {
                            sb_r = wb_r;
                            sb_g = wb_g;
                            sb_b = wb_b;
                            s_refl =
                                core::arch::aarch64::vmulq_n_f32(spec_aa_damp, tri.mat_refl * 0.72);
                        } else {
                            let cell_fw: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmaxq_f32(fw_su_v, fw_sy_v);
                            let ct_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vminq_f32(
                                    core::arch::aarch64::vmaxq_f32(
                                        core::arch::aarch64::vmulq_n_f32(
                                            core::arch::aarch64::vsubq_f32(
                                                cell_fw,
                                                core::arch::aarch64::vdupq_n_f32(0.10),
                                            ),
                                            1.0 / 0.18,
                                        ),
                                        zero,
                                    ),
                                    one,
                                );
                            let cell_coh: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vfmsq_f32(
                                    one,
                                    core::arch::aarch64::vmulq_f32(ct_v, ct_v),
                                    core::arch::aarch64::vfmsq_f32(
                                        core::arch::aarch64::vdupq_n_f32(3.0),
                                        two,
                                        ct_v,
                                    ),
                                );
                            let (eff_tint, eff_er, eff_eg, eff_eb, eff_radd): (
                                core::arch::aarch64::float32x4_t,
                                core::arch::aarch64::float32x4_t,
                                core::arch::aarch64::float32x4_t,
                                core::arch::aarch64::float32x4_t,
                                core::arch::aarch64::float32x4_t,
                            ) = if core::arch::aarch64::vmaxvq_f32(cell_coh) <= 0.001 {
                                (
                                    core::arch::aarch64::vdupq_n_f32(0.64),
                                    core::arch::aarch64::vdupq_n_f32(0.26),
                                    core::arch::aarch64::vdupq_n_f32(0.22),
                                    core::arch::aarch64::vdupq_n_f32(0.16),
                                    core::arch::aarch64::vdupq_n_f32(0.27),
                                )
                            } else {
                                let su_fl_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vrndmq_f32(su_v);
                                let sy_fl_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vrndmq_f32(sy_v);
                                let fy_win_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vsubq_f32(sy_v, sy_fl_v);
                                let cx_v: core::arch::aarch64::uint32x4_t =
                                    core::arch::aarch64::vreinterpretq_u32_s32(
                                        core::arch::aarch64::vcvtq_s32_f32(su_fl_v),
                                    );
                                let cy_v: core::arch::aarch64::uint32x4_t =
                                    core::arch::aarch64::vreinterpretq_u32_s32(
                                        core::arch::aarch64::vcvtq_s32_f32(sy_fl_v),
                                    );
                                let hb_v: core::arch::aarch64::uint32x4_t =
                                    core::arch::aarch64::veorq_u32(
                                        core::arch::aarch64::veorq_u32(
                                            core::arch::aarch64::vmulq_n_u32(cx_v, 73_856_093),
                                            core::arch::aarch64::vmulq_n_u32(cy_v, 19_349_663),
                                        ),
                                        core::arch::aarch64::vmulq_n_u32(
                                            core::arch::aarch64::vaddq_u32(cx_v, cy_v),
                                            83_492_791,
                                        ),
                                    );
                                let mut hb_a: [u32; 4] = [0; 4];
                                let mut fy_a: [f32; 4] = [0.0; 4];
                                let mut coh_a: [f32; 4] = [0.0; 4];
                                core::arch::aarch64::vst1q_u32(hb_a.as_mut_ptr(), hb_v);
                                core::arch::aarch64::vst1q_f32(fy_a.as_mut_ptr(), fy_win_v);
                                core::arch::aarch64::vst1q_f32(coh_a.as_mut_ptr(), cell_coh);
                                let mut ct_a: [f32; 4] = [0.64; 4];
                                let mut er_a: [f32; 4] = [0.26; 4];
                                let mut eg_a: [f32; 4] = [0.22; 4];
                                let mut eb_a: [f32; 4] = [0.16; 4];
                                let mut ra_a: [f32; 4] = [0.27; 4];
                                for lane in 0..4usize {
                                    let c_coh: f32 = coh_a[lane];
                                    if c_coh > 0.001 {
                                        let h_bits: u32 = hb_a[lane];
                                        let fy_win: f32 = fy_a[lane];
                                        let room_level: f32 =
                                            0.68 + (((h_bits >> 8) & 15) as f32) * 0.032;
                                        let blind_grad: f32 =
                                            (0.48 + 0.66 * (1.0 - fy_win)).clamp(0.38, 1.14);
                                        let room_scale: f32 =
                                            room_level * (0.78 + (blind_grad - 0.78) * c_coh);
                                        let (tint_l, em_r_l, em_g_l, em_b_l, refl_l): (
                                            f32,
                                            f32,
                                            f32,
                                            f32,
                                            f32,
                                        ) = match h_bits % 11 {
                                            0 | 4 => (
                                                0.86,
                                                0.96 * room_scale,
                                                0.72 * room_scale,
                                                0.40 * room_scale,
                                                0.14,
                                            ),
                                            1 => (
                                                0.84,
                                                0.78 * room_scale,
                                                0.82 * room_scale,
                                                0.86 * room_scale,
                                                0.18,
                                            ),
                                            2 => (
                                                0.88,
                                                0.86 * 0.82 * room_scale,
                                                0.58 * 0.82 * room_scale,
                                                0.30 * 0.82 * room_scale,
                                                0.16,
                                            ),
                                            3 => (
                                                0.84,
                                                0.58 * 0.86 * room_scale,
                                                0.64 * 0.86 * room_scale,
                                                0.68 * 0.86 * room_scale,
                                                0.18,
                                            ),
                                            _ => (
                                                (0.36 + 0.22 * fy_win).clamp(0.32, 0.62),
                                                0.0,
                                                0.0,
                                                0.0,
                                                0.36,
                                            ),
                                        };
                                        ct_a[lane] = 0.64 + (tint_l - 0.64) * c_coh;
                                        er_a[lane] = 0.26 + (em_r_l - 0.26) * c_coh;
                                        eg_a[lane] = 0.22 + (em_g_l - 0.22) * c_coh;
                                        eb_a[lane] = 0.16 + (em_b_l - 0.16) * c_coh;
                                        ra_a[lane] = 0.27 + (refl_l - 0.27) * c_coh;
                                    }
                                }
                                (
                                    core::arch::aarch64::vld1q_f32(ct_a.as_ptr()),
                                    core::arch::aarch64::vld1q_f32(er_a.as_ptr()),
                                    core::arch::aarch64::vld1q_f32(eg_a.as_ptr()),
                                    core::arch::aarch64::vld1q_f32(eb_a.as_ptr()),
                                    core::arch::aarch64::vld1q_f32(ra_a.as_ptr()),
                                )
                            };
                            let has_pane: core::arch::aarch64::uint32x4_t =
                                core::arch::aarch64::vcgtq_f32(
                                    pane_w,
                                    core::arch::aarch64::vdupq_n_f32(0.01),
                                );
                            let pr: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                wb_r,
                                core::arch::aarch64::vmulq_n_f32(eff_tint, tri.mat_base.get_x()),
                                pane_w,
                            );
                            let pg: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                wb_g,
                                core::arch::aarch64::vmulq_n_f32(eff_tint, tri.mat_base.get_y()),
                                pane_w,
                            );
                            let pb: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                wb_b,
                                core::arch::aarch64::vmulq_n_f32(eff_tint, tri.mat_base.get_z()),
                                pane_w,
                            );
                            let per: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vfmaq_f32(em_r, eff_er, pane_w);
                            let peg: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vfmaq_f32(em_g, eff_eg, pane_w);
                            let peb: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vfmaq_f32(em_b, eff_eb, pane_w);
                            let pref: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vminq_f32(
                                    core::arch::aarch64::vmulq_f32(
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(tri.mat_refl),
                                            eff_radd,
                                            pane_w,
                                        ),
                                        spec_aa_damp,
                                    ),
                                    core::arch::aarch64::vdupq_n_f32(0.92),
                                );
                            let wall_refl: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmulq_n_f32(spec_aa_damp, tri.mat_refl * 0.72);
                            sb_r = core::arch::aarch64::vbslq_f32(has_pane, pr, wb_r);
                            sb_g = core::arch::aarch64::vbslq_f32(has_pane, pg, wb_g);
                            sb_b = core::arch::aarch64::vbslq_f32(has_pane, pb, wb_b);
                            em_r = core::arch::aarch64::vbslq_f32(has_pane, per, em_r);
                            em_g = core::arch::aarch64::vbslq_f32(has_pane, peg, em_g);
                            em_b = core::arch::aarch64::vbslq_f32(has_pane, peb, em_b);
                            s_refl = core::arch::aarch64::vbslq_f32(has_pane, pref, wall_refl);
                        }
                    } else {
                        let mut u_a: [f32; 4] = [0.0; 4];
                        let mut y_a: [f32; 4] = [0.0; 4];
                        let mut d_a: [f32; 4] = [0.0; 4];
                        core::arch::aarch64::vst1q_f32(u_a.as_mut_ptr(), u_coord_v);
                        core::arch::aarch64::vst1q_f32(y_a.as_mut_ptr(), wpy);
                        core::arch::aarch64::vst1q_f32(d_a.as_mut_ptr(), d_v);
                        let mut nr_a: [f32; 4] = [0.0; 4];
                        let mut ng_a: [f32; 4] = [0.0; 4];
                        let mut nb_a: [f32; 4] = [0.0; 4];
                        let mut er_a: [f32; 4] = [0.0; 4];
                        let mut eg_a: [f32; 4] = [0.0; 4];
                        let mut eb_a: [f32; 4] = [0.0; 4];
                        let mut rf_a: [f32; 4] = [0.0; 4];
                        for lane in 0..4usize {
                            let (sb, em, rf): (Vec3, Vec3, f32) = Self::eval_facade_detail(
                                (u_a[lane], y_a[lane], d_a[lane], frame_context.inv_height),
                                (tri.mat_base, tri.mat_emissive, tri.mat_refl),
                            );
                            nr_a[lane] = sb.get_x();
                            ng_a[lane] = sb.get_y();
                            nb_a[lane] = sb.get_z();
                            er_a[lane] = em.get_x();
                            eg_a[lane] = em.get_y();
                            eb_a[lane] = em.get_z();
                            rf_a[lane] = rf;
                        }
                        sb_r = core::arch::aarch64::vld1q_f32(nr_a.as_ptr());
                        sb_g = core::arch::aarch64::vld1q_f32(ng_a.as_ptr());
                        sb_b = core::arch::aarch64::vld1q_f32(nb_a.as_ptr());
                        em_r = core::arch::aarch64::vld1q_f32(er_a.as_ptr());
                        em_g = core::arch::aarch64::vld1q_f32(eg_a.as_ptr());
                        em_b = core::arch::aarch64::vld1q_f32(eb_a.as_ptr());
                        s_refl = core::arch::aarch64::vld1q_f32(rf_a.as_ptr());
                    }
                } else if DETAIL == 1 {
                    let m_r: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcltq_f32(
                        core::arch::aarch64::vabsq_f32(wpy),
                        core::arch::aarch64::vdupq_n_f32(0.15),
                    );
                    if core::arch::aarch64::vmaxvq_u32(m_r) != 0 {
                        let wpx_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vdupq_n_f32(
                                    frame_context.camera_position.get_x(),
                                ),
                                rx,
                                d_v,
                            );
                        let wpz_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vfmaq_f32(
                                core::arch::aarch64::vdupq_n_f32(
                                    frame_context.camera_position.get_z(),
                                ),
                                rz,
                                d_v,
                            );
                        let abs_z_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vabsq_f32(wpz_v);
                        let d_spine_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                                wpx_v,
                                core::arch::aarch64::vdupq_n_f32(64.0),
                            ));
                        let abs_u_v: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vabsq_f32(core::arch::aarch64::vsubq_f32(
                                d_spine_v,
                                core::arch::aarch64::vdupq_n_f32(64.0),
                            ));
                        let all_active_4: bool = core::arch::aarch64::vminvq_u32(m_r) != 0;
                        let all_straight_z: bool =
                            all_active_4 && core::arch::aarch64::vmaxvq_f32(abs_z_v) <= 140.0;
                        let min_d: f32 = core::arch::aarch64::vminvq_f32(d_v);
                        let all_road_4: bool =
                            all_straight_z && core::arch::aarch64::vmaxvq_f32(abs_u_v) <= 14.2;
                        let all_land_4: bool = all_straight_z
                            && core::arch::aarch64::vminvq_f32(abs_u_v) > 14.2
                            && core::arch::aarch64::vmaxvq_f32(wpx_v) <= 140.0;
                        let mut simd_road_done: bool = false;
                        if all_road_4 {
                            let need_a0: bool = min_d < 48.0;
                            let need_a1: bool =
                                need_a0 && min_d * frame_context.inv_height * 5.494_22 < 0.08;
                            let a0_v: core::arch::aarch64::float32x4_t = if need_a0 {
                                Self::sky_value_noise_4x(
                                    core::arch::aarch64::vmulq_n_f32(wpx_v, 8.5),
                                    core::arch::aarch64::vmulq_n_f32(wpz_v, 8.5),
                                )
                            } else {
                                core::arch::aarch64::vdupq_n_f32(0.5)
                            };
                            let a1_v: core::arch::aarch64::float32x4_t = if need_a1 {
                                Self::sky_value_noise_4x(
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(7.3),
                                        wpx_v,
                                        core::arch::aarch64::vdupq_n_f32(24.0),
                                    ),
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(-4.1),
                                        wpz_v,
                                        core::arch::aarch64::vdupq_n_f32(24.0),
                                    ),
                                )
                            } else {
                                a0_v
                            };
                            let world_px_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmaxq_f32(
                                    core::arch::aarch64::vmulq_n_f32(
                                        d_v,
                                        frame_context.inv_height * 2.10,
                                    ),
                                    core::arch::aarch64::vdupq_n_f32(0.018),
                                );
                            let fw_x_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmulq_n_f32(world_px_v, 1.15);
                            let fw_u_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmaxq_f32(
                                    fw_x_v,
                                    core::arch::aarch64::vdupq_n_f32(0.015),
                                );
                            let same_side_x: bool = core::arch::aarch64::vmaxvq_f32(wpx_v) <= 64.0
                                || core::arch::aarch64::vminvq_f32(wpx_v) > 64.0;
                            let all_sidewalk_4: bool = same_side_x
                                && core::arch::aarch64::vminvq_f32(core::arch::aarch64::vfmsq_f32(
                                    abs_u_v,
                                    fw_u_v,
                                    core::arch::aarch64::vdupq_n_f32(0.5),
                                )) >= 10.8
                                && core::arch::aarch64::vmaxvq_f32(core::arch::aarch64::vfmaq_f32(
                                    wpx_v,
                                    fw_x_v,
                                    core::arch::aarch64::vdupq_n_f32(0.5),
                                )) <= 143.99;
                            if all_sidewalk_4 {
                                let fw_z_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_n_f32(world_px_v, 2.35);
                                let fw_s_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmaxq_f32(
                                        fw_z_v,
                                        core::arch::aarch64::vdupq_n_f32(0.015),
                                    );
                                let fw_xz_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_n_f32(world_px_v, 2.616_295);
                                let tm_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vmulq_n_f32(
                                                core::arch::aarch64::vsubq_f32(
                                                    d_v,
                                                    core::arch::aarch64::vdupq_n_f32(14.0),
                                                ),
                                                1.0 / 34.0,
                                            ),
                                            zero,
                                        ),
                                        one,
                                    );
                                let tm_s: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_f32(
                                        core::arch::aarch64::vmulq_f32(tm_v, tm_v),
                                        core::arch::aarch64::vfmsq_f32(
                                            core::arch::aarch64::vdupq_n_f32(3.0),
                                            tm_v,
                                            core::arch::aarch64::vdupq_n_f32(2.0),
                                        ),
                                    );
                                let fw_t: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vmulq_n_f32(
                                                core::arch::aarch64::vsubq_f32(
                                                    fw_xz_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.05),
                                                ),
                                                1.0 / 0.17,
                                            ),
                                            zero,
                                        ),
                                        one,
                                    );
                                let micro_fade_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_f32(
                                        core::arch::aarch64::vsubq_f32(one, tm_s),
                                        core::arch::aarch64::vsubq_f32(one, fw_t),
                                    );
                                let grain_n_v: core::arch::aarch64::float32x4_t =
                                    if core::arch::aarch64::vmaxvq_f32(micro_fade_v) > 0.01 {
                                        let agg_v: core::arch::aarch64::float32x4_t = if need_a1 {
                                            let fine_m: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vcltq_f32(
                                                    fw_xz_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.08),
                                                );
                                            let mix_a: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vmulq_n_f32(a1_v, 0.52),
                                                    a0_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.48),
                                                );
                                            core::arch::aarch64::vbslq_f32(fine_m, mix_a, a0_v)
                                        } else {
                                            a0_v
                                        };
                                        let act_m: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::vcgtq_f32(
                                                micro_fade_v,
                                                core::arch::aarch64::vdupq_n_f32(0.01),
                                            );
                                        core::arch::aarch64::vsubq_f32(
                                            core::arch::aarch64::vbslq_f32(
                                                act_m,
                                                agg_v,
                                                core::arch::aarch64::vdupq_n_f32(0.5),
                                            ),
                                            core::arch::aarch64::vdupq_n_f32(0.5),
                                        )
                                    } else {
                                        zero
                                    };
                                let road_s_v: core::arch::aarch64::float32x4_t =
                                    if core::arch::aarch64::vmaxvq_f32(wpx_v) <= 64.0 {
                                        core::arch::aarch64::vnegq_f32(wpz_v)
                                    } else {
                                        core::arch::aarch64::vaddq_f32(
                                            core::arch::aarch64::vdupq_n_f32(481.06193),
                                            wpz_v,
                                        )
                                    };
                                let slab_s: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_n_f32(road_s_v, 0.50);
                                let slab_u: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_n_f32(
                                        core::arch::aarch64::vsubq_f32(
                                            abs_u_v,
                                            core::arch::aarch64::vdupq_n_f32(10.8),
                                        ),
                                        0.625,
                                    );
                                let slab_js: core::arch::aarch64::float32x4_t =
                                    Self::neon_box_pulse_0_4x(
                                        slab_s,
                                        0.036,
                                        core::arch::aarch64::vmulq_n_f32(fw_s_v, 0.50),
                                    );
                                let slab_ju: core::arch::aarch64::float32x4_t =
                                    Self::neon_box_pulse_0_4x(
                                        slab_u,
                                        0.045,
                                        core::arch::aarch64::vmulq_n_f32(fw_u_v, 0.625),
                                    );
                                let slab_joint: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vfmsq_f32(
                                                core::arch::aarch64::vaddq_f32(slab_js, slab_ju),
                                                slab_js,
                                                slab_ju,
                                            ),
                                            zero,
                                        ),
                                        one,
                                    );
                                let ix_v: core::arch::aarch64::uint32x4_t =
                                    core::arch::aarch64::vreinterpretq_u32_s32(
                                        core::arch::aarch64::vcvtq_s32_f32(
                                            core::arch::aarch64::vrndmq_f32(slab_s),
                                        ),
                                    );
                                let iy_v: core::arch::aarch64::uint32x4_t =
                                    core::arch::aarch64::vreinterpretq_u32_s32(
                                        core::arch::aarch64::vcvtq_s32_f32(
                                            core::arch::aarch64::vrndmq_f32(slab_u),
                                        ),
                                    );
                                let mut bits: core::arch::aarch64::uint32x4_t =
                                    core::arch::aarch64::vaddq_u32(
                                        core::arch::aarch64::vmulq_n_u32(ix_v, 374_761_393),
                                        core::arch::aarch64::vmulq_n_u32(iy_v, 668_265_263),
                                    );
                                bits = core::arch::aarch64::vmulq_n_u32(
                                    core::arch::aarch64::veorq_u32(
                                        bits,
                                        core::arch::aarch64::vshrq_n_u32::<13>(bits),
                                    ),
                                    1_274_126_177,
                                );
                                bits = core::arch::aarch64::veorq_u32(
                                    bits,
                                    core::arch::aarch64::vshrq_n_u32::<16>(bits),
                                );
                                let slab_h: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_n_f32(
                                        core::arch::aarch64::vcvtq_f32_u32(
                                            core::arch::aarch64::vandq_u32(
                                                bits,
                                                core::arch::aarch64::vdupq_n_u32(0x00FF_FFFF),
                                            ),
                                        ),
                                        1.0 / 16_777_215.0,
                                    );
                                let half_fwu: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_n_f32(fw_u_v, 0.5);
                                let tactile_w: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vmulq_f32(
                                                core::arch::aarch64::vsubq_f32(
                                                    core::arch::aarch64::vminq_f32(
                                                        core::arch::aarch64::vaddq_f32(
                                                            abs_u_v, half_fwu,
                                                        ),
                                                        core::arch::aarch64::vdupq_n_f32(11.16),
                                                    ),
                                                    core::arch::aarch64::vmaxq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            abs_u_v, half_fwu,
                                                        ),
                                                        core::arch::aarch64::vdupq_n_f32(10.84),
                                                    ),
                                                ),
                                                Self::neon_rcp_4x(fw_u_v),
                                            ),
                                            zero,
                                        ),
                                        one,
                                    );
                                let gm_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_f32(grain_n_v, micro_fade_v);
                                let base_sc: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_f32(
                                        core::arch::aarch64::vmulq_f32(
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vdupq_n_f32(0.92),
                                                slab_h,
                                                core::arch::aarch64::vdupq_n_f32(0.16),
                                            ),
                                            core::arch::aarch64::vfmsq_f32(
                                                one,
                                                slab_joint,
                                                core::arch::aarch64::vdupq_n_f32(0.34),
                                            ),
                                        ),
                                        core::arch::aarch64::vfmaq_f32(
                                            one,
                                            gm_v,
                                            core::arch::aarch64::vdupq_n_f32(0.16),
                                        ),
                                    );
                                let tac_sc: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(0.90),
                                        gm_v,
                                        core::arch::aarch64::vdupq_n_f32(0.18),
                                    );
                                let tac_t: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_n_f32(tactile_w, 0.58);
                                let ws_r: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                    core::arch::aarch64::vmulq_n_f32(base_sc, 0.19),
                                    core::arch::aarch64::vmulq_n_f32(tac_sc, 0.38),
                                    tac_t,
                                );
                                let ws_g: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                    core::arch::aarch64::vmulq_n_f32(base_sc, 0.19),
                                    core::arch::aarch64::vmulq_n_f32(tac_sc, 0.30),
                                    tac_t,
                                );
                                let ws_b: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                    core::arch::aarch64::vmulq_n_f32(base_sc, 0.185),
                                    core::arch::aarch64::vmulq_n_f32(tac_sc, 0.13),
                                    tac_t,
                                );
                                let seam_u: core::arch::aarch64::float32x4_t =
                                    Self::neon_box_pulse_0_4x(
                                        core::arch::aarch64::vmulq_n_f32(wpx_v, 0.45),
                                        0.045,
                                        core::arch::aarch64::vmulq_n_f32(fw_x_v, 0.45),
                                    );
                                let seam_v: core::arch::aarch64::float32x4_t =
                                    Self::neon_box_pulse_0_4x(
                                        core::arch::aarch64::vmulq_n_f32(wpz_v, 0.45),
                                        0.045,
                                        core::arch::aarch64::vmulq_n_f32(fw_z_v, 0.45),
                                    );
                                let seam_cov: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vfmsq_f32(
                                                core::arch::aarch64::vaddq_f32(seam_u, seam_v),
                                                seam_u,
                                                seam_v,
                                            ),
                                            zero,
                                        ),
                                        one,
                                    );
                                let tile_sc: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vfmsq_f32(
                                        one,
                                        seam_cov,
                                        core::arch::aarch64::vdupq_n_f32(0.039),
                                    );
                                let rf_den: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vdupq_n_f32(
                                                    0.18 + tri.metallic * 0.25,
                                                ),
                                                fresnel_t,
                                                core::arch::aarch64::vdupq_n_f32(0.82),
                                            ),
                                            core::arch::aarch64::vdupq_n_f32(0.18),
                                        ),
                                        core::arch::aarch64::vdupq_n_f32(0.95),
                                    );
                                let walk_tgt: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(0.03),
                                        fresnel_t,
                                        core::arch::aarch64::vdupq_n_f32(0.05),
                                    );
                                sb_r = core::arch::aarch64::vmulq_f32(ws_r, tile_sc);
                                sb_g = core::arch::aarch64::vmulq_f32(ws_g, tile_sc);
                                sb_b = core::arch::aarch64::vmulq_f32(ws_b, tile_sc);
                                s_refl = core::arch::aarch64::vminq_f32(
                                    core::arch::aarch64::vmaxq_f32(
                                        core::arch::aarch64::vmulq_f32(
                                            walk_tgt,
                                            Self::neon_rcp_4x(rf_den),
                                        ),
                                        zero,
                                    ),
                                    one,
                                );
                                simd_road_done = true;
                            }
                            if !simd_road_done {
                                let no_curb: bool = core::arch::aarch64::vmaxvq_f32(
                                    core::arch::aarch64::vaddq_f32(abs_u_v, fw_u_v),
                                ) < 10.18;
                                let mut road_s_v: core::arch::aarch64::float32x4_t = zero;
                                let no_cross: bool = if no_curb && same_side_x {
                                    road_s_v = if core::arch::aarch64::vmaxvq_f32(wpx_v) <= 64.0 {
                                        core::arch::aarch64::vnegq_f32(wpz_v)
                                    } else {
                                        core::arch::aarch64::vaddq_f32(
                                            core::arch::aarch64::vdupq_n_f32(481.06193),
                                            wpz_v,
                                        )
                                    };
                                    let p_cross: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_n_f32(
                                            core::arch::aarch64::vaddq_f32(
                                                road_s_v,
                                                core::arch::aarch64::vdupq_n_f32(18.0),
                                            ),
                                            0.02494481,
                                        );
                                    let pf_cross: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vsubq_f32(
                                            p_cross,
                                            core::arch::aarch64::vrndmq_f32(p_cross),
                                        );
                                    let max_fw_s_sc: f32 =
                                        core::arch::aarch64::vmaxvq_f32(world_px_v)
                                            * (2.35 * 0.02494481 * 0.5)
                                            + 0.002;
                                    core::arch::aarch64::vminvq_f32(core::arch::aarch64::vabsq_f32(
                                        core::arch::aarch64::vsubq_f32(
                                            pf_cross,
                                            core::arch::aarch64::vdupq_n_f32(0.50),
                                        ),
                                    )) > 0.045 + max_fw_s_sc
                                } else {
                                    false
                                };
                                if no_cross {
                                    let (n0_v, n1_v, n2_v): (
                                        core::arch::aarch64::float32x4_t,
                                        core::arch::aarch64::float32x4_t,
                                        core::arch::aarch64::float32x4_t,
                                    ) = if min_d < 140.0 {
                                        let p0: core::arch::aarch64::float32x4_t =
                                            Self::sky_value_noise_4x(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vdupq_n_f32(3.1),
                                                    wpx_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.13),
                                                ),
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vdupq_n_f32(-1.7),
                                                    wpz_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.075),
                                                ),
                                            );
                                        let p1: core::arch::aarch64::float32x4_t =
                                            Self::sky_value_noise_4x(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vdupq_n_f32(-5.4),
                                                    wpx_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.38),
                                                ),
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vdupq_n_f32(2.9),
                                                    wpz_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.22),
                                                ),
                                            );
                                        let w1_hi: f32 = core::arch::aarch64::vmaxvq_f32(
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vmulq_n_f32(p0, 0.56),
                                                p1,
                                                core::arch::aarch64::vdupq_n_f32(0.28),
                                            ),
                                        );
                                        let p2: core::arch::aarch64::float32x4_t =
                                            if w1_hi + 0.46 > 0.45 {
                                                Self::sky_value_noise_4x(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vdupq_n_f32(8.7),
                                                        wpx_v,
                                                        core::arch::aarch64::vdupq_n_f32(1.45),
                                                    ),
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vdupq_n_f32(-4.3),
                                                        wpz_v,
                                                        core::arch::aarch64::vdupq_n_f32(1.05),
                                                    ),
                                                )
                                            } else {
                                                zero
                                            };
                                        (p0, p1, p2)
                                    } else {
                                        (zero, zero, zero)
                                    };
                                    let fw_xz_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_n_f32(world_px_v, 2.616_295);
                                    let tm_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vsubq_f32(
                                                        d_v,
                                                        core::arch::aarch64::vdupq_n_f32(14.0),
                                                    ),
                                                    1.0 / 34.0,
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                    let three_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vdupq_n_f32(3.0);
                                    let fw_fade_t: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vsubq_f32(
                                                        fw_xz_v,
                                                        core::arch::aarch64::vdupq_n_f32(0.05),
                                                    ),
                                                    1.0 / 0.17,
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                    let micro_fade_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_f32(
                                            core::arch::aarch64::vfmsq_f32(
                                                one,
                                                core::arch::aarch64::vmulq_f32(tm_v, tm_v),
                                                core::arch::aarch64::vfmsq_f32(three_v, two, tm_v),
                                            ),
                                            core::arch::aarch64::vsubq_f32(one, fw_fade_t),
                                        );
                                    let agg_mix: core::arch::aarch64::float32x4_t = if need_a1 {
                                        let lt08: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::vcltq_f32(
                                                fw_xz_v,
                                                core::arch::aarch64::vdupq_n_f32(0.08),
                                            );
                                        let blended_a: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vmulq_n_f32(a1_v, 0.52),
                                                a0_v,
                                                core::arch::aarch64::vdupq_n_f32(0.48),
                                            );
                                        core::arch::aarch64::vbslq_f32(lt08, blended_a, a0_v)
                                    } else {
                                        a0_v
                                    };
                                    let grain_n_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vbslq_f32(
                                            core::arch::aarch64::vcgtq_f32(
                                                micro_fade_v,
                                                core::arch::aarch64::vdupq_n_f32(0.01),
                                            ),
                                            core::arch::aarch64::vsubq_f32(
                                                agg_mix,
                                                core::arch::aarch64::vdupq_n_f32(0.5),
                                            ),
                                            zero,
                                        );
                                    let inner_lin: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vsubq_f32(
                                            one,
                                            core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vabsq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            abs_u_v,
                                                            core::arch::aarch64::vdupq_n_f32(3.65),
                                                        ),
                                                    ),
                                                    0.85,
                                                ),
                                                one,
                                            ),
                                        );
                                    let outer_lin: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vsubq_f32(
                                            one,
                                            core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vabsq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            abs_u_v,
                                                            core::arch::aarch64::vdupq_n_f32(6.85),
                                                        ),
                                                    ),
                                                    0.95,
                                                ),
                                                one,
                                            ),
                                        );
                                    let tire_wear_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vmulq_f32(
                                                    inner_lin, inner_lin,
                                                ),
                                                outer_lin,
                                                outer_lin,
                                            ),
                                            one,
                                        );
                                    let gutter_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vsubq_f32(
                                            one,
                                            core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vabsq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            abs_u_v,
                                                            core::arch::aarch64::vdupq_n_f32(9.55),
                                                        ),
                                                    ),
                                                    2.2,
                                                ),
                                                one,
                                            ),
                                        );
                                    let crown_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vsubq_f32(
                                            one,
                                            core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmulq_n_f32(abs_u_v, 0.65),
                                                one,
                                            ),
                                        );
                                    let wet_bias_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmsq_f32(
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vmulq_n_f32(tire_wear_v, 0.13),
                                                gutter_v,
                                                core::arch::aarch64::vdupq_n_f32(0.17),
                                            ),
                                            crown_v,
                                            core::arch::aarch64::vdupq_n_f32(0.22),
                                        );
                                    let wet_field_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    wet_bias_v,
                                                    n0_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.56),
                                                ),
                                                n1_v,
                                                core::arch::aarch64::vdupq_n_f32(0.28),
                                            ),
                                            n2_v,
                                            core::arch::aarch64::vdupq_n_f32(0.16),
                                        );
                                    let shore_micro_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vmulq_n_f32(
                                                core::arch::aarch64::vsubq_f32(
                                                    n2_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.5),
                                                ),
                                                0.045,
                                            ),
                                            core::arch::aarch64::vmulq_n_f32(grain_n_v, 0.058),
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vdupq_n_f32(0.28),
                                                micro_fade_v,
                                                core::arch::aarch64::vdupq_n_f32(0.72),
                                            ),
                                        );
                                    let puddle_h_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vaddq_f32(wet_field_v, shore_micro_v);
                                    let shore_w_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vdupq_n_f32(0.020),
                                                    fw_xz_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.042),
                                                ),
                                                core::arch::aarch64::vdupq_n_f32(0.020),
                                            ),
                                            core::arch::aarch64::vdupq_n_f32(0.095),
                                        );
                                    let puddle_hi: f32 = core::arch::aarch64::vmaxvq_f32(
                                        core::arch::aarch64::vaddq_f32(
                                            puddle_h_v,
                                            core::arch::aarch64::vsubq_f32(
                                                shore_w_v,
                                                core::arch::aarch64::vdupq_n_f32(0.60),
                                            ),
                                        ),
                                    );
                                    let pure_puddle_ok: bool = puddle_hi > 0.0005
                                        && core::arch::aarch64::vminvq_f32(
                                            core::arch::aarch64::vsubq_f32(abs_u_v, fw_u_v),
                                        ) > 0.42
                                        && core::arch::aarch64::vminvq_f32(
                                            core::arch::aarch64::vsubq_f32(
                                                core::arch::aarch64::vabsq_f32(
                                                    core::arch::aarch64::vsubq_f32(
                                                        abs_u_v,
                                                        core::arch::aarch64::vdupq_n_f32(4.65),
                                                    ),
                                                ),
                                                fw_u_v,
                                            ),
                                        ) > 0.20
                                        && core::arch::aarch64::vmaxvq_f32(
                                            core::arch::aarch64::vaddq_f32(abs_u_v, fw_u_v),
                                        ) < 9.05;
                                    if puddle_hi <= 0.0005 || pure_puddle_ok {
                                        let tp_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmaxq_f32(
                                                    core::arch::aarch64::vmulq_n_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            d_v,
                                                            core::arch::aarch64::vdupq_n_f32(54.0),
                                                        ),
                                                        1.0 / 86.0,
                                                    ),
                                                    zero,
                                                ),
                                                one,
                                            );
                                        let puddle_fade_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vfmsq_f32(
                                                one,
                                                core::arch::aarch64::vmulq_f32(tp_v, tp_v),
                                                core::arch::aarch64::vfmsq_f32(three_v, two, tp_v),
                                            );
                                        let wp_t_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmaxq_f32(
                                                    core::arch::aarch64::vmulq_n_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            wet_field_v,
                                                            core::arch::aarch64::vdupq_n_f32(0.45),
                                                        ),
                                                        1.0 / 0.15,
                                                    ),
                                                    zero,
                                                ),
                                                one,
                                            );
                                        let wet_por_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(
                                                core::arch::aarch64::vmulq_f32(
                                                    core::arch::aarch64::vmulq_f32(wp_t_v, wp_t_v),
                                                    core::arch::aarch64::vfmsq_f32(
                                                        three_v, two, wp_t_v,
                                                    ),
                                                ),
                                                puddle_fade_v,
                                            );
                                        let dry_scale_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(
                                                core::arch::aarch64::vmulq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        one,
                                                        core::arch::aarch64::vmulq_n_f32(
                                                            grain_n_v, 0.50,
                                                        ),
                                                        micro_fade_v,
                                                    ),
                                                    core::arch::aarch64::vfmsq_f32(
                                                        one,
                                                        tire_wear_v,
                                                        core::arch::aarch64::vdupq_n_f32(0.22),
                                                    ),
                                                ),
                                                core::arch::aarch64::vfmsq_f32(
                                                    one,
                                                    gutter_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.24),
                                                ),
                                            );
                                        let base_r_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_n_f32(
                                                dry_scale_v,
                                                tri.mat_base.get_x().mul_add(1.38, 0.036),
                                            );
                                        let base_g_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_n_f32(
                                                dry_scale_v,
                                                tri.mat_base.get_y().mul_add(1.38, 0.0365),
                                            );
                                        let base_b_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_n_f32(
                                                dry_scale_v,
                                                tri.mat_base.get_z().mul_add(1.38, 0.037),
                                            );
                                        let mut r_col: core::arch::aarch64::float32x4_t = base_r_v;
                                        let mut g_col: core::arch::aarch64::float32x4_t = base_g_v;
                                        let mut b_col: core::arch::aarch64::float32x4_t = base_b_v;
                                        let gm_road_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(grain_n_v, micro_fade_v);
                                        if !pure_puddle_ok
                                            && core::arch::aarch64::vminvq_f32(
                                                core::arch::aarch64::vsubq_f32(abs_u_v, fw_u_v),
                                            ) <= 0.35
                                        {
                                            let half_fwu: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmulq_n_f32(fw_u_v, 0.5);
                                            let yellow_w: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmaxq_f32(
                                                    core::arch::aarch64::vmulq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            core::arch::aarch64::vminq_f32(
                                                                core::arch::aarch64::vaddq_f32(
                                                                    abs_u_v, half_fwu,
                                                                ),
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    0.305,
                                                                ),
                                                            ),
                                                            core::arch::aarch64::vmaxq_f32(
                                                                core::arch::aarch64::vsubq_f32(
                                                                    abs_u_v, half_fwu,
                                                                ),
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    0.135,
                                                                ),
                                                            ),
                                                        ),
                                                        Self::neon_rcp_4x(fw_u_v),
                                                    ),
                                                    zero,
                                                ),
                                                one,
                                            );
                                            if core::arch::aarch64::vmaxvq_f32(yellow_w) > 0.005 {
                                                let p_vis: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vdupq_n_f32(0.94),
                                                        gm_road_v,
                                                        core::arch::aarch64::vdupq_n_f32(0.16),
                                                    );
                                                let y_t: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_n_f32(
                                                        yellow_w, 0.95,
                                                    );
                                                r_col = Self::neon_lerp_4x(
                                                    r_col,
                                                    core::arch::aarch64::vmulq_n_f32(p_vis, 0.64),
                                                    y_t,
                                                );
                                                g_col = Self::neon_lerp_4x(
                                                    g_col,
                                                    core::arch::aarch64::vmulq_n_f32(p_vis, 0.43),
                                                    y_t,
                                                );
                                                b_col = Self::neon_lerp_4x(
                                                    b_col,
                                                    core::arch::aarch64::vmulq_n_f32(p_vis, 0.06),
                                                    y_t,
                                                );
                                            }
                                        }
                                        let on_lane_4: bool = !pure_puddle_ok
                                            && core::arch::aarch64::vminvq_f32(
                                                core::arch::aarch64::vsubq_f32(
                                                    core::arch::aarch64::vabsq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            abs_u_v,
                                                            core::arch::aarch64::vdupq_n_f32(4.65),
                                                        ),
                                                    ),
                                                    fw_u_v,
                                                ),
                                            ) <= 0.12;
                                        let on_sh_4: bool = !pure_puddle_ok
                                            && core::arch::aarch64::vminvq_f32(
                                                core::arch::aarch64::vsubq_f32(
                                                    core::arch::aarch64::vabsq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            abs_u_v,
                                                            core::arch::aarch64::vdupq_n_f32(9.25),
                                                        ),
                                                    ),
                                                    fw_u_v,
                                                ),
                                            ) <= 0.15;
                                        if on_lane_4 || on_sh_4 {
                                            let half_fwu: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmulq_n_f32(fw_u_v, 0.5);
                                            let inv_fwu: core::arch::aarch64::float32x4_t =
                                                Self::neon_rcp_4x(fw_u_v);
                                            let u_hi: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vaddq_f32(abs_u_v, half_fwu);
                                            let u_lo: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vsubq_f32(abs_u_v, half_fwu);
                                            let lane_w: core::arch::aarch64::float32x4_t =
                                                if on_lane_4 {
                                                    let fw_s_v: core::arch::aarch64::float32x4_t =
                                                        core::arch::aarch64::vmaxq_f32(
                                                            core::arch::aarch64::vmulq_n_f32(
                                                                world_px_v, 2.35,
                                                            ),
                                                            core::arch::aarch64::vdupq_n_f32(0.015),
                                                        );
                                                    let dash_on: core::arch::aarch64::float32x4_t =
                                                        Self::neon_box_pulse_0_4x(
                                                            core::arch::aarch64::vmulq_n_f32(
                                                                road_s_v, 0.12472407,
                                                            ),
                                                            0.42,
                                                            core::arch::aarch64::vmulq_n_f32(
                                                                fw_s_v, 0.12472407,
                                                            ),
                                                        );
                                                    let band_l: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vminq_f32(
                                                    core::arch::aarch64::vmaxq_f32(
                                                        core::arch::aarch64::vmulq_f32(
                                                            core::arch::aarch64::vsubq_f32(
                                                                core::arch::aarch64::vminq_f32(
                                                                    u_hi,
                                                                    core::arch::aarch64::vdupq_n_f32(
                                                                        4.735,
                                                                    ),
                                                                ),
                                                                core::arch::aarch64::vmaxq_f32(
                                                                    u_lo,
                                                                    core::arch::aarch64::vdupq_n_f32(
                                                                        4.565,
                                                                    ),
                                                                ),
                                                            ),
                                                            inv_fwu,
                                                        ),
                                                        zero,
                                                    ),
                                                    one,
                                                );
                                                    core::arch::aarch64::vmulq_f32(band_l, dash_on)
                                                } else {
                                                    zero
                                                };
                                            let sh_w: core::arch::aarch64::float32x4_t = if on_sh_4
                                            {
                                                core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmaxq_f32(
                                                    core::arch::aarch64::vmulq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            core::arch::aarch64::vminq_f32(
                                                                u_hi,
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    9.35,
                                                                ),
                                                            ),
                                                            core::arch::aarch64::vmaxq_f32(
                                                                u_lo,
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    9.15,
                                                                ),
                                                            ),
                                                        ),
                                                        inv_fwu,
                                                    ),
                                                    zero,
                                                ),
                                                one,
                                            )
                                            } else {
                                                zero
                                            };
                                            let white_w: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmaxq_f32(sh_w, lane_w);
                                            if core::arch::aarch64::vmaxvq_f32(white_w) > 0.005 {
                                                let p_vis: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vdupq_n_f32(0.92),
                                                        gm_road_v,
                                                        core::arch::aarch64::vdupq_n_f32(0.14),
                                                    );
                                                let w_t: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_n_f32(white_w, 0.92);
                                                r_col = Self::neon_lerp_4x(
                                                    r_col,
                                                    core::arch::aarch64::vmulq_n_f32(p_vis, 0.66),
                                                    w_t,
                                                );
                                                g_col = Self::neon_lerp_4x(
                                                    g_col,
                                                    core::arch::aarch64::vmulq_n_f32(p_vis, 0.65),
                                                    w_t,
                                                );
                                                b_col = Self::neon_lerp_4x(
                                                    b_col,
                                                    core::arch::aarch64::vmulq_n_f32(p_vis, 0.62),
                                                    w_t,
                                                );
                                            }
                                        }
                                        let mut dr_saved: core::arch::aarch64::float32x4_t = zero;
                                        let mut dg_saved: core::arch::aarch64::float32x4_t = zero;
                                        let mut db_saved: core::arch::aarch64::float32x4_t = zero;
                                        let have_wet_por: bool =
                                            core::arch::aarch64::vmaxvq_f32(wet_por_v) > 0.001;
                                        if have_wet_por {
                                            let min_c: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vdupq_n_f32(1.0e-4);
                                            let c21: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vdupq_n_f32(0.21);
                                            let c88: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vdupq_n_f32(0.88);
                                            let c09: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vdupq_n_f32(0.09);
                                            let cr_c: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmaxq_f32(r_col, min_c);
                                            let cg_c: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmaxq_f32(g_col, min_c);
                                            let cb_c: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmaxq_f32(b_col, min_c);
                                            dr_saved = core::arch::aarch64::vmulq_f32(
                                                cr_c,
                                                core::arch::aarch64::vfmsq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        c21,
                                                        c88,
                                                        core::arch::aarch64::vsqrtq_f32(cr_c),
                                                    ),
                                                    c09,
                                                    cr_c,
                                                ),
                                            );
                                            dg_saved = core::arch::aarch64::vmulq_f32(
                                                cg_c,
                                                core::arch::aarch64::vfmsq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        c21,
                                                        c88,
                                                        core::arch::aarch64::vsqrtq_f32(cg_c),
                                                    ),
                                                    c09,
                                                    cg_c,
                                                ),
                                            );
                                            db_saved = core::arch::aarch64::vmulq_f32(
                                                cb_c,
                                                core::arch::aarch64::vfmsq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        c21,
                                                        c88,
                                                        core::arch::aarch64::vsqrtq_f32(cb_c),
                                                    ),
                                                    c09,
                                                    cb_c,
                                                ),
                                            );
                                            r_col = Self::neon_lerp_4x(
                                                r_col,
                                                core::arch::aarch64::vmulq_n_f32(dr_saved, 0.60),
                                                wet_por_v,
                                            );
                                            g_col = Self::neon_lerp_4x(
                                                g_col,
                                                core::arch::aarch64::vmulq_n_f32(dg_saved, 0.60),
                                                wet_por_v,
                                            );
                                            b_col = Self::neon_lerp_4x(
                                                b_col,
                                                core::arch::aarch64::vmulq_n_f32(db_saved, 0.60),
                                                wet_por_v,
                                            );
                                        }
                                        let dry_tgt: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vdupq_n_f32(0.015),
                                                    fresnel_t,
                                                    core::arch::aarch64::vdupq_n_f32(0.03),
                                                ),
                                                tire_wear_v,
                                                core::arch::aarch64::vdupq_n_f32(0.015),
                                            );
                                        let damp_tgt: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vdupq_n_f32(0.04),
                                                fresnel_t,
                                                core::arch::aarch64::vdupq_n_f32(0.22),
                                            );
                                        let mut surf_tgt: core::arch::aarch64::float32x4_t =
                                            Self::neon_lerp_4x(dry_tgt, damp_tgt, wet_por_v);
                                        if pure_puddle_ok {
                                            let wm_t: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vminq_f32(
                                                    core::arch::aarch64::vmaxq_f32(
                                                        core::arch::aarch64::vmulq_f32(
                                                            core::arch::aarch64::vsubq_f32(
                                                                puddle_h_v,
                                                                core::arch::aarch64::vsubq_f32(
                                                                    core::arch::aarch64::vdupq_n_f32(
                                                                        0.60,
                                                                    ),
                                                                    shore_w_v,
                                                                ),
                                                            ),
                                                            Self::neon_rcp_4x(
                                                                core::arch::aarch64::vaddq_f32(
                                                                    shore_w_v, shore_w_v,
                                                                ),
                                                            ),
                                                        ),
                                                        zero,
                                                    ),
                                                    one,
                                                );
                                            let wm_v: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmulq_f32(
                                                    core::arch::aarch64::vmulq_f32(
                                                        core::arch::aarch64::vmulq_f32(wm_t, wm_t),
                                                        core::arch::aarch64::vfmsq_f32(
                                                            three_v, two, wm_t,
                                                        ),
                                                    ),
                                                    puddle_fade_v,
                                                );
                                            if core::arch::aarch64::vmaxvq_f32(wm_v) > 0.005 {
                                                let wd_v: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_f32(
                                                        core::arch::aarch64::vminq_f32(
                                                            core::arch::aarch64::vmaxq_f32(
                                                                core::arch::aarch64::vmulq_n_f32(
                                                                    core::arch::aarch64::vsubq_f32(
                                                                        wet_field_v,
                                                                        core::arch::aarch64::vdupq_n_f32(
                                                                            0.58,
                                                                        ),
                                                                    ),
                                                                    3.8,
                                                                ),
                                                                zero,
                                                            ),
                                                            one,
                                                        ),
                                                        wm_v,
                                                    );
                                                let mt_v: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vminq_f32(
                                                        core::arch::aarch64::vmaxq_f32(
                                                            core::arch::aarch64::vmulq_n_f32(
                                                                wd_v,
                                                                1.0 / 0.22,
                                                            ),
                                                            zero,
                                                        ),
                                                        one,
                                                    );
                                                let men_rim: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vfmsq_f32(
                                                        one,
                                                        core::arch::aarch64::vfmsq_f32(
                                                            one,
                                                            core::arch::aarch64::vmulq_f32(
                                                                mt_v, mt_v,
                                                            ),
                                                            core::arch::aarch64::vfmsq_f32(
                                                                three_v, two, mt_v,
                                                            ),
                                                        ),
                                                        core::arch::aarch64::vdupq_n_f32(0.18),
                                                    );
                                                let men58: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_n_f32(men_rim, 0.58);
                                                let c48: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vdupq_n_f32(0.48);
                                                let c235: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vdupq_n_f32(0.235);
                                                let wr: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_n_f32(wd_v, 1.15);
                                                let wg: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_n_f32(wd_v, 0.88);
                                                let wb: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_n_f32(wd_v, 0.72);
                                                let er_v: core::arch::aarch64::float32x4_t =
                                                    Self::neon_rcp_4x(
                                                        core::arch::aarch64::vfmaq_f32(
                                                            core::arch::aarch64::vaddq_f32(one, wr),
                                                            core::arch::aarch64::vmulq_f32(wr, wr),
                                                            core::arch::aarch64::vfmaq_f32(
                                                                c48, wr, c235,
                                                            ),
                                                        ),
                                                    );
                                                let eg_v: core::arch::aarch64::float32x4_t =
                                                    Self::neon_rcp_4x(
                                                        core::arch::aarch64::vfmaq_f32(
                                                            core::arch::aarch64::vaddq_f32(one, wg),
                                                            core::arch::aarch64::vmulq_f32(wg, wg),
                                                            core::arch::aarch64::vfmaq_f32(
                                                                c48, wg, c235,
                                                            ),
                                                        ),
                                                    );
                                                let eb_v: core::arch::aarch64::float32x4_t =
                                                    Self::neon_rcp_4x(
                                                        core::arch::aarch64::vfmaq_f32(
                                                            core::arch::aarch64::vaddq_f32(one, wb),
                                                            core::arch::aarch64::vmulq_f32(wb, wb),
                                                            core::arch::aarch64::vfmaq_f32(
                                                                c48, wb, c235,
                                                            ),
                                                        ),
                                                    );
                                                let sub_r: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_f32(
                                                        core::arch::aarch64::vmulq_f32(
                                                            dr_saved, er_v,
                                                        ),
                                                        men58,
                                                    );
                                                let sub_g: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_f32(
                                                        core::arch::aarch64::vmulq_f32(
                                                            dg_saved, eg_v,
                                                        ),
                                                        men58,
                                                    );
                                                let sub_b: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vmulq_f32(
                                                        core::arch::aarch64::vmulq_f32(
                                                            db_saved, eb_v,
                                                        ),
                                                        men58,
                                                    );
                                                let wm_gt: core::arch::aarch64::uint32x4_t =
                                                    core::arch::aarch64::vcgtq_f32(
                                                        wm_v,
                                                        core::arch::aarch64::vdupq_n_f32(0.005),
                                                    );
                                                r_col = core::arch::aarch64::vbslq_f32(
                                                    wm_gt,
                                                    Self::neon_lerp_4x(r_col, sub_r, wm_v),
                                                    r_col,
                                                );
                                                g_col = core::arch::aarch64::vbslq_f32(
                                                    wm_gt,
                                                    Self::neon_lerp_4x(g_col, sub_g, wm_v),
                                                    g_col,
                                                );
                                                b_col = core::arch::aarch64::vbslq_f32(
                                                    wm_gt,
                                                    Self::neon_lerp_4x(b_col, sub_b, wm_v),
                                                    b_col,
                                                );
                                                let rip_v: core::arch::aarch64::float32x4_t =
                                                    if min_d < 72.0
                                                        && core::arch::aarch64::vmaxvq_f32(wd_v)
                                                            > 0.03
                                                    {
                                                        let rf_d: core::arch::aarch64::float32x4_t =
                                                            core::arch::aarch64::vsubq_f32(
                                                                one,
                                                                core::arch::aarch64::vminq_f32(
                                                                    core::arch::aarch64::vmaxq_f32(
                                                                        core::arch::aarch64::vmulq_n_f32(
                                                                            core::arch::aarch64::vsubq_f32(
                                                                                d_v,
                                                                                core::arch::aarch64::vdupq_n_f32(
                                                                                    24.0,
                                                                                ),
                                                                            ),
                                                                            1.0 / 48.0,
                                                                        ),
                                                                        zero,
                                                                    ),
                                                                    one,
                                                                ),
                                                            );
                                                        let rf_w: core::arch::aarch64::float32x4_t =
                                                            core::arch::aarch64::vminq_f32(
                                                                core::arch::aarch64::vmaxq_f32(
                                                                    core::arch::aarch64::vmulq_n_f32(
                                                                        core::arch::aarch64::vsubq_f32(
                                                                            wd_v,
                                                                            core::arch::aarch64::vdupq_n_f32(
                                                                                0.03,
                                                                            ),
                                                                        ),
                                                                        1.0 / 0.23,
                                                                    ),
                                                                    zero,
                                                                ),
                                                                one,
                                                            );
                                                        let rf_v: core::arch::aarch64::float32x4_t =
                                                            core::arch::aarch64::vmulq_f32(
                                                                core::arch::aarch64::vmulq_f32(
                                                                    core::arch::aarch64::vmulq_f32(
                                                                        rf_d, rf_d,
                                                                    ),
                                                                    core::arch::aarch64::vfmsq_f32(
                                                                        three_v, two, rf_d,
                                                                    ),
                                                                ),
                                                                rf_w,
                                                            );
                                                        if core::arch::aarch64::vmaxvq_f32(rf_v)
                                                            > 0.005
                                                        {
                                                            let mut wx_a: [f32; 4] = [0.0; 4];
                                                            let mut wz_a: [f32; 4] = [0.0; 4];
                                                            let mut rf_a: [f32; 4] = [0.0; 4];
                                                            let mut rm_a: [f32; 4] = [0.0; 4];
                                                            core::arch::aarch64::vst1q_f32(
                                                                wx_a.as_mut_ptr(),
                                                                wpx_v,
                                                            );
                                                            core::arch::aarch64::vst1q_f32(
                                                                wz_a.as_mut_ptr(),
                                                                wpz_v,
                                                            );
                                                            core::arch::aarch64::vst1q_f32(
                                                                rf_a.as_mut_ptr(),
                                                                rf_v,
                                                            );
                                                            let wt_s: f32 =
                                                                frame_context.world_time_secs;
                                                            for rl in 0..4usize {
                                                                if rf_a[rl] > 0.005 {
                                                                    let c1: f32 =
                                                                        Self::fast_sin_cos_3d(
                                                                            wx_a[rl] * 2.4
                                                                                + wz_a[rl] * 1.5
                                                                                - wt_s * 1.85,
                                                                        )
                                                                        .1;
                                                                    let c2: f32 =
                                                                        Self::fast_sin_cos_3d(
                                                                            -wx_a[rl] * 1.8
                                                                                + wz_a[rl] * 3.1
                                                                                - wt_s * 2.35,
                                                                        )
                                                                        .1;
                                                                    let gx: f32 = ((c1 * 2.4
                                                                        - c2 * 1.8)
                                                                        * 0.0028
                                                                        * rf_a[rl])
                                                                        .clamp(-0.018, 0.018);
                                                                    let gz: f32 = ((c1 * 1.5
                                                                        + c2 * 3.1)
                                                                        * 0.0028
                                                                        * rf_a[rl])
                                                                        .clamp(-0.018, 0.018);
                                                                    rm_a[rl] = (gx + gz) * 1.6;
                                                                }
                                                            }
                                                            core::arch::aarch64::vld1q_f32(
                                                                rm_a.as_ptr(),
                                                            )
                                                        } else {
                                                            zero
                                                        }
                                                    } else {
                                                        zero
                                                    };
                                                let fw_v: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vdupq_n_f32(0.02),
                                                        fresnel_t,
                                                        core::arch::aarch64::vdupq_n_f32(0.98),
                                                    );
                                                let wtgt: core::arch::aarch64::float32x4_t =
                                                    core::arch::aarch64::vminq_f32(
                                                        core::arch::aarch64::vmaxq_f32(
                                                            core::arch::aarch64::vaddq_f32(
                                                                fw_v, rip_v,
                                                            ),
                                                            core::arch::aarch64::vdupq_n_f32(0.02),
                                                        ),
                                                        core::arch::aarch64::vdupq_n_f32(0.82),
                                                    );
                                                surf_tgt = core::arch::aarch64::vbslq_f32(
                                                    wm_gt,
                                                    Self::neon_lerp_4x(surf_tgt, wtgt, wm_v),
                                                    surf_tgt,
                                                );
                                            }
                                        }
                                        let rf_den: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vminq_f32(
                                                core::arch::aarch64::vmaxq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vdupq_n_f32(
                                                            0.18 + tri.metallic * 0.25,
                                                        ),
                                                        fresnel_t,
                                                        core::arch::aarch64::vdupq_n_f32(0.82),
                                                    ),
                                                    core::arch::aarch64::vdupq_n_f32(0.18),
                                                ),
                                                core::arch::aarch64::vdupq_n_f32(0.95),
                                            );
                                        sb_r = r_col;
                                        sb_g = g_col;
                                        sb_b = b_col;
                                        s_refl = core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_f32(
                                                    surf_tgt,
                                                    Self::neon_rcp_4x(rf_den),
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                        simd_road_done = true;
                                    }
                                }
                            }
                        } else if all_land_4 {
                            let need_a0: bool = min_d < 48.0;
                            let a0_v: core::arch::aarch64::float32x4_t = if need_a0 {
                                Self::sky_value_noise_4x(
                                    core::arch::aarch64::vmulq_n_f32(wpx_v, 8.5),
                                    core::arch::aarch64::vmulq_n_f32(wpz_v, 8.5),
                                )
                            } else {
                                core::arch::aarch64::vdupq_n_f32(0.5)
                            };
                            let west_park_hit: bool =
                                core::arch::aarch64::vminvq_f32(wpx_v) < -53.0;
                            let inner_box_hit: bool = core::arch::aarch64::vminvq_f32(d_spine_v)
                                < 49.0
                                && core::arch::aarch64::vminvq_f32(abs_z_v) < 126.0;
                            let maybe_park: bool = if west_park_hit {
                                true
                            } else if inner_box_hit {
                                let im_v: core::arch::aarch64::float32x4_t =
                                    Self::sky_value_noise_4x(
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(1.2),
                                            wpx_v,
                                            core::arch::aarch64::vdupq_n_f32(0.045),
                                        ),
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(-2.8),
                                            wpz_v,
                                            core::arch::aarch64::vdupq_n_f32(0.045),
                                        ),
                                    );
                                core::arch::aarch64::vmaxvq_f32(im_v) > 0.36
                            } else {
                                false
                            };
                            if !maybe_park && core::arch::aarch64::vminvq_f32(wpx_v) >= -50.0 {
                                let world_px_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmaxq_f32(
                                        core::arch::aarch64::vmulq_n_f32(
                                            d_v,
                                            frame_context.inv_height * 2.10,
                                        ),
                                        core::arch::aarch64::vdupq_n_f32(0.018),
                                    );
                                let fw_x_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_n_f32(world_px_v, 1.15);
                                let bay_clear: bool = core::arch::aarch64::vmaxvq_f32(
                                    core::arch::aarch64::vfmaq_f32(
                                        wpx_v,
                                        fw_x_v,
                                        core::arch::aarch64::vdupq_n_f32(0.5),
                                    ),
                                ) <= 143.99;
                                if bay_clear {
                                    let fw_z_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_n_f32(world_px_v, 2.35);
                                    let fw_xz_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_n_f32(world_px_v, 2.616_295);
                                    let tm_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vsubq_f32(
                                                        d_v,
                                                        core::arch::aarch64::vdupq_n_f32(14.0),
                                                    ),
                                                    1.0 / 34.0,
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                    let tm_s: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_f32(
                                            core::arch::aarch64::vmulq_f32(tm_v, tm_v),
                                            core::arch::aarch64::vfmsq_f32(
                                                core::arch::aarch64::vdupq_n_f32(3.0),
                                                tm_v,
                                                core::arch::aarch64::vdupq_n_f32(2.0),
                                            ),
                                        );
                                    let fw_t: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vsubq_f32(
                                                        fw_xz_v,
                                                        core::arch::aarch64::vdupq_n_f32(0.05),
                                                    ),
                                                    1.0 / 0.17,
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                    let micro_fade_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_f32(
                                            core::arch::aarch64::vsubq_f32(one, tm_s),
                                            core::arch::aarch64::vsubq_f32(one, fw_t),
                                        );
                                    let grain_n_v: core::arch::aarch64::float32x4_t =
                                        if core::arch::aarch64::vmaxvq_f32(micro_fade_v) > 0.01 {
                                            let agg_v: core::arch::aarch64::float32x4_t =
                                                if core::arch::aarch64::vminvq_f32(fw_xz_v) < 0.08 {
                                                    let a1_v: core::arch::aarch64::float32x4_t =
                                                        Self::sky_value_noise_4x(
                                                            core::arch::aarch64::vfmaq_f32(
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    7.3,
                                                                ),
                                                                wpx_v,
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    24.0,
                                                                ),
                                                            ),
                                                            core::arch::aarch64::vfmaq_f32(
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    -4.1,
                                                                ),
                                                                wpz_v,
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    24.0,
                                                                ),
                                                            ),
                                                        );
                                                    let fine_m: core::arch::aarch64::uint32x4_t =
                                                        core::arch::aarch64::vcltq_f32(
                                                            fw_xz_v,
                                                            core::arch::aarch64::vdupq_n_f32(0.08),
                                                        );
                                                    let mix_a: core::arch::aarch64::float32x4_t =
                                                        core::arch::aarch64::vfmaq_f32(
                                                            core::arch::aarch64::vmulq_n_f32(
                                                                a1_v, 0.52,
                                                            ),
                                                            a0_v,
                                                            core::arch::aarch64::vdupq_n_f32(0.48),
                                                        );
                                                    core::arch::aarch64::vbslq_f32(
                                                        fine_m, mix_a, a0_v,
                                                    )
                                                } else {
                                                    a0_v
                                                };
                                            let act_m: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vcgtq_f32(
                                                    micro_fade_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.01),
                                                );
                                            core::arch::aarch64::vsubq_f32(
                                                core::arch::aarch64::vbslq_f32(
                                                    act_m,
                                                    agg_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.5),
                                                ),
                                                core::arch::aarch64::vdupq_n_f32(0.5),
                                            )
                                        } else {
                                            zero
                                        };
                                    let z_cob: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_n_f32(wpz_v, 1.65);
                                    let cob_row: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vrndmq_f32(z_cob);
                                    let half_row: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_n_f32(cob_row, 0.5);
                                    let row_fract: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vsubq_f32(
                                            half_row,
                                            core::arch::aarch64::vrndq_f32(half_row),
                                        );
                                    let cob_u: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vmulq_n_f32(wpx_v, 1.25),
                                            row_fract,
                                            core::arch::aarch64::vdupq_n_f32(0.5),
                                        );
                                    let cob_su: core::arch::aarch64::float32x4_t =
                                        Self::neon_box_pulse_0_4x(
                                            cob_u,
                                            0.075,
                                            core::arch::aarch64::vmulq_n_f32(fw_x_v, 1.25),
                                        );
                                    let cob_sv: core::arch::aarch64::float32x4_t =
                                        Self::neon_box_pulse_0_4x(
                                            z_cob,
                                            0.085,
                                            core::arch::aarch64::vmulq_n_f32(fw_z_v, 1.65),
                                        );
                                    let cj_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vfmsq_f32(
                                                    core::arch::aarch64::vaddq_f32(cob_su, cob_sv),
                                                    cob_su,
                                                    cob_sv,
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                    let cob_ct: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vsubq_f32(
                                                        fw_xz_v,
                                                        core::arch::aarch64::vdupq_n_f32(0.08),
                                                    ),
                                                    1.0 / 0.18,
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                    let cv_v: core::arch::aarch64::float32x4_t =
                                        if core::arch::aarch64::vminvq_f32(cob_ct) >= 1.0 {
                                            one
                                        } else {
                                            let ix_v: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vreinterpretq_u32_s32(
                                                    core::arch::aarch64::vcvtq_s32_f32(
                                                        core::arch::aarch64::vrndmq_f32(cob_u),
                                                    ),
                                                );
                                            let iy_v: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vreinterpretq_u32_s32(
                                                    core::arch::aarch64::vcvtq_s32_f32(cob_row),
                                                );
                                            let mut bits: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vaddq_u32(
                                                    core::arch::aarch64::vmulq_n_u32(
                                                        ix_v,
                                                        374_761_393,
                                                    ),
                                                    core::arch::aarch64::vmulq_n_u32(
                                                        iy_v,
                                                        668_265_263,
                                                    ),
                                                );
                                            bits = core::arch::aarch64::vmulq_n_u32(
                                                core::arch::aarch64::veorq_u32(
                                                    bits,
                                                    core::arch::aarch64::vshrq_n_u32::<13>(bits),
                                                ),
                                                1_274_126_177,
                                            );
                                            bits = core::arch::aarch64::veorq_u32(
                                                bits,
                                                core::arch::aarch64::vshrq_n_u32::<16>(bits),
                                            );
                                            let cob_h: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vcvtq_f32_u32(
                                                        core::arch::aarch64::vandq_u32(
                                                            bits,
                                                            core::arch::aarch64::vdupq_n_u32(
                                                                0x00FF_FFFF,
                                                            ),
                                                        ),
                                                    ),
                                                    1.0 / 16_777_215.0,
                                                );
                                            let ct_s: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmulq_f32(
                                                    core::arch::aarch64::vmulq_f32(cob_ct, cob_ct),
                                                    core::arch::aarch64::vfmsq_f32(
                                                        core::arch::aarch64::vdupq_n_f32(3.0),
                                                        cob_ct,
                                                        core::arch::aarch64::vdupq_n_f32(2.0),
                                                    ),
                                                );
                                            let cv_raw: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vfmaq_f32(
                                                    one,
                                                    core::arch::aarch64::vmulq_f32(
                                                        core::arch::aarch64::vsubq_f32(
                                                            cob_h,
                                                            core::arch::aarch64::vdupq_n_f32(0.5),
                                                        ),
                                                        core::arch::aarch64::vsubq_f32(one, ct_s),
                                                    ),
                                                    core::arch::aarch64::vdupq_n_f32(0.20),
                                                );
                                            core::arch::aarch64::vbslq_f32(
                                                core::arch::aarch64::vcgeq_f32(cob_ct, one),
                                                one,
                                                cv_raw,
                                            )
                                        };
                                    let cob_scale: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_f32(
                                            core::arch::aarch64::vmulq_f32(
                                                cv_v,
                                                core::arch::aarch64::vfmsq_f32(
                                                    one,
                                                    cj_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.34),
                                                ),
                                            ),
                                            core::arch::aarch64::vfmaq_f32(
                                                one,
                                                core::arch::aarch64::vmulq_f32(
                                                    grain_n_v,
                                                    micro_fade_v,
                                                ),
                                                core::arch::aarch64::vdupq_n_f32(0.14),
                                            ),
                                        );
                                    let in_loop: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vcltq_f32(
                                            d_spine_v,
                                            core::arch::aarch64::vdupq_n_f32(64.0),
                                        );
                                    let p_r: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vbslq_f32(
                                            in_loop,
                                            core::arch::aarch64::vdupq_n_f32(0.22),
                                            core::arch::aarch64::vdupq_n_f32(0.17),
                                        );
                                    let p_g: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vbslq_f32(
                                            in_loop,
                                            core::arch::aarch64::vdupq_n_f32(0.21),
                                            core::arch::aarch64::vdupq_n_f32(0.175),
                                        );
                                    let p_b: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vbslq_f32(
                                            in_loop,
                                            core::arch::aarch64::vdupq_n_f32(0.195),
                                            core::arch::aarch64::vdupq_n_f32(0.18),
                                        );
                                    let rf_den: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vdupq_n_f32(
                                                        0.18 + tri.metallic * 0.25,
                                                    ),
                                                    fresnel_t,
                                                    core::arch::aarch64::vdupq_n_f32(0.82),
                                                ),
                                                core::arch::aarch64::vdupq_n_f32(0.18),
                                            ),
                                            core::arch::aarch64::vdupq_n_f32(0.95),
                                        );
                                    let land_tgt: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(0.025),
                                            fresnel_t,
                                            core::arch::aarch64::vdupq_n_f32(0.04),
                                        );
                                    sb_r = core::arch::aarch64::vmulq_f32(p_r, cob_scale);
                                    sb_g = core::arch::aarch64::vmulq_f32(p_g, cob_scale);
                                    sb_b = core::arch::aarch64::vmulq_f32(p_b, cob_scale);
                                    s_refl = core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vmulq_f32(
                                                land_tgt,
                                                Self::neon_rcp_4x(rf_den),
                                            ),
                                            zero,
                                        ),
                                        one,
                                    );
                                    simd_road_done = true;
                                }
                            }
                            if !simd_road_done && maybe_park {
                                let g1_v: core::arch::aarch64::float32x4_t =
                                    Self::sky_value_noise_4x(
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(3.4),
                                            wpx_v,
                                            core::arch::aarch64::vdupq_n_f32(0.085),
                                        ),
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(-1.9),
                                            wpz_v,
                                            core::arch::aarch64::vdupq_n_f32(0.085),
                                        ),
                                    );
                                let g2_v: core::arch::aarch64::float32x4_t =
                                    Self::sky_value_noise_4x(
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(-7.1),
                                            wpx_v,
                                            core::arch::aarch64::vdupq_n_f32(0.42),
                                        ),
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(4.8),
                                            wpz_v,
                                            core::arch::aarch64::vdupq_n_f32(0.42),
                                        ),
                                    );
                                let min_wpx: f32 = core::arch::aarch64::vminvq_f32(wpx_v);
                                let max_wpx: f32 = core::arch::aarch64::vmaxvq_f32(wpx_v);
                                let pure_west_park: bool = (min_wpx >= -67.2 && max_wpx <= -59.0)
                                    || (min_wpx >= -124.0 && max_wpx <= -116.8);
                                if pure_west_park {
                                    let world_px_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vmulq_n_f32(
                                                d_v,
                                                frame_context.inv_height * 2.10,
                                            ),
                                            core::arch::aarch64::vdupq_n_f32(0.018),
                                        );
                                    let fw_xz_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_n_f32(world_px_v, 2.616_295);
                                    let tm_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vsubq_f32(
                                                        d_v,
                                                        core::arch::aarch64::vdupq_n_f32(14.0),
                                                    ),
                                                    1.0 / 34.0,
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                    let tm_s: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_f32(
                                            core::arch::aarch64::vmulq_f32(tm_v, tm_v),
                                            core::arch::aarch64::vfmsq_f32(
                                                core::arch::aarch64::vdupq_n_f32(3.0),
                                                tm_v,
                                                core::arch::aarch64::vdupq_n_f32(2.0),
                                            ),
                                        );
                                    let fw_t: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    core::arch::aarch64::vsubq_f32(
                                                        fw_xz_v,
                                                        core::arch::aarch64::vdupq_n_f32(0.05),
                                                    ),
                                                    1.0 / 0.17,
                                                ),
                                                zero,
                                            ),
                                            one,
                                        );
                                    let micro_fade_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_f32(
                                            core::arch::aarch64::vsubq_f32(one, tm_s),
                                            core::arch::aarch64::vsubq_f32(one, fw_t),
                                        );
                                    let grain_n_v: core::arch::aarch64::float32x4_t =
                                        if core::arch::aarch64::vmaxvq_f32(micro_fade_v) > 0.01 {
                                            let agg_v: core::arch::aarch64::float32x4_t =
                                                if core::arch::aarch64::vminvq_f32(fw_xz_v) < 0.08 {
                                                    let a1_v: core::arch::aarch64::float32x4_t =
                                                        Self::sky_value_noise_4x(
                                                            core::arch::aarch64::vfmaq_f32(
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    7.3,
                                                                ),
                                                                wpx_v,
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    24.0,
                                                                ),
                                                            ),
                                                            core::arch::aarch64::vfmaq_f32(
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    -4.1,
                                                                ),
                                                                wpz_v,
                                                                core::arch::aarch64::vdupq_n_f32(
                                                                    24.0,
                                                                ),
                                                            ),
                                                        );
                                                    let fine_m: core::arch::aarch64::uint32x4_t =
                                                        core::arch::aarch64::vcltq_f32(
                                                            fw_xz_v,
                                                            core::arch::aarch64::vdupq_n_f32(0.08),
                                                        );
                                                    let mix_a: core::arch::aarch64::float32x4_t =
                                                        core::arch::aarch64::vfmaq_f32(
                                                            core::arch::aarch64::vmulq_n_f32(
                                                                a1_v, 0.52,
                                                            ),
                                                            a0_v,
                                                            core::arch::aarch64::vdupq_n_f32(0.48),
                                                        );
                                                    core::arch::aarch64::vbslq_f32(
                                                        fine_m, mix_a, a0_v,
                                                    )
                                                } else {
                                                    a0_v
                                                };
                                            let act_m: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vcgtq_f32(
                                                    micro_fade_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.01),
                                                );
                                            core::arch::aarch64::vsubq_f32(
                                                core::arch::aarch64::vbslq_f32(
                                                    act_m,
                                                    agg_v,
                                                    core::arch::aarch64::vdupq_n_f32(0.5),
                                                ),
                                                core::arch::aarch64::vdupq_n_f32(0.5),
                                            )
                                        } else {
                                            zero
                                        };
                                    let g_mix: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vmulq_n_f32(g2_v, 0.38),
                                            g1_v,
                                            core::arch::aarch64::vdupq_n_f32(0.62),
                                        );
                                    let g_sc: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vdupq_n_f32(0.92),
                                            core::arch::aarch64::vmulq_f32(grain_n_v, micro_fade_v),
                                            core::arch::aarch64::vdupq_n_f32(0.16),
                                        );
                                    let gr_v: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                        core::arch::aarch64::vdupq_n_f32(0.034),
                                        core::arch::aarch64::vdupq_n_f32(0.072),
                                        g_mix,
                                    );
                                    let gg_v: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                        core::arch::aarch64::vdupq_n_f32(0.068),
                                        core::arch::aarch64::vdupq_n_f32(0.112),
                                        g_mix,
                                    );
                                    let gb_v: core::arch::aarch64::float32x4_t = Self::neon_lerp_4x(
                                        core::arch::aarch64::vdupq_n_f32(0.022),
                                        core::arch::aarch64::vdupq_n_f32(0.036),
                                        g_mix,
                                    );
                                    let rf_den: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vdupq_n_f32(
                                                        0.18 + tri.metallic * 0.25,
                                                    ),
                                                    fresnel_t,
                                                    core::arch::aarch64::vdupq_n_f32(0.82),
                                                ),
                                                core::arch::aarch64::vdupq_n_f32(0.18),
                                            ),
                                            core::arch::aarch64::vdupq_n_f32(0.95),
                                        );
                                    let park_tgt: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_n_f32(
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vdupq_n_f32(0.025),
                                                fresnel_t,
                                                core::arch::aarch64::vdupq_n_f32(0.04),
                                            ),
                                            0.30,
                                        );
                                    sb_r = core::arch::aarch64::vmulq_f32(gr_v, g_sc);
                                    sb_g = core::arch::aarch64::vmulq_f32(gg_v, g_sc);
                                    sb_b = core::arch::aarch64::vmulq_f32(gb_v, g_sc);
                                    s_refl = core::arch::aarch64::vminq_f32(
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vmulq_f32(
                                                park_tgt,
                                                Self::neon_rcp_4x(rf_den),
                                            ),
                                            zero,
                                        ),
                                        one,
                                    );
                                    simd_road_done = true;
                                }
                            }
                        }
                        if !simd_road_done {
                            let mut x_a: [f32; 4] = [0.0; 4];
                            let mut z_a: [f32; 4] = [0.0; 4];
                            let mut d_a: [f32; 4] = [0.0; 4];
                            let mut rx_a: [f32; 4] = [0.0; 4];
                            let mut ry_a: [f32; 4] = [0.0; 4];
                            let mut rz_a: [f32; 4] = [0.0; 4];
                            let mut ft_a: [f32; 4] = [0.0; 4];
                            let mut m_a: [u32; 4] = [0; 4];
                            core::arch::aarch64::vst1q_f32(x_a.as_mut_ptr(), wpx_v);
                            core::arch::aarch64::vst1q_f32(z_a.as_mut_ptr(), wpz_v);
                            core::arch::aarch64::vst1q_f32(d_a.as_mut_ptr(), d_v);
                            core::arch::aarch64::vst1q_f32(rx_a.as_mut_ptr(), rx);
                            core::arch::aarch64::vst1q_f32(ry_a.as_mut_ptr(), ry);
                            core::arch::aarch64::vst1q_f32(rz_a.as_mut_ptr(), rz);
                            core::arch::aarch64::vst1q_f32(ft_a.as_mut_ptr(), fresnel_t);
                            core::arch::aarch64::vst1q_u32(m_a.as_mut_ptr(), m_r);
                            let (nr_a, ng_a, nb_a, rf_a): ([f32; 4], [f32; 4], [f32; 4], [f32; 4]) =
                                Self::eval_road_fallback_4x(
                                    frame_context,
                                    tri,
                                    (x_a, z_a, d_a),
                                    ([rx_a, ry_a, rz_a, ft_a], m_a),
                                );
                            sb_r = core::arch::aarch64::vld1q_f32(nr_a.as_ptr());
                            sb_g = core::arch::aarch64::vld1q_f32(ng_a.as_ptr());
                            sb_b = core::arch::aarch64::vld1q_f32(nb_a.as_ptr());
                            s_refl = core::arch::aarch64::vld1q_f32(rf_a.as_ptr());
                        }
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
                let exp_r_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(rad_r, exp_s);
                let exp_g_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(rad_g, exp_s);
                let exp_b_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vmulq_f32(rad_b, exp_s);
                let (rgba_4, luma_4): ([[u8; 4]; 4], [u8; 4]) =
                    Vec3::aces_rgba8_luma_4x_neon(exp_r_v, exp_g_v, exp_b_v);
                c_dst
                    .as_mut_ptr()
                    .copy_from_nonoverlapping(rgba_4.as_ptr().cast::<u8>(), 16);
                l_dst
                    .as_mut_ptr()
                    .copy_from_nonoverlapping(luma_4.as_ptr(), 4);
                if let Some((b_lane, b_cell)) = bloom_slot {
                    let mut er_a: [f32; 4] = [0.0; 4];
                    let mut eg_a: [f32; 4] = [0.0; 4];
                    let mut eb_a: [f32; 4] = [0.0; 4];
                    core::arch::aarch64::vst1q_f32(er_a.as_mut_ptr(), exp_r_v);
                    core::arch::aarch64::vst1q_f32(eg_a.as_mut_ptr(), exp_g_v);
                    core::arch::aarch64::vst1q_f32(eb_a.as_mut_ptr(), exp_b_v);
                    let er: f32 = (er_a[b_lane] - 1.05).max(0.0);
                    let eg: f32 = (eg_a[b_lane] - 1.05).max(0.0);
                    let eb: f32 = (eb_a[b_lane] - 1.05).max(0.0);
                    *b_cell = [er, eg, eb, 0.0];
                    let rg_pos: bool = er > 0.0 || eg > 0.0;
                    return rg_pos || eb > 0.0;
                }
                false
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
                    let (wall_tan_x, wall_tan_z): (f32, f32) = Self::facade_wall_tangent(sn);
                    let cam_u: f32 = frame_context.camera_position.get_x().mul_add(
                        wall_tan_x,
                        frame_context.camera_position.get_z() * wall_tan_z,
                    );
                    let ray_u: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(
                            rx,
                            core::arch::x86_64::_mm_set1_ps(wall_tan_x),
                        ),
                        core::arch::x86_64::_mm_mul_ps(
                            rz,
                            core::arch::x86_64::_mm_set1_ps(wall_tan_z),
                        ),
                    );
                    let u_coord_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_set1_ps(cam_u),
                        core::arch::x86_64::_mm_mul_ps(ray_u, d_v),
                    );
                    let mut u_a: [f32; 4] = [0.0; 4];
                    let mut y_a: [f32; 4] = [0.0; 4];
                    let mut d_a: [f32; 4] = [0.0; 4];
                    core::arch::x86_64::_mm_storeu_ps(u_a.as_mut_ptr(), u_coord_v);
                    core::arch::x86_64::_mm_storeu_ps(y_a.as_mut_ptr(), wpy);
                    core::arch::x86_64::_mm_storeu_ps(d_a.as_mut_ptr(), d_v);
                    let mut nr_a: [f32; 4] = [0.0; 4];
                    let mut ng_a: [f32; 4] = [0.0; 4];
                    let mut nb_a: [f32; 4] = [0.0; 4];
                    let mut er_a: [f32; 4] = [0.0; 4];
                    let mut eg_a: [f32; 4] = [0.0; 4];
                    let mut eb_a: [f32; 4] = [0.0; 4];
                    let mut rf_a: [f32; 4] = [0.0; 4];
                    for lane in 0..4usize {
                        let (sb, em, rf): (Vec3, Vec3, f32) = Self::eval_facade_detail(
                            (u_a[lane], y_a[lane], d_a[lane], frame_context.inv_height),
                            (tri.mat_base, tri.mat_emissive, tri.mat_refl),
                        );
                        nr_a[lane] = sb.get_x();
                        ng_a[lane] = sb.get_y();
                        nb_a[lane] = sb.get_z();
                        er_a[lane] = em.get_x();
                        eg_a[lane] = em.get_y();
                        eb_a[lane] = em.get_z();
                        rf_a[lane] = rf;
                    }
                    sb_r = core::arch::x86_64::_mm_loadu_ps(nr_a.as_ptr());
                    sb_g = core::arch::x86_64::_mm_loadu_ps(ng_a.as_ptr());
                    sb_b = core::arch::x86_64::_mm_loadu_ps(nb_a.as_ptr());
                    em_r = core::arch::x86_64::_mm_loadu_ps(er_a.as_ptr());
                    em_g = core::arch::x86_64::_mm_loadu_ps(eg_a.as_ptr());
                    em_b = core::arch::x86_64::_mm_loadu_ps(eb_a.as_ptr());
                    s_refl = core::arch::x86_64::_mm_loadu_ps(rf_a.as_ptr());
                } else if DETAIL == 1 {
                    let m_r: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmplt_ps(
                        core::arch::x86_64::_mm_andnot_ps(abs_mask, wpy),
                        core::arch::x86_64::_mm_set1_ps(0.15),
                    );
                    let m_mask: i32 = core::arch::x86_64::_mm_movemask_ps(m_r);
                    if m_mask != 0 {
                        let wpx_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_set1_ps(frame_context.camera_position.get_x()),
                            core::arch::x86_64::_mm_mul_ps(rx, d_v),
                        );
                        let wpz_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_set1_ps(frame_context.camera_position.get_z()),
                            core::arch::x86_64::_mm_mul_ps(rz, d_v),
                        );
                        let mut x_a: [f32; 4] = [0.0; 4];
                        let mut z_a: [f32; 4] = [0.0; 4];
                        let mut d_a: [f32; 4] = [0.0; 4];
                        let mut rx_a: [f32; 4] = [0.0; 4];
                        let mut ry_a: [f32; 4] = [0.0; 4];
                        let mut rz_a: [f32; 4] = [0.0; 4];
                        let mut ft_a: [f32; 4] = [0.0; 4];
                        core::arch::x86_64::_mm_storeu_ps(x_a.as_mut_ptr(), wpx_v);
                        core::arch::x86_64::_mm_storeu_ps(z_a.as_mut_ptr(), wpz_v);
                        core::arch::x86_64::_mm_storeu_ps(d_a.as_mut_ptr(), d_v);
                        core::arch::x86_64::_mm_storeu_ps(rx_a.as_mut_ptr(), rx);
                        core::arch::x86_64::_mm_storeu_ps(ry_a.as_mut_ptr(), ry);
                        core::arch::x86_64::_mm_storeu_ps(rz_a.as_mut_ptr(), rz);
                        core::arch::x86_64::_mm_storeu_ps(ft_a.as_mut_ptr(), fresnel_t);
                        let mut nr_a: [f32; 4] = [tri.mat_base.get_x(); 4];
                        let mut ng_a: [f32; 4] = [tri.mat_base.get_y(); 4];
                        let mut nb_a: [f32; 4] = [tri.mat_base.get_z(); 4];
                        let mut rf_a: [f32; 4] = [tri.mat_refl; 4];
                        for lane in 0..4usize {
                            if (m_mask & (1 << lane)) != 0 {
                                let (sb, rf): (Vec3, f32) = Self::eval_road_detail(
                                    (x_a[lane], z_a[lane], d_a[lane], frame_context.inv_height),
                                    (
                                        Vec3::new(-rx_a[lane], -ry_a[lane], -rz_a[lane]),
                                        ft_a[lane],
                                        tri.metallic,
                                        frame_context.world_time_secs,
                                    ),
                                    tri.mat_base,
                                );
                                nr_a[lane] = sb.get_x();
                                ng_a[lane] = sb.get_y();
                                nb_a[lane] = sb.get_z();
                                rf_a[lane] = rf;
                            }
                        }
                        sb_r = core::arch::x86_64::_mm_loadu_ps(nr_a.as_ptr());
                        sb_g = core::arch::x86_64::_mm_loadu_ps(ng_a.as_ptr());
                        sb_b = core::arch::x86_64::_mm_loadu_ps(nb_a.as_ptr());
                        s_refl = core::arch::x86_64::_mm_loadu_ps(rf_a.as_ptr());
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
                    let (wall_tan_x, wall_tan_z): (f32, f32) = Self::facade_wall_tangent(sn);
                    let cam_u: f32 = frame_context.camera_position.get_x().mul_add(
                        wall_tan_x,
                        frame_context.camera_position.get_z() * wall_tan_z,
                    );
                    let ray_u: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(
                            rx,
                            core::arch::wasm32::f32x4_splat(wall_tan_x),
                        ),
                        core::arch::wasm32::f32x4_mul(
                            rz,
                            core::arch::wasm32::f32x4_splat(wall_tan_z),
                        ),
                    );
                    let u_coord_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_splat(cam_u),
                        core::arch::wasm32::f32x4_mul(ray_u, d_v),
                    );
                    let mut u_a: [f32; 4] = [0.0; 4];
                    let mut y_a: [f32; 4] = [0.0; 4];
                    let mut d_a: [f32; 4] = [0.0; 4];
                    core::arch::wasm32::v128_store(u_a.as_mut_ptr().cast(), u_coord_v);
                    core::arch::wasm32::v128_store(y_a.as_mut_ptr().cast(), wpy);
                    core::arch::wasm32::v128_store(d_a.as_mut_ptr().cast(), d_v);
                    let mut nr_a: [f32; 4] = [0.0; 4];
                    let mut ng_a: [f32; 4] = [0.0; 4];
                    let mut nb_a: [f32; 4] = [0.0; 4];
                    let mut er_a: [f32; 4] = [0.0; 4];
                    let mut eg_a: [f32; 4] = [0.0; 4];
                    let mut eb_a: [f32; 4] = [0.0; 4];
                    let mut rf_a: [f32; 4] = [0.0; 4];
                    for lane in 0..4usize {
                        let (sb, em, rf): (Vec3, Vec3, f32) = Self::eval_facade_detail(
                            (u_a[lane], y_a[lane], d_a[lane], frame_context.inv_height),
                            (tri.mat_base, tri.mat_emissive, tri.mat_refl),
                        );
                        nr_a[lane] = sb.get_x();
                        ng_a[lane] = sb.get_y();
                        nb_a[lane] = sb.get_z();
                        er_a[lane] = em.get_x();
                        eg_a[lane] = em.get_y();
                        eb_a[lane] = em.get_z();
                        rf_a[lane] = rf;
                    }
                    sb_r = core::arch::wasm32::v128_load(nr_a.as_ptr().cast());
                    sb_g = core::arch::wasm32::v128_load(ng_a.as_ptr().cast());
                    sb_b = core::arch::wasm32::v128_load(nb_a.as_ptr().cast());
                    em_r = core::arch::wasm32::v128_load(er_a.as_ptr().cast());
                    em_g = core::arch::wasm32::v128_load(eg_a.as_ptr().cast());
                    em_b = core::arch::wasm32::v128_load(eb_a.as_ptr().cast());
                    s_refl = core::arch::wasm32::v128_load(rf_a.as_ptr().cast());
                } else if DETAIL == 1 {
                    let m_r: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_lt(
                        core::arch::wasm32::f32x4_abs(wpy),
                        core::arch::wasm32::f32x4_splat(0.15),
                    );
                    let m_mask: u32 = core::arch::wasm32::i32x4_bitmask(m_r) as u32;
                    if m_mask != 0 {
                        let wpx_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_splat(frame_context.camera_position.get_x()),
                            core::arch::wasm32::f32x4_mul(rx, d_v),
                        );
                        let wpz_v: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_splat(frame_context.camera_position.get_z()),
                            core::arch::wasm32::f32x4_mul(rz, d_v),
                        );
                        let mut x_a: [f32; 4] = [0.0; 4];
                        let mut z_a: [f32; 4] = [0.0; 4];
                        let mut d_a: [f32; 4] = [0.0; 4];
                        let mut rx_a: [f32; 4] = [0.0; 4];
                        let mut ry_a: [f32; 4] = [0.0; 4];
                        let mut rz_a: [f32; 4] = [0.0; 4];
                        let mut ft_a: [f32; 4] = [0.0; 4];
                        core::arch::wasm32::v128_store(x_a.as_mut_ptr().cast(), wpx_v);
                        core::arch::wasm32::v128_store(z_a.as_mut_ptr().cast(), wpz_v);
                        core::arch::wasm32::v128_store(d_a.as_mut_ptr().cast(), d_v);
                        core::arch::wasm32::v128_store(rx_a.as_mut_ptr().cast(), rx);
                        core::arch::wasm32::v128_store(ry_a.as_mut_ptr().cast(), ry);
                        core::arch::wasm32::v128_store(rz_a.as_mut_ptr().cast(), rz);
                        core::arch::wasm32::v128_store(ft_a.as_mut_ptr().cast(), fresnel_t);
                        let mut nr_a: [f32; 4] = [tri.mat_base.get_x(); 4];
                        let mut ng_a: [f32; 4] = [tri.mat_base.get_y(); 4];
                        let mut nb_a: [f32; 4] = [tri.mat_base.get_z(); 4];
                        let mut rf_a: [f32; 4] = [tri.mat_refl; 4];
                        for lane in 0..4usize {
                            if (m_mask & (1_u32 << lane)) != 0 {
                                let (sb, rf): (Vec3, f32) = Self::eval_road_detail(
                                    (x_a[lane], z_a[lane], d_a[lane], frame_context.inv_height),
                                    (
                                        Vec3::new(-rx_a[lane], -ry_a[lane], -rz_a[lane]),
                                        ft_a[lane],
                                        tri.metallic,
                                        frame_context.world_time_secs,
                                    ),
                                    tri.mat_base,
                                );
                                nr_a[lane] = sb.get_x();
                                ng_a[lane] = sb.get_y();
                                nb_a[lane] = sb.get_z();
                                rf_a[lane] = rf;
                            }
                        }
                        sb_r = core::arch::wasm32::v128_load(nr_a.as_ptr().cast());
                        sb_g = core::arch::wasm32::v128_load(ng_a.as_ptr().cast());
                        sb_b = core::arch::wasm32::v128_load(nb_a.as_ptr().cast());
                        s_refl = core::arch::wasm32::v128_load(rf_a.as_ptr().cast());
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
            let (wall_tan_x, wall_tan_z): (f32, f32) = Self::facade_wall_tangent(sn);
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
                if DETAIL == 2 {
                    let u_coord: f32 = wpx.mul_add(wall_tan_x, wpz * wall_tan_z);
                    let (nb, ne, nr): (Vec3, Vec3, f32) = Self::eval_facade_detail(
                        (u_coord, wpy, depth, frame_context.inv_height),
                        (surf_base, surf_emissive, surf_refl),
                    );
                    surf_base = nb;
                    surf_emissive = ne;
                    surf_refl = nr;
                } else if DETAIL == 1 && wpy.abs() < 0.15 {
                    let (nb, nr): (Vec3, f32) = Self::eval_road_detail(
                        (wpx, wpz, depth, frame_context.inv_height),
                        (
                            Vec3::new(vtx, vty, vtz),
                            fresnel_t,
                            tri.metallic,
                            frame_context.world_time_secs,
                        ),
                        surf_base,
                    );
                    surf_base = nb;
                    surf_refl = nr;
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
        #[cfg(not(target_arch = "aarch64"))]
        {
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
        let (px_start, count, start_raw_ray, ray_dx): (usize, usize, Vec3, Vec3) = span;
        if count == 0 {
            return false;
        }
        let cam: Vec3 = frame_context.camera_position;
        let last_off: usize = count.saturating_sub(1);
        let p0: Vec3 = cam.add(start_raw_ray.scale(run.depths[0]));
        let p1: Vec3 = cam.add(
            start_raw_ray
                .add(ray_dx.scale(last_off as f32))
                .scale(run.depths[last_off]),
        );
        let p0_ns_bay: bool =
            p0.get_z().abs() > 319.5 && p0.get_x() > -12.5 && p0.get_y().abs() < 0.15;
        let p1_ns_bay: bool =
            p1.get_z().abs() > 319.5 && p1.get_x() > -12.5 && p1.get_y().abs() < 0.15;
        if p0.get_x() <= 143.5 && p1.get_x() <= 143.5 && !p0_ns_bay && !p1_ns_bay {
            return Self::shade_run_32_loop::<1>(frame_context, tri, span, run, out);
        }
        let dx0: f32 = p0.get_x() - 64.0;
        let dz0: f32 = p0.get_z() - p0.get_z().clamp(-140.0, 140.0);
        let dx1: f32 = p1.get_x() - 64.0;
        let dz1: f32 = p1.get_z() - p1.get_z().clamp(-140.0, 140.0);
        let d0_sq: f32 = dx0 * dx0 + dz0 * dz0;
        let d1_sq: f32 = dx1 * dx1 + dz1 * dz1;
        let p0_in_bay: bool = (p0.get_x() > 144.2 && d0_sq > 78.5 * 78.5)
            || (p0.get_z().abs() > 320.5 && p0.get_x() > -11.5 && p0.get_y().abs() < 0.15);
        let p1_in_bay: bool = (p1.get_x() > 144.2 && d1_sq > 78.5 * 78.5)
            || (p1.get_z().abs() > 320.5 && p1.get_x() > -11.5 && p1.get_y().abs() < 0.15);
        if p0_in_bay && p1_in_bay {
            return Self::shade_run_ocean_32(frame_context, tri, span, run, out);
        }
        let mut any_bloom: bool = Self::shade_run_32_loop::<1>(frame_context, tri, span, run, out);
        let mut raw_ray: Vec3 = start_raw_ray;
        let sky_lut: &[[f32; 3]] = out.sky_lut;
        let aces_lut: &[u8] = out.aces_lut;
        for off in 0..count {
            let depth: f32 = run.depths[off];
            let world_p: Vec3 = cam.add(raw_ray.scale(depth));
            let wpx: f32 = world_p.get_x();
            let wpz: f32 = world_p.get_z();
            let in_east_bay: bool = if wpx > 144.0 {
                let dx_p: f32 = wpx - 64.0;
                let dz_p: f32 = wpz - wpz.clamp(-140.0, 140.0);
                dx_p * dx_p + dz_p * dz_p > 78.2 * 78.2
            } else {
                false
            };
            let in_ns_bay: bool = wpz.abs() > 320.0 && wpx > -12.0 && world_p.get_y().abs() < 0.15;
            if in_east_bay || in_ns_bay {
                let px: usize = px_start + off;
                let view_dir: Vec3 = raw_ray.normalize().scale(-1.0);
                let rt_refl: Vec3 = Vec3::new(run.refl_r[off], run.refl_g[off], run.refl_b[off]);
                let radiance: Vec3 = Self::eval_ocean_water_radiance(
                    frame_context,
                    sky_lut,
                    (world_p, view_dir, depth),
                    (run.shadow[off], rt_refl),
                );
                let exposed: Vec3 = radiance.scale(frame_context.exposure_scale);
                let rgba: [u8; 4] = Self::lut_aces3d_rgba8(aces_lut, exposed);
                let cidx: usize = px * 4;
                out.color[cidx..(cidx + 4)].copy_from_slice(&rgba);
                out.luma[px] =
                    (((rgba[0] as u32) * 77 + (rgba[1] as u32) * 150 + (rgba[2] as u32) * 29) >> 8)
                        as u8;
                if out.write_bloom && (px & 3) == 0 {
                    let bidx: usize = out.bloom_off + (px >> 2);
                    if bidx < out.bloom_band.len() {
                        let er: f32 = (exposed.get_x() - 1.15).max(0.0);
                        let eg: f32 = (exposed.get_y() - 1.15).max(0.0);
                        let eb: f32 = (exposed.get_z() - 1.15).max(0.0);
                        out.bloom_band[bidx] = [er, eg, eb, 0.0];
                        if er + eg + eb > 0.0 {
                            any_bloom = true;
                        }
                    }
                }
            }
            raw_ray = raw_ray.add(ray_dx);
        }
        any_bloom
    }

    /// Outlined zero-spill leaf kernel for animated photorealistic ocean water triangles (`DETAIL = 3`).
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
    fn shade_run_ocean_32(
        frame_context: &DeferredFrameContext,
        tri: &GShadeTri,
        span: (usize, usize, Vec3, Vec3),
        run: &RunScratch32,
        out: &mut RunRowOut<'_>,
    ) -> bool {
        let _: &GShadeTri = tri;
        let (px_start, count, start_raw_ray, ray_dx): (usize, usize, Vec3, Vec3) = span;
        let mut raw_ray: Vec3 = start_raw_ray;
        let mut any_bloom: bool = false;
        let sky_lut: &[[f32; 3]] = out.sky_lut;
        let aces_lut: &[u8] = out.aces_lut;
        for off in 0..count {
            let px: usize = px_start + off;
            let depth: f32 = run.depths[off];
            let world_p: Vec3 = frame_context.camera_position.add(raw_ray.scale(depth));
            let view_dir: Vec3 = raw_ray.normalize().scale(-1.0);
            let rt_refl: Vec3 = Vec3::new(run.refl_r[off], run.refl_g[off], run.refl_b[off]);
            let radiance: Vec3 = Self::eval_ocean_water_radiance(
                frame_context,
                sky_lut,
                (world_p, view_dir, depth),
                (run.shadow[off], rt_refl),
            );
            let exposed: Vec3 = radiance.scale(frame_context.exposure_scale);
            let rgba: [u8; 4] = Self::lut_aces3d_rgba8(aces_lut, exposed);
            let cidx: usize = px * 4;
            out.color[cidx..(cidx + 4)].copy_from_slice(&rgba);
            out.luma[px] =
                (((rgba[0] as u32) * 77 + (rgba[1] as u32) * 150 + (rgba[2] as u32) * 29) >> 8)
                    as u8;
            if out.write_bloom && (px & 3) == 0 {
                let bidx: usize = out.bloom_off + (px >> 2);
                if bidx < out.bloom_band.len() {
                    let er: f32 = (exposed.get_x() - 1.15).max(0.0);
                    let eg: f32 = (exposed.get_y() - 1.15).max(0.0);
                    let eb: f32 = (exposed.get_z() - 1.15).max(0.0);
                    out.bloom_band[bidx] = [er, eg, eb, 0.0];
                    if er + eg + eb > 0.0 {
                        any_bloom = true;
                    }
                }
            }
            raw_ray = raw_ray.add(ray_dx);
        }
        any_bloom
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

    /// Evaluates procedural PBR surface modulation for `MasonryBrick`, `StoneCobble`, `OrganicFoliage`, `VolumetricCloud`, and `RiverWater`.
    ///
    /// # Arguments
    ///
    /// - `SurfaceDetailMode` - Active procedural surface detail mode.
    /// - `(Vec3, Vec3, Vec3)` - `(world_pos, surface_normal, view_to_cam)`.
    /// - `(&DeferredFrameContext, f32)` - `(frame_context, linear_depth)`.
    /// - `(Vec3, Vec3, f32)` - `(base_albedo, emissive, reflectivity)`.
    ///
    /// # Returns
    ///
    /// - `(Vec3, Vec3, f32)` - Updated `(albedo, emissive, reflectivity)`.
    #[inline(always)]
    #[must_use]
    fn eval_eco_material_detail(
        mode: SurfaceDetailMode,
        geom: (Vec3, Vec3, Vec3),
        ctx: (&DeferredFrameContext, f32),
        surf: (Vec3, Vec3, f32),
    ) -> (Vec3, Vec3, f32) {
        let (world_p, norm, view_dir): (Vec3, Vec3, Vec3) = geom;
        let (frame_context, depth): (&DeferredFrameContext, f32) = ctx;
        let (base, emissive, refl): (Vec3, Vec3, f32) = surf;
        let px_size: f32 = (depth * frame_context.inv_height * 2.10).max(0.015);
        match mode {
            SurfaceDetailMode::MasonryBrick => {
                let (wt_x, wt_z): (f32, f32) = Self::facade_wall_tangent(norm);
                let is_vert: bool = norm.get_y().abs() < 0.65;
                let u_coord: f32 = if is_vert {
                    world_p.get_x() * wt_x + world_p.get_z() * wt_z
                } else {
                    world_p.get_x()
                };
                let v_coord: f32 = if is_vert {
                    world_p.get_y()
                } else {
                    world_p.get_z()
                };
                let mt: f32 = ((depth - 45.0) * (1.0 / 130.0)).clamp(0.0, 1.0);
                let m_fade: f32 = 1.0 - mt * mt * (3.0 - 2.0 * mt);
                let row: f32 = (v_coord * 6.0).floor();
                let bu: f32 = u_coord * 2.2 + 0.5 * (row * 0.5).fract();
                let mu: f32 = Self::box_pulse(bu, 0.0, 0.09, px_size * 2.2);
                let mv: f32 = Self::box_pulse(v_coord * 6.0, 0.0, 0.15, px_size * 6.0);
                let mortar: f32 = (mu + mv - mu * mv).clamp(0.0, 1.0) * m_fade;
                let bh: f32 = Self::sky_hash_2d(bu.floor() as i32, row as i32);
                let mut col: Vec3 = base
                    .scale(0.82 + 0.34 * bh)
                    .lerp(Vec3::new(0.26, 0.24, 0.21), mortar * 0.75);
                let mut out_em: Vec3 = emissive;
                let mut out_refl: f32 = refl * 0.5;
                if norm.get_y().abs() < 0.35 && world_p.get_y() > 2.4 && m_fade > 0.02 {
                    let wu: f32 = Self::box_pulse(u_coord * 0.38, 0.24, 0.76, px_size * 0.38);
                    let wv: f32 =
                        Self::box_pulse(world_p.get_y() * 0.31, 0.24, 0.80, px_size * 0.31);
                    let win_w: f32 = wu * wv * m_fade;
                    let wh: f32 = Self::sky_hash_2d(
                        (u_coord * 0.38).floor() as i32,
                        (world_p.get_y() * 0.31).floor() as i32,
                    );
                    let apt_em: Vec3 = if wh < 0.38 {
                        Vec3::new(0.86, 0.60, 0.30)
                    } else if wh < 0.52 {
                        Vec3::new(0.68, 0.72, 0.76)
                    } else {
                        Vec3::zero()
                    };
                    col = col.lerp(Vec3::new(0.08, 0.12, 0.18), win_w);
                    out_em = out_em.add(apt_em.scale(win_w * 0.65));
                    out_refl = out_refl + (0.45 - out_refl) * win_w;
                }
                (col, out_em, out_refl)
            }
            SurfaceDetailMode::StoneCobble => {
                let (wt_x, wt_z): (f32, f32) = Self::facade_wall_tangent(norm);
                let is_vert: bool = norm.get_y().abs() < 0.65;
                let u_coord: f32 = if is_vert {
                    world_p.get_x() * wt_x + world_p.get_z() * wt_z
                } else {
                    world_p.get_x()
                };
                let v_coord: f32 = if is_vert {
                    world_p.get_y()
                } else {
                    world_p.get_z()
                };
                let st: f32 = ((depth - 50.0) * (1.0 / 140.0)).clamp(0.0, 1.0);
                let s_fade: f32 = 1.0 - st * st * (3.0 - 2.0 * st);
                let row: f32 = (v_coord * 1.65).floor();
                let su: f32 = u_coord * 0.95 + 0.5 * (row * 0.5).fract();
                let ju: f32 = Self::box_pulse(su, 0.0, 0.06, px_size * 0.95);
                let jv: f32 = Self::box_pulse(v_coord * 1.65, 0.0, 0.08, px_size * 1.65);
                let joint: f32 = (ju + jv - ju * jv).clamp(0.0, 1.0) * s_fade;
                let sh: f32 = Self::sky_hash_2d(su.floor() as i32, row as i32);
                let sn: f32 = Self::sky_value_noise(u_coord * 3.6, v_coord * 3.6);
                let moss_h: f32 = ((1.35 - world_p.get_y()) * 0.8).clamp(0.0, 1.0);
                let moss_n: f32 = ((sn - 0.38) * (1.0 / 0.34)).clamp(0.0, 1.0);
                let moss: f32 = moss_h * moss_n * s_fade;
                let col: Vec3 = base
                    .scale((0.86 + 0.26 * sh + (sn - 0.5) * 0.14 * s_fade) * (1.0 - 0.36 * joint))
                    .lerp(Vec3::new(0.065, 0.105, 0.042), moss * 0.45);
                (col, emissive, refl * 0.4)
            }
            SurfaceDetailMode::OrganicFoliage => {
                let n1: f32 = Self::sky_value_noise(
                    world_p.get_x() * 2.2 + world_p.get_y() * 1.7,
                    world_p.get_z() * 2.2 - world_p.get_y() * 1.3,
                );
                let n2: f32 = Self::sky_value_noise(
                    world_p.get_x() * 6.8 - 2.1,
                    world_p.get_z() * 6.8 + world_p.get_y() * 4.5,
                );
                let crown_lift: f32 = (world_p.get_y() * (1.0 / 6.5)).clamp(0.0, 1.0) * 0.16;
                let col: Vec3 = base.scale(0.78 + 0.34 * (n1 * 0.62 + n2 * 0.38) + crown_lift);
                let sun_dir: Vec3 = frame_context.sun.get_direction();
                let back_dir: Vec3 = sun_dir.scale(-1.0).add(norm.scale(0.35)).normalize();
                let back_dot: f32 = view_dir.dot(back_dir).max(0.0);
                let sss_fol: f32 =
                    back_dot * back_dot * back_dot * (0.35 + 0.65 * sun_dir.get_y().max(0.0));
                let out_em: Vec3 =
                    emissive.add(col.mul(frame_context.sun.get_color()).scale(sss_fol * 0.24));
                (col, out_em, 0.04)
            }
            SurfaceDetailMode::VolumetricCloud => {
                let world_time: f32 = frame_context.world_time_secs;
                let cpx: f32 = world_p.get_x() * 0.085 - world_time * 0.018;
                let cpy: f32 = world_p.get_y() * 0.085;
                let cpz: f32 = world_p.get_z() * 0.085 + world_time * 0.010;
                let puff_primary: f32 = Self::sky_value_noise(cpx + cpy * 0.9, cpz - cpy * 0.7);
                let puff_detail: f32 = Self::sky_value_noise(
                    cpx * 2.35 + 4.2 - cpy * 1.4,
                    cpz * 2.35 - 3.1 + cpy * 1.1,
                );
                let puff: f32 = puff_primary * 0.62 + puff_detail * 0.38;
                let top_lit: f32 =
                    (norm.get_y() * 0.52 + 0.52 + (puff - 0.48) * 0.38).clamp(0.0, 1.0);
                let sun_dir: Vec3 = frame_context.sun.get_direction();
                let sun_col: Vec3 = frame_context.sun.get_color();
                let sun_fwd: f32 = view_dir.scale(-1.0).dot(sun_dir).clamp(0.0, 1.0);
                let silver: f32 = sun_fwd * sun_fwd * sun_fwd * sun_fwd;
                let sun_luma: f32 =
                    (sun_col.get_x() * 0.30 + sun_col.get_y() * 0.55 + sun_col.get_z() * 0.15)
                        .clamp(0.16, 1.45);
                let under_col: Vec3 = frame_context
                    .sun
                    .get_sky_zenith()
                    .scale(0.52)
                    .add(frame_context.sun.get_sky_horizon().scale(0.46))
                    .lerp(Vec3::new(0.44, 0.52, 0.66).scale(sun_luma), 0.48);
                let crown_col: Vec3 = Vec3::new(1.12, 1.10, 1.08)
                    .scale(sun_luma)
                    .add(sun_col.scale(0.22 + 0.42 * silver));
                let col: Vec3 = under_col.lerp(crown_col, top_lit);
                (col, col.scale(0.56), 0.0)
            }
            SurfaceDetailMode::RiverWater => {
                let world_time: f32 = frame_context.world_time_secs;
                let world_east: f32 = world_p.get_x();
                let world_north: f32 = world_p.get_z();
                let dist_river: f32 = river_channel_distance(world_east, world_north);
                let bed_ratio: f32 = ((dist_river - 3.2) * (1.0 / 7.4)).clamp(0.0, 1.0);
                let bed_elev: f32 = -2.20 * (1.0 - bed_ratio * bed_ratio * (3.0 - 2.0 * bed_ratio));
                let riv_depth: f32 = (world_p.get_y() - bed_elev).max(0.0);
                let depth_ratio: f32 = riv_depth / (riv_depth + 1.08);
                let wave_phase: f32 = Self::sky_value_noise(
                    world_east * 0.35 + world_time * 0.22,
                    world_north * 0.28 - world_time * 0.95,
                ) * 2.2;
                let caust_raw: f32 = Self::fast_sin_cos_3d(
                    world_east * 1.25 + world_north * 0.95 + wave_phase - world_time * 2.0,
                )
                .0;
                let caust: f32 = caust_raw * caust_raw * (1.0 - depth_ratio * 0.65);
                let base_water: Vec3 = Vec3::new(0.065, 0.310, 0.275)
                    .lerp(Vec3::new(0.010, 0.095, 0.135), depth_ratio)
                    .add(Vec3::new(0.042, 0.145, 0.130).scale(caust));
                let foam_ratio: f32 = ((0.32 - riv_depth) * (1.0 / 0.29)).clamp(0.0, 1.0);
                let foam: f32 = foam_ratio * foam_ratio * (3.0 - 2.0 * foam_ratio) * 0.55;
                let col: Vec3 = base_water.lerp(Vec3::new(0.84, 0.90, 0.94), foam);
                (col, emissive, 0.85 * (1.0 - foam * 0.7))
            }
            _ => (base, emissive, refl),
        }
    }

    /// Outlined leaf kernel for procedural masonry, stone, organic foliage, volumetric cloud, and river material triangles.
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
    fn shade_run_eco_material_32(
        frame_context: &DeferredFrameContext,
        tri: &GShadeTri,
        span: (usize, usize, Vec3, Vec3),
        run: &RunScratch32,
        out: &mut RunRowOut<'_>,
    ) -> bool {
        let (px_start, count, start_raw_ray, ray_dx): (usize, usize, Vec3, Vec3) = span;
        let mut raw_ray: Vec3 = start_raw_ray;
        let mut any_bloom: bool = false;
        let aces_lut: &[u8] = out.aces_lut;
        let sun_dir: Vec3 = frame_context.sun.get_direction();
        let sun_col: Vec3 = frame_context.sun.get_color();
        let sky_horizon: Vec3 = frame_context.sun.get_sky_horizon();
        let is_cloud: bool = tri.surface_detail == SurfaceDetailMode::VolumetricCloud;
        for off in 0..count {
            let px: usize = px_start + off;
            let depth: f32 = run.depths[off];
            let world_p: Vec3 = frame_context.camera_position.add(raw_ray.scale(depth));
            let view_to_cam: Vec3 = raw_ray.normalize().scale(-1.0);
            let (surf_base, surf_em, surf_refl): (Vec3, Vec3, f32) = Self::eval_eco_material_detail(
                tri.surface_detail,
                (world_p, tri.shade_n, view_to_cam),
                (frame_context, depth),
                (tri.mat_base, tri.mat_emissive, tri.mat_refl),
            );
            let ndv: f32 = tri.shade_n.dot(view_to_cam).clamp(0.02, 1.0);
            let om: f32 = 1.0 - ndv;
            let om2: f32 = om * om;
            let fresnel_t: f32 = om2 * om2 * om;
            let direct: Vec3 = if is_cloud {
                sun_col.scale((tri.n_dot_l * 0.45 + 0.25) * 0.42)
            } else {
                sun_col.scale(tri.n_dot_l * run.shadow[off] * tri.diffuse_scale)
            };
            let indirect: Vec3 = tri.ambient_sky.scale(0.44 * run.ao[off]).add(Vec3::new(
                run.gi_r[off],
                run.gi_g[off],
                run.gi_b[off],
            ));
            let mut radiance: Vec3 = surf_base.mul(direct.add(indirect)).add(surf_em);
            if !is_cloud && surf_refl > 0.25 && tri.do_refl {
                let refl: Vec3 = Vec3::new(run.refl_r[off], run.refl_g[off], run.refl_b[off]);
                let blend: f32 = (surf_refl * (0.18 + 0.82 * fresnel_t)).clamp(0.0, 0.78);
                radiance = radiance.lerp(refl, blend);
            }
            if frame_context.fog_on {
                let py_world: f32 = world_p.get_y();
                let height_atten: f32 = if py_world > 0.0 {
                    (1.0 / (1.0 + py_world * 0.045)).max(0.32)
                } else {
                    1.0
                };
                let fd: f32 = depth * frame_context.inv_fog_distance * height_atten;
                let fog_t: f32 = (fd / (1.0 + fd)).clamp(0.0, 0.85);
                let v_dot_l: f32 = view_to_cam.dot(sun_dir);
                let sa: f32 = (-v_dot_l).max(0.0);
                let sa2: f32 = sa * sa;
                let shaft: f32 = sa2 * sa2 * fog_t * (0.35 + 0.65 * run.shadow[off]);
                let fog_col: Vec3 = sky_horizon.add(sun_col.scale(shaft * 0.55));
                radiance = radiance.lerp(fog_col, fog_t);
            }
            if is_cloud {
                let edge_t: f32 = ((ndv - 0.08) * (1.0 / 0.66)).clamp(0.0, 1.0);
                let cloud_a: f32 = (edge_t * edge_t * (3.0 - 2.0 * edge_t) * 0.80).clamp(0.0, 0.84);
                let sky_bg: Vec3 =
                    Self::sample_sky_lut(out.sky_lut, raw_ray.normalize(), &frame_context.sun);
                radiance = sky_bg.lerp(radiance, cloud_a);
            }
            let exposed: Vec3 = radiance.scale(frame_context.exposure_scale);
            let rgba: [u8; 4] = Self::lut_aces3d_rgba8(aces_lut, exposed);
            let cidx: usize = px * 4;
            out.color[cidx..(cidx + 4)].copy_from_slice(&rgba);
            out.luma[px] =
                (((rgba[0] as u32) * 77 + (rgba[1] as u32) * 150 + (rgba[2] as u32) * 29) >> 8)
                    as u8;
            if out.write_bloom && (px & 3) == 0 {
                let bidx: usize = out.bloom_off + (px >> 2);
                if bidx < out.bloom_band.len() {
                    let er: f32 = (exposed.get_x() - 1.15).max(0.0);
                    let eg: f32 = (exposed.get_y() - 1.15).max(0.0);
                    let eb: f32 = (exposed.get_z() - 1.15).max(0.0);
                    out.bloom_band[bidx] = [er, eg, eb, 0.0];
                    if er + eg + eb > 0.0 {
                        any_bloom = true;
                    }
                }
            }
            raw_ray = raw_ray.add(ray_dx);
        }
        any_bloom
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
        #[cfg(target_arch = "aarch64")]
        {
            let max_px: usize = width_val.min(g_row.len()).min(d_row.len());
            // SAFETY: Every load at `px..px + 4` is guarded by `px + 4 <= max_px <= g_row.len(), d_row.len()`, and `run_len + 4 <= 32 == run.depths.len()`.
            unsafe {
                let tid_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vdupq_n_u32(tid);
                let eps_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(1.0e-6);
                let g_ptr: *const u32 = g_row.as_ptr();
                let d_ptr: *const f32 = d_row.as_ptr();
                let out_ptr: *mut f32 = run.depths.as_mut_ptr();
                while run_len < 32 {
                    let px: usize = px_start + run_len;
                    if px + 4 > max_px {
                        break;
                    }
                    let g_v: core::arch::aarch64::uint32x4_t =
                        core::arch::aarch64::vld1q_u32(g_ptr.add(px));
                    if core::arch::aarch64::vminvq_u32(core::arch::aarch64::vceqq_u32(g_v, tid_v))
                        == 0
                    {
                        break;
                    }
                    let d_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                        core::arch::aarch64::vld1q_f32(d_ptr.add(px)),
                        eps_v,
                    );
                    core::arch::aarch64::vst1q_f32(out_ptr.add(run_len), Self::neon_rcp_4x(d_v));
                    run_len += 4;
                }
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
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
        let detail_kind: u8 =
            if tri.surface_detail == SurfaceDetailMode::OceanWater && sn.get_y() > 0.90 {
                3
            } else if tri.surface_detail == SurfaceDetailMode::ArchitecturalFacade
                && sn.get_y().abs() < 0.25
                && tri.mat_emissive.length_sq() < 0.02
            {
                2
            } else if tri.surface_detail == SurfaceDetailMode::RoadSurface && sn.get_y() > 0.25 {
                1
            } else if matches!(
                tri.surface_detail,
                SurfaceDetailMode::MasonryBrick
                    | SurfaceDetailMode::StoneCobble
                    | SurfaceDetailMode::OrganicFoliage
                    | SurfaceDetailMode::VolumetricCloud
                    | SurfaceDetailMode::RiverWater
            ) {
                4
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
                4 => Self::shade_run_eco_material_32(
                    frame_context,
                    tri,
                    (px0, count, *raw_ray_ref, ray_dx),
                    run,
                    &mut out_row,
                ),
                3 => Self::shade_run_ocean_32(
                    frame_context,
                    tri,
                    (px0, count, *raw_ray_ref, ray_dx),
                    run,
                    &mut out_row,
                ),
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
                let write_bloom_row: bool =
                    frame_context.bloom_on && (py & 3) == 0 && border_width > 0;
                let mut row_bloom_hit: bool = false;
                let bloom_row_off: usize = if write_bloom_row {
                    (local_y / 4) * border_width
                } else {
                    0
                };
                let ndc_y: f32 = 1.0 - 2.0 * (((py as f32) + 0.5) * frame_context.inv_height);
                let row_base_dir: Vec3 = frame_context
                    .camera_forward
                    .add(frame_context.camera_up_scaled.scale(ndc_y));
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
                let mut raw_ray: Vec3 =
                    row_base_dir.add(frame_context.camera_right_scaled.scale(ndc_x0));
                let mut gx_cur: usize = 0;
                let mut sub_x: i32 = init_sub_x;
                let g_row: &[u32] = &g_tri_idx[row_off..(row_off + width_val)];
                let d_row: &[f32] = &depth_buf[row_off..(row_off + width_val)];
                let c_row: &mut [u8] =
                    &mut color_band[out_row_rgba..(out_row_rgba + width_val * 4)];
                let l_row: &mut [u8] = &mut luma_band[out_row_luma..(out_row_luma + width_val)];
                let mut px: usize = 0;
                while px < width_val {
                    let tid: u32 = g_row[px];
                    if tid == u32::MAX {
                        #[cfg(target_arch = "aarch64")]
                        if px + 4 <= width_val && inputs.sky_lut.len() >= SKY3D_LUT_W * SKY3D_LUT_H
                        {
                            let exp_scale: f32 = frame_context.exposure_scale;
                            let max_x: usize = SKY3D_LUT_W - 1;
                            let max_y: usize = SKY3D_LUT_H - 1;
                            let sky_ptr: *const [f32; 3] = inputs.sky_lut.as_ptr();
                            let g_ptr: *const u32 = g_row.as_ptr();
                            let c_ptr: *mut u8 = c_row.as_mut_ptr();
                            let l_ptr: *mut u8 = l_row.as_mut_ptr();
                            let mut sky_quads: usize = 0;
                            // SAFETY: `px + 4 <= width_val <= g_row.len(), l_row.len()`, `c_row.len() >= width_val * 4`, and `sky_lut.len() >= SKY3D_LUT_W * SKY3D_LUT_H`.
                            unsafe {
                                let lane_idx: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vld1q_f32(LANE_IDX_0123.as_ptr());
                                let zero_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(0.0);
                                let half_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(0.5);
                                let eps_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(1.0e-5);
                                let max_x_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(max_x as f32);
                                let max_y_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(max_y as f32);
                                let sun_x_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(sun_dir.get_x());
                                let sun_y_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(sun_dir.get_y());
                                let sun_cos2_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(0.94 * 0.94);
                                let step4_x: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(ray_dx.get_x() * 4.0);
                                let step4_y: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(ray_dx.get_y() * 4.0);
                                let step4_z: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(ray_dx.get_z() * 4.0);
                                let mut rx_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(raw_ray.get_x()),
                                        core::arch::aarch64::vdupq_n_f32(ray_dx.get_x()),
                                        lane_idx,
                                    );
                                let mut ry_raw_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(raw_ray.get_y()),
                                        core::arch::aarch64::vdupq_n_f32(ray_dx.get_y()),
                                        lane_idx,
                                    );
                                let mut rz_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vfmaq_f32(
                                        core::arch::aarch64::vdupq_n_f32(raw_ray.get_z()),
                                        core::arch::aarch64::vdupq_n_f32(ray_dx.get_z()),
                                        lane_idx,
                                    );
                                let one_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(1.0);
                                let exp_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(exp_scale);
                                let max_x_i: core::arch::aarch64::int32x4_t =
                                    core::arch::aarch64::vdupq_n_s32(max_x as i32);
                                let max_y_i: core::arch::aarch64::int32x4_t =
                                    core::arch::aarch64::vdupq_n_s32(max_y as i32);
                                while px + 4 <= width_val {
                                    let g_v: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vld1q_u32(g_ptr.add(px));
                                    if core::arch::aarch64::vminvq_u32(g_v) != u32::MAX {
                                        break;
                                    }
                                    let ry_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmaxq_f32(ry_raw_v, zero_v);
                                    let l1_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vaddq_f32(
                                                core::arch::aarch64::vaddq_f32(
                                                    core::arch::aarch64::vabsq_f32(rx_v),
                                                    ry_v,
                                                ),
                                                core::arch::aarch64::vabsq_f32(rz_v),
                                            ),
                                            eps_v,
                                        );
                                    let inv_l1_v: core::arch::aarch64::float32x4_t =
                                        Self::neon_rcp_4x(l1_v);
                                    let oct_px: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_f32(rx_v, inv_l1_v);
                                    let oct_pz: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmulq_f32(rz_v, inv_l1_v);
                                    let lu_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        half_v,
                                                        half_v,
                                                        core::arch::aarch64::vaddq_f32(
                                                            oct_px, oct_pz,
                                                        ),
                                                    ),
                                                    max_x_v,
                                                ),
                                                zero_v,
                                            ),
                                            max_x_v,
                                        );
                                    let lv_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vminq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmulq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        half_v,
                                                        half_v,
                                                        core::arch::aarch64::vsubq_f32(
                                                            oct_px, oct_pz,
                                                        ),
                                                    ),
                                                    max_y_v,
                                                ),
                                                zero_v,
                                            ),
                                            max_y_v,
                                        );
                                    let dot_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmaq_f32(
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vmulq_n_f32(
                                                    rz_v,
                                                    sun_dir.get_z(),
                                                ),
                                                ry_raw_v,
                                                sun_y_v,
                                            ),
                                            rx_v,
                                            sun_x_v,
                                        );
                                    let near_sun: bool =
                                        if core::arch::aarch64::vmaxvq_f32(dot_v) > 0.0 {
                                            let len_sq_v: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vmulq_f32(rz_v, rz_v),
                                                        ry_raw_v,
                                                        ry_raw_v,
                                                    ),
                                                    rx_v,
                                                    rx_v,
                                                );
                                            core::arch::aarch64::vmaxvq_f32(
                                                core::arch::aarch64::vfmsq_f32(
                                                    core::arch::aarch64::vmulq_f32(dot_v, dot_v),
                                                    len_sq_v,
                                                    sun_cos2_v,
                                                ),
                                            ) > 0.0
                                        } else {
                                            false
                                        };
                                    let ix0_v: core::arch::aarch64::int32x4_t =
                                        core::arch::aarch64::vminq_s32(
                                            core::arch::aarch64::vcvtq_s32_f32(lu_v),
                                            max_x_i,
                                        );
                                    let iy0_v: core::arch::aarch64::int32x4_t =
                                        core::arch::aarch64::vminq_s32(
                                            core::arch::aarch64::vcvtq_s32_f32(lv_v),
                                            max_y_i,
                                        );
                                    let ix_min: i32 = core::arch::aarch64::vminvq_s32(ix0_v);
                                    let iy_min: i32 = core::arch::aarch64::vminvq_s32(iy0_v);
                                    let same_cell: bool = !near_sun
                                        && ix_min == core::arch::aarch64::vmaxvq_s32(ix0_v)
                                        && iy_min == core::arch::aarch64::vmaxvq_s32(iy0_v);
                                    let (exp_r_v, exp_g_v, exp_b_v): (
                                        core::arch::aarch64::float32x4_t,
                                        core::arch::aarch64::float32x4_t,
                                        core::arch::aarch64::float32x4_t,
                                    ) = if same_cell {
                                        let x0: usize = ix_min as usize;
                                        let y0: usize = iy_min as usize;
                                        let x1: usize = (x0 + 1).min(max_x);
                                        let y1: usize = (y0 + 1).min(max_y);
                                        let r0: usize = y0 * SKY3D_LUT_W;
                                        let r1: usize = y1 * SKY3D_LUT_W;
                                        let c00: [f32; 3] = *sky_ptr.add(r0 + x0);
                                        let c10: [f32; 3] = *sky_ptr.add(r0 + x1);
                                        let c01: [f32; 3] = *sky_ptr.add(r1 + x0);
                                        let c11: [f32; 3] = *sky_ptr.add(r1 + x1);
                                        let tx_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vsubq_f32(
                                                lu_v,
                                                core::arch::aarch64::vdupq_n_f32(x0 as f32),
                                            );
                                        let ty_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vsubq_f32(
                                                lv_v,
                                                core::arch::aarch64::vdupq_n_f32(y0 as f32),
                                            );
                                        let om_tx: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vsubq_f32(one_v, tx_v);
                                        let om_ty: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vsubq_f32(one_v, ty_v);
                                        let w00: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(om_tx, om_ty);
                                        let w10: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(tx_v, om_ty);
                                        let w01: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(om_tx, ty_v);
                                        let w11: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(tx_v, ty_v);
                                        let cr_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vmulq_n_f32(
                                                            w11, c11[0],
                                                        ),
                                                        w01,
                                                        core::arch::aarch64::vdupq_n_f32(c01[0]),
                                                    ),
                                                    w10,
                                                    core::arch::aarch64::vdupq_n_f32(c10[0]),
                                                ),
                                                w00,
                                                core::arch::aarch64::vdupq_n_f32(c00[0]),
                                            );
                                        let cg_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vmulq_n_f32(
                                                            w11, c11[1],
                                                        ),
                                                        w01,
                                                        core::arch::aarch64::vdupq_n_f32(c01[1]),
                                                    ),
                                                    w10,
                                                    core::arch::aarch64::vdupq_n_f32(c10[1]),
                                                ),
                                                w00,
                                                core::arch::aarch64::vdupq_n_f32(c00[1]),
                                            );
                                        let cb_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vfmaq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vmulq_n_f32(
                                                            w11, c11[2],
                                                        ),
                                                        w01,
                                                        core::arch::aarch64::vdupq_n_f32(c01[2]),
                                                    ),
                                                    w10,
                                                    core::arch::aarch64::vdupq_n_f32(c10[2]),
                                                ),
                                                w00,
                                                core::arch::aarch64::vdupq_n_f32(c00[2]),
                                            );
                                        (
                                            core::arch::aarch64::vmulq_f32(cr_v, exp_v),
                                            core::arch::aarch64::vmulq_f32(cg_v, exp_v),
                                            core::arch::aarch64::vmulq_f32(cb_v, exp_v),
                                        )
                                    } else {
                                        let mut lu_a: [f32; 4] = [0.0; 4];
                                        let mut lv_a: [f32; 4] = [0.0; 4];
                                        core::arch::aarch64::vst1q_f32(lu_a.as_mut_ptr(), lu_v);
                                        core::arch::aarch64::vst1q_f32(lv_a.as_mut_ptr(), lv_v);
                                        let mut dot_a: [f32; 4] = [0.0; 4];
                                        let mut lsq_a: [f32; 4] = [1.0; 4];
                                        if near_sun {
                                            let len_sq_v: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vfmaq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        core::arch::aarch64::vmulq_f32(rz_v, rz_v),
                                                        ry_raw_v,
                                                        ry_raw_v,
                                                    ),
                                                    rx_v,
                                                    rx_v,
                                                );
                                            core::arch::aarch64::vst1q_f32(
                                                dot_a.as_mut_ptr(),
                                                dot_v,
                                            );
                                            core::arch::aarch64::vst1q_f32(
                                                lsq_a.as_mut_ptr(),
                                                len_sq_v,
                                            );
                                        }
                                        let mut exp_r4: [f32; 4] = [0.0; 4];
                                        let mut exp_g4: [f32; 4] = [0.0; 4];
                                        let mut exp_b4: [f32; 4] = [0.0; 4];
                                        for lane in 0..4usize {
                                            let x0: usize = (lu_a[lane] as usize).min(max_x);
                                            let y0: usize = (lv_a[lane] as usize).min(max_y);
                                            let x1: usize = (x0 + 1).min(max_x);
                                            let y1: usize = (y0 + 1).min(max_y);
                                            let tx: f32 = lu_a[lane] - (x0 as f32);
                                            let ty: f32 = lv_a[lane] - (y0 as f32);
                                            let om_tx: f32 = 1.0 - tx;
                                            let om_ty: f32 = 1.0 - ty;
                                            let w00: f32 = om_tx * om_ty;
                                            let w10: f32 = tx * om_ty;
                                            let w01: f32 = om_tx * ty;
                                            let w11: f32 = tx * ty;
                                            let r0: usize = y0 * SKY3D_LUT_W;
                                            let r1: usize = y1 * SKY3D_LUT_W;
                                            let c00: [f32; 3] = *sky_ptr.add(r0 + x0);
                                            let c10: [f32; 3] = *sky_ptr.add(r0 + x1);
                                            let c01: [f32; 3] = *sky_ptr.add(r1 + x0);
                                            let c11: [f32; 3] = *sky_ptr.add(r1 + x1);
                                            let mut cr: f32 = c00[0].mul_add(
                                                w00,
                                                c10[0].mul_add(
                                                    w10,
                                                    c01[0].mul_add(w01, c11[0] * w11),
                                                ),
                                            );
                                            let mut cg: f32 = c00[1].mul_add(
                                                w00,
                                                c10[1].mul_add(
                                                    w10,
                                                    c01[1].mul_add(w01, c11[1] * w11),
                                                ),
                                            );
                                            let mut cb: f32 = c00[2].mul_add(
                                                w00,
                                                c10[2].mul_add(
                                                    w10,
                                                    c01[2].mul_add(w01, c11[2] * w11),
                                                ),
                                            );
                                            if near_sun && dot_a[lane] > 0.0 {
                                                let sun_dot: f32 =
                                                    dot_a[lane] / lsq_a[lane].sqrt().max(1.0e-5);
                                                if sun_dot > 0.9945 {
                                                    let disk: f32 = ((sun_dot - 0.9945)
                                                        * (1.0 / 0.0055))
                                                        .clamp(0.0, 1.0);
                                                    let s_add: f32 =
                                                        disk * disk * (3.0 - 2.0 * disk) * 4.2
                                                            + 0.55;
                                                    cr += sun_col.get_x() * s_add;
                                                    cg += sun_col.get_y() * s_add;
                                                    cb += sun_col.get_z() * s_add;
                                                } else if sun_dot > 0.94 {
                                                    let halo: f32 = ((sun_dot - 0.94)
                                                        * (1.0 / 0.06))
                                                        .clamp(0.0, 1.0);
                                                    let h2: f32 = halo * halo;
                                                    let s_add: f32 = h2 * h2 * 0.65;
                                                    cr += sun_col.get_x() * s_add;
                                                    cg += sun_col.get_y() * s_add;
                                                    cb += sun_col.get_z() * s_add;
                                                }
                                            }
                                            exp_r4[lane] = cr * exp_scale;
                                            exp_g4[lane] = cg * exp_scale;
                                            exp_b4[lane] = cb * exp_scale;
                                        }
                                        (
                                            core::arch::aarch64::vld1q_f32(exp_r4.as_ptr()),
                                            core::arch::aarch64::vld1q_f32(exp_g4.as_ptr()),
                                            core::arch::aarch64::vld1q_f32(exp_b4.as_ptr()),
                                        )
                                    };
                                    let (rgba_4, luma_4): ([[u8; 4]; 4], [u8; 4]) =
                                        Vec3::aces_rgba8_luma_4x_neon(exp_r_v, exp_g_v, exp_b_v);
                                    c_ptr
                                        .add(px * 4)
                                        .copy_from_nonoverlapping(rgba_4.as_ptr().cast::<u8>(), 16);
                                    l_ptr.add(px).copy_from_nonoverlapping(luma_4.as_ptr(), 4);
                                    if write_bloom_row {
                                        let b_lane: usize = (4 - (px & 3)) & 3;
                                        let bidx: usize = bloom_row_off + ((px + b_lane) >> 2);
                                        if bidx < bloom_band.len() {
                                            let mut exp_r4: [f32; 4] = [0.0; 4];
                                            let mut exp_g4: [f32; 4] = [0.0; 4];
                                            let mut exp_b4: [f32; 4] = [0.0; 4];
                                            core::arch::aarch64::vst1q_f32(
                                                exp_r4.as_mut_ptr(),
                                                exp_r_v,
                                            );
                                            core::arch::aarch64::vst1q_f32(
                                                exp_g4.as_mut_ptr(),
                                                exp_g_v,
                                            );
                                            core::arch::aarch64::vst1q_f32(
                                                exp_b4.as_mut_ptr(),
                                                exp_b_v,
                                            );
                                            let er: f32 = (exp_r4[b_lane] - 1.15).max(0.0);
                                            let eg: f32 = (exp_g4[b_lane] - 1.15).max(0.0);
                                            let eb: f32 = (exp_b4[b_lane] - 1.15).max(0.0);
                                            bloom_band[bidx] = [er, eg, eb, 0.0];
                                            if er + eg + eb > 0.0 {
                                                bloom_emitted = true;
                                                row_bloom_hit = true;
                                            }
                                        }
                                    }
                                    rx_v = core::arch::aarch64::vaddq_f32(rx_v, step4_x);
                                    ry_raw_v = core::arch::aarch64::vaddq_f32(ry_raw_v, step4_y);
                                    rz_v = core::arch::aarch64::vaddq_f32(rz_v, step4_z);
                                    px += 4;
                                    sky_quads += 1;
                                }
                            }
                            if sky_quads > 0 {
                                let sky_px: usize = sky_quads * 4;
                                raw_ray = raw_ray.add(ray_dx.scale(sky_px as f32));
                                sub_x += (sky_px as i32) * 2;
                                while sub_x >= step2_i32 {
                                    sub_x -= step2_i32;
                                    gx_cur += 1;
                                }
                                continue;
                            }
                        }
                        #[cfg(not(target_arch = "aarch64"))]
                        if px + 4 <= width_val
                            && g_row[px + 1] == u32::MAX
                            && g_row[px + 2] == u32::MAX
                            && g_row[px + 3] == u32::MAX
                            && inputs.sky_lut.len() >= SKY3D_LUT_W * SKY3D_LUT_H
                        {
                            let mut exp_r4: [f32; 4] = [0.0; 4];
                            let mut exp_g4: [f32; 4] = [0.0; 4];
                            let mut exp_b4: [f32; 4] = [0.0; 4];
                            let exp_scale: f32 = frame_context.exposure_scale;
                            let mut cur_r: Vec3 = raw_ray;
                            for lane in 0..4usize {
                                let sky_hdr: Vec3 =
                                    Self::sample_sky_lut(inputs.sky_lut, cur_r, &frame_context.sun);
                                exp_r4[lane] = sky_hdr.get_x() * exp_scale;
                                exp_g4[lane] = sky_hdr.get_y() * exp_scale;
                                exp_b4[lane] = sky_hdr.get_z() * exp_scale;
                                cur_r = cur_r.add(ray_dx);
                            }
                            let (rgba_4, luma_4): ([[u8; 4]; 4], [u8; 4]) =
                                Vec3::aces_rgba8_luma_4x(exp_r4, exp_g4, exp_b4);
                            let cidx_sky: usize = px * 4;
                            c_row[cidx_sky..(cidx_sky + 4)].copy_from_slice(&rgba_4[0]);
                            c_row[(cidx_sky + 4)..(cidx_sky + 8)].copy_from_slice(&rgba_4[1]);
                            c_row[(cidx_sky + 8)..(cidx_sky + 12)].copy_from_slice(&rgba_4[2]);
                            c_row[(cidx_sky + 12)..(cidx_sky + 16)].copy_from_slice(&rgba_4[3]);
                            l_row[px..(px + 4)].copy_from_slice(&luma_4);
                            if write_bloom_row {
                                let b_lane: usize = (4 - (px & 3)) & 3;
                                let bidx: usize = bloom_row_off + ((px + b_lane) >> 2);
                                if bidx < bloom_band.len() {
                                    let er: f32 = (exp_r4[b_lane] - 1.15).max(0.0);
                                    let eg: f32 = (exp_g4[b_lane] - 1.15).max(0.0);
                                    let eb: f32 = (exp_b4[b_lane] - 1.15).max(0.0);
                                    bloom_band[bidx] = [er, eg, eb, 0.0];
                                    if er + eg + eb > 0.0 {
                                        bloom_emitted = true;
                                        row_bloom_hit = true;
                                    }
                                }
                            }
                            raw_ray = raw_ray.add(ray_dx.scale(4.0));
                            sub_x += 8;
                            while sub_x >= step2_i32 {
                                sub_x -= step2_i32;
                                gx_cur += 1;
                            }
                            px += 4;
                            continue;
                        }
                        let sky_hdr: Vec3 =
                            Self::sample_sky_lut(inputs.sky_lut, raw_ray, &frame_context.sun);
                        let exposed: Vec3 = sky_hdr.scale(frame_context.exposure_scale);
                        let rgba: [u8; 4] = Self::lut_aces3d_rgba8(inputs.aces_lut, exposed);
                        let luma: u8 = (((rgba[0] as u32) * 77
                            + (rgba[1] as u32) * 150
                            + (rgba[2] as u32) * 29)
                            >> 8) as u8;
                        if write_bloom_row && (px & 3) == 0 {
                            let bidx: usize = bloom_row_off + (px >> 2);
                            if bidx < bloom_band.len() {
                                let er: f32 = (exposed.get_x() - 1.15).max(0.0);
                                let eg: f32 = (exposed.get_y() - 1.15).max(0.0);
                                let eb: f32 = (exposed.get_z() - 1.15).max(0.0);
                                bloom_band[bidx] = [er, eg, eb, 0.0];
                                if er + eg + eb > 0.0 {
                                    bloom_emitted = true;
                                    row_bloom_hit = true;
                                }
                            }
                        }
                        let cidx_sky: usize = px * 4;
                        c_row[cidx_sky..(cidx_sky + 4)].copy_from_slice(&rgba);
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
                    if px + 4 <= width_val
                        && g_row[px + 1] == tid
                        && g_row[px + 2] == tid
                        && g_row[px + 3] == tid
                        && shaded_tris[tid as usize].smooth_idx == u32::MAX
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
                                    sky_lut: inputs.sky_lut,
                                    aces_lut: inputs.aces_lut,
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
                    let tri: &GShadeTri = &shaded_tris[tid as usize];
                    let depth: f32 = 1.0 / d_row[px].max(1e-6);
                    let world_p_px: Vec3 = frame_context.camera_position.add(raw_ray.scale(depth));
                    if tri.smooth_idx != u32::MAX
                        && let Some(smooth_tri) = inputs.smooth_tris.get(tri.smooth_idx as usize)
                    {
                        let probe_shadow_opt: Option<f32> = if rt_active
                            && smooth_tri.principled_material_id == u32::MAX
                            && inputs.vsm.is_none()
                        {
                            let (gx0, gx1, fx): (usize, usize, f32) = if sub_x <= 0 && gx_cur == 0 {
                                (0, gw_max.min(1), 0.0)
                            } else if gx_cur >= gw_max {
                                (gw_max, gw_max, 0.0)
                            } else {
                                (gx_cur, gx_cur + 1, fx_lut[(sub_x as usize).min(15)])
                            };
                            let sh_top: f32 = probe_r0.shadow[gx0]
                                + (probe_r0.shadow[gx1] - probe_r0.shadow[gx0]) * fx;
                            let sh_bot: f32 = probe_r1.shadow[gx0]
                                + (probe_r1.shadow[gx1] - probe_r1.shadow[gx0]) * fx;
                            Some((sh_top * wy0 + sh_bot * wy1).clamp(0.15, 1.0))
                        } else {
                            None
                        };
                        let smooth_rgba: [u8; 4] = Self::shade_pixel_principled_smooth(
                            frame_context,
                            inputs,
                            tri,
                            smooth_tri,
                            (px, py),
                            (world_p_px, raw_ray, depth, probe_shadow_opt),
                        );
                        c_row[cidx..(cidx + 4)].copy_from_slice(&smooth_rgba);
                        l_row[px] = (((smooth_rgba[0] as u32) * 77
                            + (smooth_rgba[1] as u32) * 150
                            + (smooth_rgba[2] as u32) * 29)
                            >> 8) as u8;
                        raw_ray = raw_ray.add(ray_dx);
                        sub_x += 2;
                        if sub_x >= step2_i32 {
                            sub_x -= step2_i32;
                            gx_cur += 1;
                        }
                        px += 1;
                        continue;
                    }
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
                                    Some((_, hit_n, hit_mat)) => Self::shade_surface_hit(
                                        hit_n,
                                        hit_mat,
                                        &frame_context.sun,
                                        gi_active,
                                    ),
                                    None => Self::sample_sky_lut(
                                        inputs.sky_lut,
                                        refl_dir,
                                        &frame_context.sun,
                                    ),
                                };
                            } else {
                                let refl_dir: Vec3 =
                                    raw_ray.normalize().reflect(tri.shade_n).normalize();
                                refl = Self::sample_sky_lut(
                                    inputs.sky_lut,
                                    refl_dir,
                                    &frame_context.sun,
                                );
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
                    match tri.surface_detail {
                        SurfaceDetailMode::ArchitecturalFacade
                            if tri.shade_n.get_y().abs() < 0.25
                                && surf_emissive.length_sq() < 0.02 =>
                        {
                            let (wall_tan_x, wall_tan_z): (f32, f32) =
                                Self::facade_wall_tangent(tri.shade_n);
                            let u_coord: f32 = world_p_px
                                .get_x()
                                .mul_add(wall_tan_x, world_p_px.get_z() * wall_tan_z);
                            let (nb, ne, nr): (Vec3, Vec3, f32) = Self::eval_facade_detail(
                                (u_coord, world_p_px.get_y(), depth, frame_context.inv_height),
                                (surf_base, surf_emissive, surf_refl),
                            );
                            surf_base = nb;
                            surf_emissive = ne;
                            surf_refl = nr;
                        }
                        SurfaceDetailMode::RoadSurface if tri.shade_n.get_y() > 0.25 => {
                            let (nb, nr): (Vec3, f32) = Self::eval_road_detail(
                                (
                                    world_p_px.get_x(),
                                    world_p_px.get_z(),
                                    depth,
                                    frame_context.inv_height,
                                ),
                                (
                                    view_to_cam,
                                    fresnel_t,
                                    tri.metallic,
                                    frame_context.world_time_secs,
                                ),
                                surf_base,
                            );
                            surf_base = nb;
                            surf_refl = nr;
                        }
                        SurfaceDetailMode::MasonryBrick
                        | SurfaceDetailMode::StoneCobble
                        | SurfaceDetailMode::OrganicFoliage
                        | SurfaceDetailMode::VolumetricCloud
                        | SurfaceDetailMode::RiverWater => {
                            let (nb, ne, nr): (Vec3, Vec3, f32) = Self::eval_eco_material_detail(
                                tri.surface_detail,
                                (world_p_px, tri.shade_n, view_to_cam),
                                (frame_context, depth),
                                (surf_base, surf_emissive, surf_refl),
                            );
                            surf_base = nb;
                            surf_emissive = ne;
                            surf_refl = nr;
                        }
                        _ => {}
                    }
                    let is_east_coastal_bay: bool = tri.surface_detail
                        == SurfaceDetailMode::RoadSurface
                        && tri.shade_n.get_y() > 0.92
                        && world_p_px.get_y().abs() < 0.15
                        && ((world_p_px.get_x() > 144.0 && {
                            let bay_spine_z: f32 = world_p_px.get_z().clamp(-140.0, 140.0);
                            let bay_dx: f32 = world_p_px.get_x() - 64.0;
                            let bay_dz: f32 = world_p_px.get_z() - bay_spine_z;
                            bay_dx * bay_dx + bay_dz * bay_dz > 78.2 * 78.2
                        }) || (world_p_px.get_z().abs() > 320.0 && world_p_px.get_x() > -12.0));
                    let radiance: Vec3 = if (tri.surface_detail == SurfaceDetailMode::OceanWater
                        && tri.shade_n.get_y() > 0.90)
                        || is_east_coastal_bay
                    {
                        Self::eval_ocean_water_radiance(
                            frame_context,
                            inputs.sky_lut,
                            (world_p_px, view_to_cam, depth),
                            (shadow, refl),
                        )
                    } else {
                        let kd_scale: f32 =
                            (tri.diffuse_scale * (1.0 - fresnel_t * 0.55)).max(0.08);
                        let direct: Vec3 = sun_col.scale(tri.n_dot_l * shadow * kd_scale);
                        let indirect: Vec3 = tri.ambient_sky.scale(0.44 * ao).add(gi_col);
                        let mut lit: Vec3 = surf_base
                            .mul(direct.add(indirect))
                            .add(spec_col)
                            .add(surf_emissive);
                        if tri.do_refl {
                            let refl_fresnel: f32 =
                                (0.18 + 0.82 * fresnel_t + tri.metallic * 0.25).clamp(0.18, 0.95);
                            let refl_blend: f32 = (surf_refl * refl_fresnel).clamp(0.0, 0.82);
                            lit = lit.lerp(refl, refl_blend);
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
                            lit = lit.lerp(fog_col, fog_t);
                        }
                        lit
                    };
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
                    let rgba: [u8; 4] = Self::lut_aces3d_rgba8(inputs.aces_lut, exposed);
                    c_row[cidx..(cidx + 4)].copy_from_slice(&rgba);
                    l_row[px] =
                        (((rgba[0] as u32) * 77 + (rgba[1] as u32) * 150 + (rgba[2] as u32) * 29)
                            >> 8) as u8;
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

    /// Evaluates bilinear bloom addend bytes for 4 horizontally contiguous pixels out-of-line so hot TAA loops keep tight register allocation.
    ///
    /// # Arguments
    ///
    /// - `&[[f32; 4]]` - Quarter-resolution blurred HDR bloom buffer.
    /// - `&[u8]` - Current bloom row tile-activity mask.
    /// - `(usize, usize, usize)` - Bloom row offsets and max column index `(bloom_r0, bloom_r1, bw_max)`.
    /// - `(usize, f32)` - Starting pixel X coordinate and vertical fractional weight `(base_x, ty)`.
    ///
    /// # Returns
    ///
    /// - `[u8; 16]` - Packed RGBA additive bloom bytes (`A = 0`) for 4 pixels.
    #[cfg(target_arch = "aarch64")]
    #[cold]
    #[inline(never)]
    #[must_use]
    fn sample_bloom_4px_u8(
        bloom: &[[f32; 4]],
        bloom_row_mask: &[u8],
        row_info: (usize, usize, usize),
        coords: (usize, f32),
    ) -> [u8; 16] {
        let (bloom_r0, bloom_r1, bw_max): (usize, usize, usize) = row_info;
        let (base_x, ty): (usize, f32) = coords;
        let mut b_add: [u8; 16] = [0; 16];
        for lane in 0..4usize {
            let px_i: usize = base_x + lane;
            let bx0: usize = (px_i >> 2).min(bw_max);
            if bloom_row_mask[bx0] != 0 {
                let tx: f32 = ((px_i & 3) as f32) * 0.25;
                let bl: [f32; 3] = Self::sample_bloom_bilinear_row(
                    bloom,
                    (bloom_r0, bloom_r1, bw_max),
                    (bx0, tx, ty),
                );
                let boff: usize = lane * 4;
                b_add[boff] = (bl[0] * 78.0).clamp(0.0, 255.0) as u8;
                b_add[boff + 1] = (bl[1] * 78.0).clamp(0.0, 255.0) as u8;
                b_add[boff + 2] = (bl[2] * 78.0).clamp(0.0, 255.0) as u8;
            }
        }
        b_add
    }

    /// Applies subtle corner vignette darkening over one contiguous horizontal span `[x_start, x_end)` of an RGBA output row.
    ///
    /// # Arguments
    ///
    /// - `*mut u8` - Writable RGBA row base pointer (`>= x_end * 4` valid bytes).
    /// - `(usize, usize)` - Inclusive start and exclusive end pixel coordinates `(x_start, x_end)`.
    /// - `(f32, f32)` - Reciprocal width and squared vertical normalized coordinate `(inv_wf, v_sq)`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    unsafe fn apply_vignette_span(row_ptr: *mut u8, span: (usize, usize), geom: (f32, f32)) {
        let (mut vig_x, x_end): (usize, usize) = span;
        let (inv_wf, v_sq): (f32, f32) = geom;
        #[cfg(target_arch = "aarch64")]
        if vig_x + 4 <= x_end {
            // SAFETY: Caller guarantees `row_ptr` covers `x_end * 4` writable bytes and `vig_x + 4 <= x_end`.
            unsafe {
                let lane_off: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(LANE_IDX_0123.as_ptr());
                let half_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(0.5);
                let inv_wf_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(inv_wf);
                let v_sq_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(v_sq);
                let zero_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(0.0);
                let one_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
                let c_016: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(0.16);
                let c_044: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(0.44);
                let c_082: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(0.82);
                while vig_x + 4 <= x_end {
                    let x_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vdupq_n_f32((vig_x as f32) + 0.5),
                        lane_off,
                    );
                    let u_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmsq_f32(
                        core::arch::aarch64::vmulq_f32(x_v, inv_wf_v),
                        one_v,
                        half_v,
                    );
                    let r2_v: core::arch::aarch64::float32x4_t =
                        core::arch::aarch64::vfmaq_f32(v_sq_v, u_v, u_v);
                    let exc_v: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                        core::arch::aarch64::vsubq_f32(r2_v, c_016),
                        zero_v,
                    );
                    let vig_f: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_n_f32(
                        core::arch::aarch64::vmaxq_f32(
                            core::arch::aarch64::vfmsq_f32(one_v, exc_v, c_044),
                            c_082,
                        ),
                        256.0,
                    );
                    let q4: core::arch::aarch64::uint16x4_t =
                        core::arch::aarch64::vmovn_u32(core::arch::aarch64::vcvtq_u32_f32(vig_f));
                    let q0: core::arch::aarch64::uint16x4_t = core::arch::aarch64::vset_lane_u16::<3>(
                        256,
                        core::arch::aarch64::vdup_lane_u16::<0>(q4),
                    );
                    let q1: core::arch::aarch64::uint16x4_t = core::arch::aarch64::vset_lane_u16::<3>(
                        256,
                        core::arch::aarch64::vdup_lane_u16::<1>(q4),
                    );
                    let q2: core::arch::aarch64::uint16x4_t = core::arch::aarch64::vset_lane_u16::<3>(
                        256,
                        core::arch::aarch64::vdup_lane_u16::<2>(q4),
                    );
                    let q3: core::arch::aarch64::uint16x4_t = core::arch::aarch64::vset_lane_u16::<3>(
                        256,
                        core::arch::aarch64::vdup_lane_u16::<3>(q4),
                    );
                    let p_ptr: *mut u8 = row_ptr.add(vig_x * 4);
                    let px_v: core::arch::aarch64::uint8x16_t =
                        core::arch::aarch64::vld1q_u8(p_ptr);
                    let lo_u16: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vmulq_u16(
                        core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_low_u8(px_v)),
                        core::arch::aarch64::vcombine_u16(q0, q1),
                    );
                    let hi_u16: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vmulq_u16(
                        core::arch::aarch64::vmovl_u8(core::arch::aarch64::vget_high_u8(px_v)),
                        core::arch::aarch64::vcombine_u16(q2, q3),
                    );
                    let out_v: core::arch::aarch64::uint8x16_t = core::arch::aarch64::vcombine_u8(
                        core::arch::aarch64::vshrn_n_u16::<8>(lo_u16),
                        core::arch::aarch64::vshrn_n_u16::<8>(hi_u16),
                    );
                    core::arch::aarch64::vst1q_u8(p_ptr, out_v);
                    vig_x += 4;
                }
            }
        }
        while vig_x < x_end {
            let u_norm: f32 = (((vig_x as f32) + 0.5) * inv_wf) - 0.5;
            let r2: f32 = u_norm * u_norm + v_sq;
            if r2 > 0.16 {
                let vig_q8: u32 = ((1.0 - (r2 - 0.16) * 0.44).clamp(0.82, 1.0) * 256.0) as u32;
                // SAFETY: Caller guarantees `row_ptr` covers `x_end * 4` writable bytes and `vig_x < x_end`.
                unsafe {
                    let p_ptr: *mut u8 = row_ptr.add(vig_x * 4);
                    *p_ptr = (((*p_ptr as u32) * vig_q8) >> 8) as u8;
                    *p_ptr.add(1) = (((*p_ptr.add(1) as u32) * vig_q8) >> 8) as u8;
                    *p_ptr.add(2) = (((*p_ptr.add(2) as u32) * vig_q8) >> 8) as u8;
                }
            }
            vig_x += 1;
        }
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

    /// Evaluates Geometry-Aware FXAA 3.11 + 8-step Morphological AA for a single interior edge pixel out-of-line so the main post-process scanline keeps zero register spills.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Full RGBA source buffer (`len >= width_val * height_val * 4`).
    /// - `(&[u8], &[u8], &[u8], &[u8])` - Full luma buffer and current/above/below row slices `(luma, luma_c, luma_u, luma_d)`.
    /// - `(usize, usize, usize, usize, usize)` - Geometry `(width_val, height_val, coord_x, coord_y, row)`.
    /// - `(i32, i32, i32, i32, i32, i32, bool)` - Center and cardinal lumas plus contrast and geometry-edge flag `(lc, ln, ls, le, lw, contrast, geom_edge)`.
    /// - `[i32; 3]` - Input pixel RGB channels.
    ///
    /// # Returns
    ///
    /// - `[i32; 3]` - Morphologically anti-aliased RGB channels.
    #[inline(never)]
    #[must_use]
    fn eval_mlaa_pixel(
        src: &[u8],
        lumas: (&[u8], &[u8], &[u8], &[u8]),
        geom: (usize, usize, usize, usize, usize),
        luma_stats: (i32, i32, i32, i32, i32, i32, bool),
        mut rgb: [i32; 3],
    ) -> [i32; 3] {
        let (luma, luma_c, luma_u, luma_d): (&[u8], &[u8], &[u8], &[u8]) = lumas;
        let (width_val, height_val, coord_x, coord_y, row): (usize, usize, usize, usize, usize) =
            geom;
        let (lc, ln, ls, le, lw, contrast, geom_edge): (i32, i32, i32, i32, i32, i32, bool) =
            luma_stats;
        // SAFETY: Caller invokes `eval_mlaa_pixel` strictly for interior pixels `1 <= coord_x < width_val - 1` and `1 <= coord_y < height_val - 1`.
        let (lnw, lne, lsw, lse): (i32, i32, i32, i32) = unsafe {
            let lu_p: *const u8 = luma_u.as_ptr();
            let ld_p: *const u8 = luma_d.as_ptr();
            (
                *lu_p.add(coord_x - 1) as i32,
                *lu_p.add(coord_x + 1) as i32,
                *ld_p.add(coord_x - 1) as i32,
                *ld_p.add(coord_x + 1) as i32,
            )
        };
        let edge_h: i32 =
            (lnw + lne - 2 * ln).abs() + 2 * (lw + le - 2 * lc).abs() + (lsw + lse - 2 * ls).abs();
        let edge_v: i32 =
            (lnw + lsw - 2 * lw).abs() + 2 * (ln + ls - 2 * lc).abs() + (lne + lse - 2 * le).abs();
        let is_horiz: bool = edge_h >= edge_v;
        let (l_neg, l_pos): (i32, i32) = if is_horiz { (ln, ls) } else { (lw, le) };
        let grad_neg: i32 = (l_neg - lc).abs();
        let grad_pos: i32 = (l_pos - lc).abs();
        let step_sign: i32 = if grad_neg >= grad_pos { -1 } else { 1 };
        let grad_steep: i32 = grad_neg.max(grad_pos);
        let l_other: i32 = if step_sign < 0 { l_neg } else { l_pos };
        let edge_avg_2: i32 = lc + l_other;
        let grad_thresh_2: i32 = (grad_steep >> 1).max(3);
        let mut dist_neg: i32 = MLAA_MAX_WALK_STEPS as i32;
        let mut end_neg_delta: i32 = 0;
        let mut dist_pos: i32 = MLAA_MAX_WALK_STEPS as i32;
        let mut end_pos_delta: i32 = 0;
        if is_horiz {
            let luma_perp: &[u8] = if step_sign < 0 { luma_u } else { luma_d };
            let (p_neg1, p_pos1): (i32, i32) = if step_sign < 0 {
                (lnw, lne)
            } else {
                (lsw, lse)
            };
            let d_neg1: i32 = lw + p_neg1 - edge_avg_2;
            let d_pos1: i32 = le + p_pos1 - edge_avg_2;
            let need_neg: bool = if d_neg1.abs() >= grad_thresh_2 {
                dist_neg = 1;
                end_neg_delta = d_neg1;
                false
            } else {
                true
            };
            let need_pos: bool = if d_pos1.abs() >= grad_thresh_2 {
                dist_pos = 1;
                end_pos_delta = d_pos1;
                false
            } else {
                true
            };
            if need_neg || need_pos {
                #[cfg(target_arch = "aarch64")]
                let neon_walk_done: bool = if MLAA_MAX_WALK_STEPS == 8
                    && coord_x >= 8
                    && coord_x + 8 < width_val
                {
                    // SAFETY: `coord_x >= 8` and `coord_x + 9 <= width_val`, so 8-byte loads `[coord_x-8..coord_x)` and `[coord_x+1..coord_x+9)` lie inside `luma_c` and `luma_perp`.
                    unsafe {
                        let lc_p: *const u8 = luma_c.as_ptr();
                        let lp_p: *const u8 = luma_perp.as_ptr();
                        let avg_v: core::arch::aarch64::int16x8_t =
                            core::arch::aarch64::vdupq_n_s16(edge_avg_2 as i16);
                        let thr_v: core::arch::aarch64::int16x8_t =
                            core::arch::aarch64::vdupq_n_s16(grad_thresh_2 as i16);
                        if need_neg {
                            let lc_neg: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vld1_u8(lc_p.add(coord_x - 8));
                            let lp_neg: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vld1_u8(lp_p.add(coord_x - 8));
                            let d_neg: core::arch::aarch64::int16x8_t =
                                core::arch::aarch64::vsubq_s16(
                                    core::arch::aarch64::vreinterpretq_s16_u16(
                                        core::arch::aarch64::vaddl_u8(lc_neg, lp_neg),
                                    ),
                                    avg_v,
                                );
                            let hit_neg_u64: u64 = core::arch::aarch64::vget_lane_u64::<0>(
                                core::arch::aarch64::vreinterpret_u64_u8(
                                    core::arch::aarch64::vmovn_u16(core::arch::aarch64::vcgeq_s16(
                                        core::arch::aarch64::vabsq_s16(d_neg),
                                        thr_v,
                                    )),
                                ),
                            );
                            if hit_neg_u64 != 0 {
                                let step0: usize = (hit_neg_u64.leading_zeros() >> 3) as usize;
                                let sx_u: usize = coord_x - 1 - step0;
                                dist_neg = (step0 + 1) as i32;
                                end_neg_delta = (*lc_p.add(sx_u) as i32) + (*lp_p.add(sx_u) as i32)
                                    - edge_avg_2;
                            }
                        }
                        if need_pos {
                            let lc_pos: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vld1_u8(lc_p.add(coord_x + 1));
                            let lp_pos: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vld1_u8(lp_p.add(coord_x + 1));
                            let d_pos: core::arch::aarch64::int16x8_t =
                                core::arch::aarch64::vsubq_s16(
                                    core::arch::aarch64::vreinterpretq_s16_u16(
                                        core::arch::aarch64::vaddl_u8(lc_pos, lp_pos),
                                    ),
                                    avg_v,
                                );
                            let hit_pos_u64: u64 = core::arch::aarch64::vget_lane_u64::<0>(
                                core::arch::aarch64::vreinterpret_u64_u8(
                                    core::arch::aarch64::vmovn_u16(core::arch::aarch64::vcgeq_s16(
                                        core::arch::aarch64::vabsq_s16(d_pos),
                                        thr_v,
                                    )),
                                ),
                            );
                            if hit_pos_u64 != 0 {
                                let lane: usize = (hit_pos_u64.trailing_zeros() >> 3) as usize;
                                let sx_u: usize = coord_x + 1 + lane;
                                dist_pos = (lane + 1) as i32;
                                end_pos_delta = (*lc_p.add(sx_u) as i32) + (*lp_p.add(sx_u) as i32)
                                    - edge_avg_2;
                            }
                        }
                    }
                    true
                } else {
                    false
                };
                #[cfg(not(target_arch = "aarch64"))]
                let neon_walk_done: bool = false;
                if !neon_walk_done {
                    if need_neg {
                        let max_neg: usize = coord_x.min(MLAA_MAX_WALK_STEPS);
                        let mut hit_neg: bool = false;
                        for step in 2..=max_neg {
                            let sx_u: usize = coord_x - step;
                            let delta: i32 =
                                (luma_c[sx_u] as i32) + (luma_perp[sx_u] as i32) - edge_avg_2;
                            if delta.abs() >= grad_thresh_2 {
                                dist_neg = step as i32;
                                end_neg_delta = delta;
                                hit_neg = true;
                                break;
                            }
                        }
                        if !hit_neg && max_neg < MLAA_MAX_WALK_STEPS {
                            dist_neg = (max_neg + 1) as i32;
                        }
                    }
                    if need_pos {
                        let max_pos: usize = (width_val - 1 - coord_x).min(MLAA_MAX_WALK_STEPS);
                        let mut hit_pos: bool = false;
                        for step in 2..=max_pos {
                            let sx_u: usize = coord_x + step;
                            let delta: i32 =
                                (luma_c[sx_u] as i32) + (luma_perp[sx_u] as i32) - edge_avg_2;
                            if delta.abs() >= grad_thresh_2 {
                                dist_pos = step as i32;
                                end_pos_delta = delta;
                                hit_pos = true;
                                break;
                            }
                        }
                        if !hit_pos && max_pos < MLAA_MAX_WALK_STEPS {
                            dist_pos = (max_pos + 1) as i32;
                        }
                    }
                }
            }
        } else {
            let (p_neg1, p_pos1): (i32, i32) = if step_sign < 0 {
                (lnw, lsw)
            } else {
                (lne, lse)
            };
            let d_neg1: i32 = ln + p_neg1 - edge_avg_2;
            let d_pos1: i32 = ls + p_pos1 - edge_avg_2;
            let need_neg: bool = if d_neg1.abs() >= grad_thresh_2 {
                dist_neg = 1;
                end_neg_delta = d_neg1;
                false
            } else {
                true
            };
            let need_pos: bool = if d_pos1.abs() >= grad_thresh_2 {
                dist_pos = 1;
                end_pos_delta = d_pos1;
                false
            } else {
                true
            };
            if need_neg || need_pos {
                let ox_u: usize = ((coord_x as isize) + (step_sign as isize)) as usize;
                let col_lo: usize = coord_x.min(ox_u);
                let lp: *const u8 = luma.as_ptr();
                // SAFETY: `col_lo + 2 <= width_val`, `max_neg <= coord_y`, `max_pos <= height_val - 1 - coord_y`, and `luma.len() >= width_val * height_val`.
                unsafe {
                    if need_neg {
                        let max_neg: usize = coord_y.min(MLAA_MAX_WALK_STEPS);
                        let mut cur_ptr: *const u8 = lp.add(row - width_val + col_lo);
                        let mut hit_neg: bool = false;
                        for step in 2..=max_neg {
                            cur_ptr = cur_ptr.sub(width_val);
                            let pair: u16 = cur_ptr.cast::<u16>().read_unaligned();
                            let delta: i32 =
                                ((pair & 0xFF) as i32) + ((pair >> 8) as i32) - edge_avg_2;
                            if delta.abs() >= grad_thresh_2 {
                                dist_neg = step as i32;
                                end_neg_delta = delta;
                                hit_neg = true;
                                break;
                            }
                        }
                        if !hit_neg && max_neg < MLAA_MAX_WALK_STEPS {
                            dist_neg = (max_neg + 1) as i32;
                        }
                    }
                    if need_pos {
                        let max_pos: usize = (height_val - 1 - coord_y).min(MLAA_MAX_WALK_STEPS);
                        let mut cur_ptr: *const u8 = lp.add(row + width_val + col_lo);
                        let mut hit_pos: bool = false;
                        for step in 2..=max_pos {
                            cur_ptr = cur_ptr.add(width_val);
                            let pair: u16 = cur_ptr.cast::<u16>().read_unaligned();
                            let delta: i32 =
                                ((pair & 0xFF) as i32) + ((pair >> 8) as i32) - edge_avg_2;
                            if delta.abs() >= grad_thresh_2 {
                                dist_pos = step as i32;
                                end_pos_delta = delta;
                                hit_pos = true;
                                break;
                            }
                        }
                        if !hit_pos && max_pos < MLAA_MAX_WALK_STEPS {
                            dist_pos = (max_pos + 1) as i32;
                        }
                    }
                }
            }
        }
        let center_lt_avg: bool = (lc * 2) < edge_avg_2;
        let (closer_dist, closer_delta): (i32, i32) = if dist_neg <= dist_pos {
            (dist_neg, end_neg_delta)
        } else {
            (dist_pos, end_pos_delta)
        };
        let good_span: bool = (closer_delta < 0) != center_lt_avg;
        let span_idx: usize = (dist_neg + dist_pos).clamp(1, 16) as usize;
        let inv_span: f32 = MLAA_INV_SPAN_16[span_idx];
        let morph_blend: f32 = if good_span {
            (0.5 - ((closer_dist as f32) - 0.5).max(0.0) * inv_span).clamp(0.0, 0.5)
        } else {
            0.0
        };
        let avg_8: i32 = (((ln + ls + le + lw) * 2 + lnw + lne + lsw + lse + 6) * 2731) >> 15;
        let inv_contrast: f32 = MLAA_RECIP_CONTRAST[contrast.clamp(1, 255) as usize];
        let subpix_raw: f32 = (((avg_8 - lc).abs() as f32) * inv_contrast).clamp(0.0, 1.0);
        let subpix_s: f32 = subpix_raw * subpix_raw * (3.0 - 2.0 * subpix_raw);
        let subpix_blend: f32 = subpix_s * subpix_s * if geom_edge { 0.52 } else { 0.32 };
        let final_blend: f32 = morph_blend.max(subpix_blend).clamp(0.0, 0.58);
        let blend_q8: i32 = (final_blend * 256.0).round() as i32;
        if blend_q8 > 0 {
            let n_sc: usize = if is_horiz {
                let ny: usize = ((coord_y as isize) + (step_sign as isize)) as usize;
                (ny * width_val + coord_x) * 4
            } else {
                let nx: usize = ((coord_x as isize) + (step_sign as isize)) as usize;
                (row + nx) * 4
            };
            let keep_q8: i32 = 256 - blend_q8;
            // SAFETY: `1 <= coord_x < width_val - 1`, `1 <= coord_y < height_val - 1`, `step_sign` is `-1` or `1`, so `n_sc + 4 <= src.len()`.
            unsafe {
                let sp: *const u8 = src.as_ptr().add(n_sc);
                rgb[0] = ((rgb[0] * keep_q8 + (*sp as i32) * blend_q8 + 128) >> 8).clamp(0, 255);
                rgb[1] =
                    ((rgb[1] * keep_q8 + (*sp.add(1) as i32) * blend_q8 + 128) >> 8).clamp(0, 255);
                rgb[2] =
                    ((rgb[2] * keep_q8 + (*sp.add(2) as i32) * blend_q8 + 128) >> 8).clamp(0, 255);
            }
        }
        rgb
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
        let (use_fxaa, use_taa, use_bloom): (bool, bool, bool) = flags;
        let has_taa: bool = use_taa && inputs.taa_history.len() == inputs.color_src.len();
        // SAFETY: Forwards caller's band pointer invariants directly to the const-specialized implementation.
        unsafe {
            if has_taa {
                Self::post_process_band_impl::<true>(dims, inputs, (use_fxaa, use_bloom), band);
            } else {
                Self::post_process_band_impl::<false>(dims, inputs, (use_fxaa, use_bloom), band);
            }
        }
    }

    /// Const-specialized post-process band kernel (`HAS_TAA`) keeping register pressure tight by eliminating inactive AA paths at compile time.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize, usize, usize)` - Dimensions `(w, h, bloom_w, bloom_h)`.
    /// - `&PostProcessInputs<'_>` - Read-only color, luma, G-Buffer IDs, bloom, bloom mask, and TAA history.
    /// - `(bool, bool)` - Flags `(use_fxaa, use_bloom)`.
    /// - `(usize, *mut u8, usize)` - `(y_start, writable band RGBA base pointer, band row count)`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(never))]
    unsafe fn post_process_band_impl<const HAS_TAA: bool>(
        dims: (usize, usize, usize, usize),
        inputs: &PostProcessInputs<'_>,
        flags: (bool, bool),
        band: (usize, *mut u8, usize),
    ) {
        let (width_val, height_val, border_width, bh): (usize, usize, usize, usize) = dims;
        let src: &[u8] = inputs.color_src;
        let luma: &[u8] = inputs.luma;
        let g_tri_idx: &[u32] = inputs.g_tri_idx;
        let bloom: &[[f32; 4]] = inputs.bloom;
        let bloom_active: &[u8] = inputs.bloom_tile_active;
        let history: &[u8] = inputs.taa_history;
        let (use_fxaa, use_bloom): (bool, bool) = flags;
        let (y_start, dst_ptr, band_rows): (usize, *mut u8, usize) = band;
        let row_bytes: usize = width_val * 4;
        let bloom_len: usize = border_width * bh;
        let has_bloom: bool = use_bloom
            && bloom_len > 0
            && bloom.len() >= bloom_len
            && bloom_active.len() >= bloom_len;
        let bw_max: usize = border_width.saturating_sub(1);
        let bh_max: usize = bh.saturating_sub(1);
        for local_y in 0..band_rows {
            let coord_y: usize = y_start + local_y;
            let src_off: usize = coord_y * row_bytes;
            let dst_off: usize = local_y * row_bytes;
            if !use_fxaa && !has_bloom && !HAS_TAA {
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
            #[cfg(target_arch = "aarch64")]
            let mut scalar_until: usize = 0;
            while coord_x < x_end {
                #[cfg(target_arch = "aarch64")]
                if !HAS_TAA && coord_x >= scalar_until && coord_x + 16 <= x_end {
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
                        // SAFETY: `coord_x >= 1` and `coord_x + 16 <= width_val - 1`, so 16-byte luma loads at `coord_x - 1..coord_x + 17` and 16-u32 `g_tri_idx` loads at `coord_x..coord_x + 16` stay strictly within row bounds.
                        let skip_n: usize = unsafe {
                            let c_w: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vld1q_u8(luma_c.as_ptr().add(coord_x - 1));
                            let c_m: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vld1q_u8(luma_c.as_ptr().add(coord_x));
                            let c_e: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vld1q_u8(luma_c.as_ptr().add(coord_x + 1));
                            let u_m: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vld1q_u8(luma_u.as_ptr().add(coord_x));
                            let d_m: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vld1q_u8(luma_d.as_ptr().add(coord_x));
                            let lmax: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vmaxq_u8(
                                    core::arch::aarch64::vmaxq_u8(
                                        core::arch::aarch64::vmaxq_u8(c_m, u_m),
                                        core::arch::aarch64::vmaxq_u8(d_m, c_e),
                                    ),
                                    c_w,
                                );
                            let lmin: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vminq_u8(
                                    core::arch::aarch64::vminq_u8(
                                        core::arch::aarch64::vminq_u8(c_m, u_m),
                                        core::arch::aarch64::vminq_u8(d_m, c_e),
                                    ),
                                    c_w,
                                );
                            let contrast_16: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vsubq_u8(lmax, lmin);
                            let max_c: u8 = core::arch::aarch64::vmaxvq_u8(contrast_16);
                            if max_c < 3 {
                                16
                            } else if max_c < 7 {
                                let tid0: u32 = g_tri_idx[row + coord_x];
                                let edge_diff: u32 = (g_tri_idx[row + coord_x - 1] ^ tid0)
                                    | (g_tri_idx[row + coord_x + 16] ^ tid0);
                                if edge_diff == 0 {
                                    let tid_v: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vdupq_n_u32(tid0);
                                    let gp_c: *const u32 = g_tri_idx.as_ptr().add(row + coord_x);
                                    let gp_u: *const u32 = g_tri_idx.as_ptr().add(row_up + coord_x);
                                    let gp_d: *const u32 = g_tri_idx.as_ptr().add(row_dn + coord_x);
                                    let mut acc: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vdupq_n_u32(0);
                                    for lane_off in [0usize, 4, 8, 12] {
                                        let dc_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_c.add(lane_off)),
                                                tid_v,
                                            );
                                        let du_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_u.add(lane_off)),
                                                tid_v,
                                            );
                                        let dd_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_d.add(lane_off)),
                                                tid_v,
                                            );
                                        acc = core::arch::aarch64::vorrq_u32(
                                            acc,
                                            core::arch::aarch64::vorrq_u32(
                                                dc_v,
                                                core::arch::aarch64::vorrq_u32(du_v, dd_v),
                                            ),
                                        );
                                    }
                                    if core::arch::aarch64::vmaxvq_u32(acc) == 0 {
                                        16
                                    } else if core::arch::aarch64::vmaxv_u8(
                                        core::arch::aarch64::vget_low_u8(contrast_16),
                                    ) < 3
                                    {
                                        8
                                    } else {
                                        0
                                    }
                                } else if core::arch::aarch64::vmaxv_u8(
                                    core::arch::aarch64::vget_low_u8(contrast_16),
                                ) < 3
                                {
                                    8
                                } else {
                                    0
                                }
                            } else if core::arch::aarch64::vmaxv_u8(
                                core::arch::aarch64::vget_low_u8(contrast_16),
                            ) < 3
                            {
                                8
                            } else {
                                0
                            }
                        };
                        if skip_n != 0 {
                            let sc_n: usize = (row + coord_x) * 4;
                            let dc_n: usize = dst_off + coord_x * 4;
                            // SAFETY: `skip_n <= 16` and `coord_x + skip_n <= x_end < width_val`, so `skip_n * 4` bytes stay strictly within this band row.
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
                #[cfg(target_arch = "aarch64")]
                if HAS_TAA && coord_x >= scalar_until && coord_x + 18 <= x_end {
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
                    // SAFETY: `coord_x >= 1` and `coord_x + 18 <= width_val - 1`, so 16-byte luma loads at `coord_x - 1..coord_x + 17`, 16-u32 `g_tri_idx` loads, and sliding 16-byte RGBA loads up to `coord_x + 15..coord_x + 19` stay strictly within row bounds.
                    let (adv_n, skip_scalar): (usize, usize) = unsafe {
                        let c_w: core::arch::aarch64::uint8x16_t =
                            core::arch::aarch64::vld1q_u8(luma_c.as_ptr().add(coord_x - 1));
                        let c_m: core::arch::aarch64::uint8x16_t =
                            core::arch::aarch64::vld1q_u8(luma_c.as_ptr().add(coord_x));
                        let c_e: core::arch::aarch64::uint8x16_t =
                            core::arch::aarch64::vld1q_u8(luma_c.as_ptr().add(coord_x + 1));
                        let u_m: core::arch::aarch64::uint8x16_t =
                            core::arch::aarch64::vld1q_u8(luma_u.as_ptr().add(coord_x));
                        let d_m: core::arch::aarch64::uint8x16_t =
                            core::arch::aarch64::vld1q_u8(luma_d.as_ptr().add(coord_x));
                        let lmax: core::arch::aarch64::uint8x16_t = core::arch::aarch64::vmaxq_u8(
                            core::arch::aarch64::vmaxq_u8(
                                core::arch::aarch64::vmaxq_u8(c_m, u_m),
                                core::arch::aarch64::vmaxq_u8(d_m, c_e),
                            ),
                            c_w,
                        );
                        let lmin: core::arch::aarch64::uint8x16_t = core::arch::aarch64::vminq_u8(
                            core::arch::aarch64::vminq_u8(
                                core::arch::aarch64::vminq_u8(c_m, u_m),
                                core::arch::aarch64::vminq_u8(d_m, c_e),
                            ),
                            c_w,
                        );
                        let contrast_16: core::arch::aarch64::uint8x16_t =
                            core::arch::aarch64::vsubq_u8(lmax, lmin);
                        let max_c: u8 = core::arch::aarch64::vmaxvq_u8(contrast_16);
                        let mut copied_flat: bool = false;
                        if max_c == 0 && no_bloom_16 {
                            let lc_u8: u8 = luma_c[coord_x];
                            if luma_u[coord_x - 1] == lc_u8
                                && luma_u[coord_x + 16] == lc_u8
                                && luma_d[coord_x - 1] == lc_u8
                                && luma_d[coord_x + 16] == lc_u8
                            {
                                let sc16: usize = (row + coord_x) * 4;
                                let dc16: usize = dst_off + coord_x * 4;
                                dst_ptr
                                    .add(dc16)
                                    .copy_from_nonoverlapping(src.as_ptr().add(sc16), 64);
                                copied_flat = true;
                            }
                        }
                        if copied_flat {
                            (16, 0)
                        } else {
                            let low8_c: core::arch::aarch64::uint8x8_t =
                                core::arch::aarch64::vget_low_u8(contrast_16);
                            let low8_max: u8 = core::arch::aarch64::vmaxv_u8(low8_c);
                            let ge7_lo4: u32 = core::arch::aarch64::vget_lane_u32::<0>(
                                core::arch::aarch64::vreinterpret_u32_u8(
                                    core::arch::aarch64::vcge_u8(
                                        low8_c,
                                        core::arch::aarch64::vdup_n_u8(7),
                                    ),
                                ),
                            );
                            let taa_n: usize = if max_c < 3 {
                                16
                            } else if max_c < 7 {
                                let tid0: u32 = g_tri_idx[row + coord_x];
                                let edge_diff: u32 = (g_tri_idx[row + coord_x - 1] ^ tid0)
                                    | (g_tri_idx[row + coord_x + 16] ^ tid0);
                                let gp_c: *const u32 = g_tri_idx.as_ptr().add(row + coord_x);
                                let gp_u: *const u32 = g_tri_idx.as_ptr().add(row_up + coord_x);
                                let gp_d: *const u32 = g_tri_idx.as_ptr().add(row_dn + coord_x);
                                let tid_v: core::arch::aarch64::uint32x4_t =
                                    core::arch::aarch64::vdupq_n_u32(tid0);
                                if edge_diff == 0 {
                                    let mut acc: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vdupq_n_u32(0);
                                    for lane_off in [0usize, 4, 8, 12] {
                                        let dc_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_c.add(lane_off)),
                                                tid_v,
                                            );
                                        let du_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_u.add(lane_off)),
                                                tid_v,
                                            );
                                        let dd_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_d.add(lane_off)),
                                                tid_v,
                                            );
                                        acc = core::arch::aarch64::vorrq_u32(
                                            acc,
                                            core::arch::aarch64::vorrq_u32(
                                                dc_v,
                                                core::arch::aarch64::vorrq_u32(du_v, dd_v),
                                            ),
                                        );
                                    }
                                    if core::arch::aarch64::vmaxvq_u32(acc) == 0 {
                                        16
                                    } else if low8_max < 3 {
                                        8
                                    } else {
                                        0
                                    }
                                } else if low8_max < 3 {
                                    8
                                } else {
                                    0
                                }
                            } else if low8_max < 3 {
                                8
                            } else if low8_max < 7 {
                                let tid0: u32 = g_tri_idx[row + coord_x];
                                let edge_diff8: u32 = (g_tri_idx[row + coord_x - 1] ^ tid0)
                                    | (g_tri_idx[row + coord_x + 8] ^ tid0);
                                if edge_diff8 == 0 {
                                    let tid_v: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vdupq_n_u32(tid0);
                                    let gp_c: *const u32 = g_tri_idx.as_ptr().add(row + coord_x);
                                    let gp_u: *const u32 = g_tri_idx.as_ptr().add(row_up + coord_x);
                                    let gp_d: *const u32 = g_tri_idx.as_ptr().add(row_dn + coord_x);
                                    let mut acc8: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vdupq_n_u32(0);
                                    for lane_off in [0usize, 4] {
                                        let dc_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_c.add(lane_off)),
                                                tid_v,
                                            );
                                        let du_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_u.add(lane_off)),
                                                tid_v,
                                            );
                                        let dd_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(gp_d.add(lane_off)),
                                                tid_v,
                                            );
                                        acc8 = core::arch::aarch64::vorrq_u32(
                                            acc8,
                                            core::arch::aarch64::vorrq_u32(
                                                dc_v,
                                                core::arch::aarch64::vorrq_u32(du_v, dd_v),
                                            ),
                                        );
                                    }
                                    if core::arch::aarch64::vmaxvq_u32(acc8) == 0 {
                                        8
                                    } else {
                                        0
                                    }
                                } else {
                                    0
                                }
                            } else if core::arch::aarch64::vget_lane_u32::<0>(
                                core::arch::aarch64::vreinterpret_u32_u8(
                                    core::arch::aarch64::vcge_u8(
                                        low8_c,
                                        core::arch::aarch64::vdup_n_u8(3),
                                    ),
                                ),
                            ) == 0
                            {
                                4
                            } else if ge7_lo4 == 0 {
                                let tid0: u32 = g_tri_idx[row + coord_x];
                                let edge_diff: u32 = (g_tri_idx[row + coord_x - 1] ^ tid0)
                                    | (g_tri_idx[row + coord_x + 4] ^ tid0);
                                if edge_diff == 0 {
                                    let tid_v: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vdupq_n_u32(tid0);
                                    let gp: *const u32 = g_tri_idx.as_ptr();
                                    let acc4: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vorrq_u32(
                                            core::arch::aarch64::veorq_u32(
                                                core::arch::aarch64::vld1q_u32(
                                                    gp.add(row + coord_x),
                                                ),
                                                tid_v,
                                            ),
                                            core::arch::aarch64::vorrq_u32(
                                                core::arch::aarch64::veorq_u32(
                                                    core::arch::aarch64::vld1q_u32(
                                                        gp.add(row_up + coord_x),
                                                    ),
                                                    tid_v,
                                                ),
                                                core::arch::aarch64::veorq_u32(
                                                    core::arch::aarch64::vld1q_u32(
                                                        gp.add(row_dn + coord_x),
                                                    ),
                                                    tid_v,
                                                ),
                                            ),
                                        );
                                    if core::arch::aarch64::vmaxvq_u32(acc4) == 0 {
                                        4
                                    } else {
                                        0
                                    }
                                } else {
                                    0
                                }
                            } else {
                                0
                            };
                            if taa_n > 0 {
                                let src_p: *const u8 = src.as_ptr();
                                let mut su_ptr: *const u8 = src_p.add((row_up + coord_x - 1) * 4);
                                let mut sc_ptr: *const u8 = src_p.add((row + coord_x - 1) * 4);
                                let mut sd_ptr: *const u8 = src_p.add((row_dn + coord_x - 1) * 4);
                                let mut hist_p: *const u8 =
                                    history.as_ptr().add((row + coord_x) * 4);
                                let mut out_p: *mut u8 = dst_ptr.add(dst_off + coord_x * 4);
                                let mut su_p: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(su_ptr);
                                let mut sc_p: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(sc_ptr);
                                let mut sd_p: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(sd_ptr);
                                if no_bloom_16 {
                                    let mut grp: usize = 0;
                                    while grp < taa_n {
                                        su_ptr = su_ptr.add(16);
                                        sc_ptr = sc_ptr.add(16);
                                        sd_ptr = sd_ptr.add(16);
                                        let su_n: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vld1q_u8(su_ptr);
                                        let sc_n: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vld1q_u8(sc_ptr);
                                        let sd_n: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vld1q_u8(sd_ptr);
                                        let su_m: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<4>(su_p, su_n);
                                        let su_b: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<8>(su_p, su_n);
                                        let sc_m: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<4>(sc_p, sc_n);
                                        let sc_b: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<8>(sc_p, sc_n);
                                        let sd_m: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<4>(sd_p, sd_n);
                                        let sd_b: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<8>(sd_p, sd_n);
                                        let min_u: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(su_p, su_m),
                                                su_b,
                                            );
                                        let max_u: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(su_p, su_m),
                                                su_b,
                                            );
                                        let min_c: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(sc_p, sc_m),
                                                sc_b,
                                            );
                                        let max_c_v: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(sc_p, sc_m),
                                                sc_b,
                                            );
                                        let min_d: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(sd_p, sd_m),
                                                sd_b,
                                            );
                                        let max_d: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(sd_p, sd_m),
                                                sd_b,
                                            );
                                        su_p = su_n;
                                        sc_p = sc_n;
                                        sd_p = sd_n;
                                        let box_min: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(min_u, min_c),
                                                min_d,
                                            );
                                        let box_max: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(max_u, max_c_v),
                                                max_d,
                                            );
                                        let hist_v: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vld1q_u8(hist_p);
                                        let hist_c: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vmaxq_u8(hist_v, box_min),
                                                box_max,
                                            );
                                        let half_mix: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vrhaddq_u8(sc_m, hist_c);
                                        let blended: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vrhaddq_u8(sc_m, half_mix);
                                        core::arch::aarch64::vst1q_u8(out_p, blended);
                                        hist_p = hist_p.add(16);
                                        out_p = out_p.add(16);
                                        grp += 4;
                                    }
                                } else {
                                    let mut grp: usize = 0;
                                    while grp < taa_n {
                                        let gx: usize = coord_x + grp;
                                        su_ptr = su_ptr.add(16);
                                        sc_ptr = sc_ptr.add(16);
                                        sd_ptr = sd_ptr.add(16);
                                        let su_n: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vld1q_u8(su_ptr);
                                        let sc_n: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vld1q_u8(sc_ptr);
                                        let sd_n: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vld1q_u8(sd_ptr);
                                        let su_m: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<4>(su_p, su_n);
                                        let su_b: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<8>(su_p, su_n);
                                        let sc_m: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<4>(sc_p, sc_n);
                                        let sc_b: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<8>(sc_p, sc_n);
                                        let sd_m: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<4>(sd_p, sd_n);
                                        let sd_b: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vextq_u8::<8>(sd_p, sd_n);
                                        let min_u: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(su_p, su_m),
                                                su_b,
                                            );
                                        let max_u: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(su_p, su_m),
                                                su_b,
                                            );
                                        let min_c: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(sc_p, sc_m),
                                                sc_b,
                                            );
                                        let max_c_v: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(sc_p, sc_m),
                                                sc_b,
                                            );
                                        let min_d: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(sd_p, sd_m),
                                                sd_b,
                                            );
                                        let max_d: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(sd_p, sd_m),
                                                sd_b,
                                            );
                                        su_p = su_n;
                                        sc_p = sc_n;
                                        sd_p = sd_n;
                                        let box_min: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(min_u, min_c),
                                                min_d,
                                            );
                                        let box_max: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(max_u, max_c_v),
                                                max_d,
                                            );
                                        let hist_v: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vld1q_u8(hist_p);
                                        let hist_c: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vmaxq_u8(hist_v, box_min),
                                                box_max,
                                            );
                                        let half_mix: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vrhaddq_u8(sc_m, hist_c);
                                        let mut blended: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vrhaddq_u8(sc_m, half_mix);
                                        let b0: usize = (gx >> 2).min(bw_max);
                                        let b1: usize = ((gx + 3) >> 2).min(bw_max);
                                        if (*bloom_row_mask.as_ptr().add(b0)
                                            | *bloom_row_mask.as_ptr().add(b1))
                                            != 0
                                        {
                                            let b_add: [u8; 16] = Self::sample_bloom_4px_u8(
                                                bloom,
                                                bloom_row_mask,
                                                (bloom_r0, bloom_r1, bw_max),
                                                (gx, ty),
                                            );
                                            blended = core::arch::aarch64::vqaddq_u8(
                                                blended,
                                                core::arch::aarch64::vld1q_u8(b_add.as_ptr()),
                                            );
                                        }
                                        core::arch::aarch64::vst1q_u8(out_p, blended);
                                        hist_p = hist_p.add(16);
                                        out_p = out_p.add(16);
                                        grp += 4;
                                    }
                                }
                                (taa_n, 0)
                            } else {
                                let skip_n: usize = if ge7_lo4 != 0 {
                                    ((ge7_lo4.trailing_zeros() >> 3) as usize) + 1
                                } else {
                                    4
                                };
                                (0, skip_n)
                            }
                        }
                    };
                    if adv_n != 0 {
                        coord_x += adv_n;
                        continue;
                    }
                    scalar_until = coord_x + skip_scalar;
                }
                #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
                if !HAS_TAA && coord_x + 16 <= x_end {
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
                if HAS_TAA && coord_x + 16 <= x_end {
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
                if !HAS_TAA && coord_x + 16 <= x_end {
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
                if HAS_TAA && coord_x + 16 <= x_end {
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
                #[cfg(target_arch = "x86_64")]
                if HAS_TAA && coord_x + 4 <= x_end {
                    let no_bloom_4: bool = !row_has_bloom
                        || (bloom_row_mask[(coord_x >> 2).min(bw_max)]
                            | bloom_row_mask[((coord_x + 3) >> 2).min(bw_max)])
                            == 0;
                    if no_bloom_4 {
                        // SAFETY: `coord_x >= 1` and `coord_x + 4 <= width_val - 1`, so 4-byte luma loads at `coord_x - 1..coord_x + 5` and 16-byte RGBA loads at `coord_x - 1..coord_x + 5` stay strictly within row bounds.
                        let handled_4: bool = unsafe {
                            let c_w: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_cvtsi32_si128(
                                    luma_c
                                        .as_ptr()
                                        .add(coord_x - 1)
                                        .cast::<i32>()
                                        .read_unaligned(),
                                );
                            let c_m: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_cvtsi32_si128(
                                    luma_c.as_ptr().add(coord_x).cast::<i32>().read_unaligned(),
                                );
                            let c_e: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_cvtsi32_si128(
                                    luma_c
                                        .as_ptr()
                                        .add(coord_x + 1)
                                        .cast::<i32>()
                                        .read_unaligned(),
                                );
                            let u_m: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_cvtsi32_si128(
                                    luma_u.as_ptr().add(coord_x).cast::<i32>().read_unaligned(),
                                );
                            let d_m: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_cvtsi32_si128(
                                    luma_d.as_ptr().add(coord_x).cast::<i32>().read_unaligned(),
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
                            let contrast_v: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_subs_epu8(lmax, lmin);
                            let zero_v: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_setzero_si128();
                            let lt3: core::arch::x86_64::__m128i =
                                core::arch::x86_64::_mm_cmpeq_epi8(
                                    core::arch::x86_64::_mm_subs_epu8(
                                        contrast_v,
                                        core::arch::x86_64::_mm_set1_epi8(2),
                                    ),
                                    zero_v,
                                );
                            let ge3_mask: u32 =
                                (!core::arch::x86_64::_mm_movemask_epi8(lt3) as u32) & 0xF;
                            let can_fast_4: bool = if ge3_mask == 0 {
                                true
                            } else {
                                let lt7: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_cmpeq_epi8(
                                        core::arch::x86_64::_mm_subs_epu8(
                                            contrast_v,
                                            core::arch::x86_64::_mm_set1_epi8(6),
                                        ),
                                        zero_v,
                                    );
                                let ge7_mask: u32 =
                                    (!core::arch::x86_64::_mm_movemask_epi8(lt7) as u32) & 0xF;
                                if ge7_mask == 0 {
                                    let tid0: u32 = g_tri_idx[row + coord_x];
                                    let diff_bits: u32 = (g_tri_idx[row + coord_x - 1] ^ tid0)
                                        | (g_tri_idx[row + coord_x + 1] ^ tid0)
                                        | (g_tri_idx[row + coord_x + 2] ^ tid0)
                                        | (g_tri_idx[row + coord_x + 3] ^ tid0)
                                        | (g_tri_idx[row + coord_x + 4] ^ tid0)
                                        | (g_tri_idx[row_up + coord_x] ^ tid0)
                                        | (g_tri_idx[row_up + coord_x + 1] ^ tid0)
                                        | (g_tri_idx[row_up + coord_x + 2] ^ tid0)
                                        | (g_tri_idx[row_up + coord_x + 3] ^ tid0)
                                        | (g_tri_idx[row_dn + coord_x] ^ tid0)
                                        | (g_tri_idx[row_dn + coord_x + 1] ^ tid0)
                                        | (g_tri_idx[row_dn + coord_x + 2] ^ tid0)
                                        | (g_tri_idx[row_dn + coord_x + 3] ^ tid0);
                                    diff_bits == 0
                                } else {
                                    false
                                }
                            };
                            if can_fast_4 {
                                let sc4: usize = (row + coord_x) * 4;
                                let dc4: usize = dst_off + coord_x * 4;
                                let su_a: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add((row_up + coord_x - 1) * 4).cast(),
                                    );
                                let su_m: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add((row_up + coord_x) * 4).cast(),
                                    );
                                let su_b: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add((row_up + coord_x + 1) * 4).cast(),
                                    );
                                let sc_a: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add((row + coord_x - 1) * 4).cast(),
                                    );
                                let sc_m: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add(sc4).cast(),
                                    );
                                let sc_b: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add((row + coord_x + 1) * 4).cast(),
                                    );
                                let sd_a: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add((row_dn + coord_x - 1) * 4).cast(),
                                    );
                                let sd_m: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add((row_dn + coord_x) * 4).cast(),
                                    );
                                let sd_b: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        src.as_ptr().add((row_dn + coord_x + 1) * 4).cast(),
                                    );
                                let min_u: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_min_epu8(
                                        core::arch::x86_64::_mm_min_epu8(su_a, su_m),
                                        su_b,
                                    );
                                let max_u: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_max_epu8(
                                        core::arch::x86_64::_mm_max_epu8(su_a, su_m),
                                        su_b,
                                    );
                                let min_c: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_min_epu8(
                                        core::arch::x86_64::_mm_min_epu8(sc_a, sc_m),
                                        sc_b,
                                    );
                                let max_c: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_max_epu8(
                                        core::arch::x86_64::_mm_max_epu8(sc_a, sc_m),
                                        sc_b,
                                    );
                                let min_d: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_min_epu8(
                                        core::arch::x86_64::_mm_min_epu8(sd_a, sd_m),
                                        sd_b,
                                    );
                                let max_d: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_max_epu8(
                                        core::arch::x86_64::_mm_max_epu8(sd_a, sd_m),
                                        sd_b,
                                    );
                                let box_min: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_min_epu8(
                                        core::arch::x86_64::_mm_min_epu8(min_u, min_c),
                                        min_d,
                                    );
                                let box_max: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_max_epu8(
                                        core::arch::x86_64::_mm_max_epu8(max_u, max_c),
                                        max_d,
                                    );
                                let hist_v: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        history.as_ptr().add(sc4).cast(),
                                    );
                                let hist_c: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_min_epu8(
                                        core::arch::x86_64::_mm_max_epu8(hist_v, box_min),
                                        box_max,
                                    );
                                let half_mix: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_avg_epu8(sc_m, hist_c);
                                let blended: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_avg_epu8(sc_m, half_mix);
                                core::arch::x86_64::_mm_storeu_si128(
                                    dst_ptr.add(dc4).cast(),
                                    blended,
                                );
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
                if !HAS_TAA && coord_x >= scalar_until && coord_x + 6 <= x_end {
                    let no_bloom_4: bool = !row_has_bloom
                        || (bloom_row_mask[(coord_x >> 2).min(bw_max)]
                            | bloom_row_mask[((coord_x + 3) >> 2).min(bw_max)])
                            == 0;
                    // SAFETY: `coord_x >= 1` and `coord_x + 6 <= width_val - 1`, so 8-byte luma loads at `coord_x - 1` and 16-byte RGBA loads at `coord_x - 1` and `coord_x + 1` stay strictly within row bounds.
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
                            core::arch::aarch64::vreinterpret_u32_u8(core::arch::aarch64::vcge_u8(
                                contrast_v,
                                core::arch::aarch64::vdup_n_u8(3),
                            )),
                        );
                        let can_fast_4: bool = if ge3_mask == 0 {
                            true
                        } else {
                            let ge7_mask: u32 = core::arch::aarch64::vget_lane_u32::<0>(
                                core::arch::aarch64::vreinterpret_u32_u8(
                                    core::arch::aarch64::vcge_u8(
                                        contrast_v,
                                        core::arch::aarch64::vdup_n_u8(7),
                                    ),
                                ),
                            );
                            if ge7_mask == 0 {
                                let tid0: u32 = g_tri_idx[row + coord_x];
                                let diff_bits: u32 = (g_tri_idx[row + coord_x - 1] ^ tid0)
                                    | (g_tri_idx[row + coord_x + 1] ^ tid0)
                                    | (g_tri_idx[row + coord_x + 2] ^ tid0)
                                    | (g_tri_idx[row + coord_x + 3] ^ tid0)
                                    | (g_tri_idx[row + coord_x + 4] ^ tid0)
                                    | (g_tri_idx[row_up + coord_x] ^ tid0)
                                    | (g_tri_idx[row_up + coord_x + 1] ^ tid0)
                                    | (g_tri_idx[row_up + coord_x + 2] ^ tid0)
                                    | (g_tri_idx[row_up + coord_x + 3] ^ tid0)
                                    | (g_tri_idx[row_dn + coord_x] ^ tid0)
                                    | (g_tri_idx[row_dn + coord_x + 1] ^ tid0)
                                    | (g_tri_idx[row_dn + coord_x + 2] ^ tid0)
                                    | (g_tri_idx[row_dn + coord_x + 3] ^ tid0);
                                diff_bits == 0
                            } else {
                                false
                            }
                        };
                        if can_fast_4 {
                            let sc4: usize = (row + coord_x) * 4;
                            let dc4: usize = dst_off + coord_x * 4;
                            let mut out_px: core::arch::aarch64::uint8x16_t = if !HAS_TAA {
                                core::arch::aarch64::vld1q_u8(src.as_ptr().add(sc4))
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
                                let half_mix: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vrhaddq_u8(sc_m, hist_c);
                                core::arch::aarch64::vrhaddq_u8(sc_m, half_mix)
                            };
                            if !no_bloom_4 {
                                let b_add: [u8; 16] = Self::sample_bloom_4px_u8(
                                    bloom,
                                    bloom_row_mask,
                                    (bloom_r0, bloom_r1, bw_max),
                                    (coord_x, ty),
                                );
                                let bloom_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(b_add.as_ptr());
                                out_px = core::arch::aarch64::vqaddq_u8(out_px, bloom_v);
                            }
                            core::arch::aarch64::vst1q_u8(dst_ptr.add(dc4), out_px);
                            true
                        } else {
                            false
                        }
                    };
                    if handled_4 {
                        coord_x += 4;
                        continue;
                    }
                    scalar_until = coord_x + 4;
                }
                // SAFETY: `1 <= coord_x < width_val - 1` and `1 <= coord_y < height_val - 1`, so all cardinal luma, G-Buffer, and RGBA loads stay strictly within bounds.
                let (lc, ln, ls, le, lw): (i32, i32, i32, i32, i32) = unsafe {
                    let lc_p: *const u8 = luma_c.as_ptr();
                    (
                        *lc_p.add(coord_x) as i32,
                        *luma_u.as_ptr().add(coord_x) as i32,
                        *luma_d.as_ptr().add(coord_x) as i32,
                        *lc_p.add(coord_x + 1) as i32,
                        *lc_p.add(coord_x - 1) as i32,
                    )
                };
                let lmax: i32 = lc.max(ln).max(ls).max(le).max(lw);
                let lmin: i32 = lc.min(ln).min(ls).min(le).min(lw);
                let contrast: i32 = lmax - lmin;
                let dpi_scale: usize = (row + coord_x) * 4;
                let dc: usize = dst_off + coord_x * 4;
                if contrast < 3 {
                    let pix_bloom: bool =
                        row_has_bloom && bloom_row_mask[(coord_x >> 2).min(bw_max)] != 0;
                    if !pix_bloom {
                        if !HAS_TAA {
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
                            // SAFETY: `1 <= coord_x < width_val - 1`, so `coord_x +- 1` lie within `luma_u` and `luma_d`.
                            let diag_eq: bool = unsafe {
                                let lu_p: *const u8 = luma_u.as_ptr();
                                let ld_p: *const u8 = luma_d.as_ptr();
                                *lu_p.add(coord_x - 1) == lc_u8
                                    && *lu_p.add(coord_x + 1) == lc_u8
                                    && *ld_p.add(coord_x - 1) == lc_u8
                                    && *ld_p.add(coord_x + 1) == lc_u8
                            };
                            if diag_eq {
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
                    // SAFETY: `1 <= coord_x < width_val - 1` and `1 <= coord_y < height_val - 1`, so all 5 G-Buffer offsets lie inside `g_tri_idx`.
                    let ge: bool = unsafe {
                        let gp: *const u32 = g_tri_idx.as_ptr();
                        let tid_c: u32 = *gp.add(row + coord_x);
                        tid_c != *gp.add(row_up + coord_x)
                            || tid_c != *gp.add(row_dn + coord_x)
                            || tid_c != *gp.add(row + coord_x - 1)
                            || tid_c != *gp.add(row + coord_x + 1)
                    };
                    (ge, contrast >= 7 || ge)
                } else {
                    (false, false)
                };
                // SAFETY: `dpi_scale + 4 <= src.len()`.
                let mut rgb: [i32; 3] = unsafe {
                    let sp: *const u8 = src.as_ptr().add(dpi_scale);
                    [*sp as i32, *sp.add(1) as i32, *sp.add(2) as i32]
                };
                if run_fxaa {
                    rgb = Self::eval_mlaa_pixel(
                        src,
                        (luma, luma_c, luma_u, luma_d),
                        (width_val, height_val, coord_x, coord_y, row),
                        (lc, ln, ls, le, lw, contrast, geom_edge),
                        rgb,
                    );
                }
                if HAS_TAA {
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
                        // SAFETY: `HAS_TAA` guarantees `history.len() == src.len()` and `dpi_scale + 4 <= src.len()`.
                        let h_word: u32 = unsafe {
                            history
                                .as_ptr()
                                .add(dpi_scale)
                                .cast::<u32>()
                                .read_unaligned()
                        };
                        let c_word: u32 =
                            u32::from_le_bytes([rgb[0] as u8, rgb[1] as u8, rgb[2] as u8, 255]);
                        if ((h_word ^ c_word) & 0x00FF_FFFF) != 0 {
                            #[cfg(target_arch = "aarch64")]
                            {
                                // SAFETY: `x >= 1`, `x + 1 < w`, `y >= 1`, `y + 1 < h`, so every 4-byte pixel offset lies inside `src`.
                                unsafe {
                                    let c_v: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vreinterpret_u8_u32(
                                            core::arch::aarch64::vdup_n_u32(c_word),
                                        );
                                    let h_v: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vreinterpret_u8_u32(
                                            core::arch::aarch64::vdup_n_u32(h_word),
                                        );
                                    let src_p: *const u8 = src.as_ptr();
                                    let u01: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vld1_u8(
                                            src_p.add((row_up + coord_x - 1) * 4),
                                        );
                                    let u12: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vld1_u8(
                                            src_p.add((row_up + coord_x) * 4),
                                        );
                                    let d01: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vld1_u8(
                                            src_p.add((row_dn + coord_x - 1) * 4),
                                        );
                                    let d12: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vld1_u8(
                                            src_p.add((row_dn + coord_x) * 4),
                                        );
                                    let p3: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row + coord_x - 1) * 4);
                                    let p4: core::arch::aarch64::uint8x8_t =
                                        Self::neon_load_px_u8(src, (row + coord_x + 1) * 4);
                                    let ud_lo: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmin_u8(
                                            core::arch::aarch64::vmin_u8(u01, u12),
                                            core::arch::aarch64::vmin_u8(d01, d12),
                                        );
                                    let ud_hi: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmax_u8(
                                            core::arch::aarch64::vmax_u8(u01, u12),
                                            core::arch::aarch64::vmax_u8(d01, d12),
                                        );
                                    let v_min: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmin_u8(
                                            core::arch::aarch64::vmin_u8(
                                                ud_lo,
                                                core::arch::aarch64::vext_u8::<4>(ud_lo, ud_lo),
                                            ),
                                            core::arch::aarch64::vmin_u8(
                                                core::arch::aarch64::vmin_u8(p3, p4),
                                                c_v,
                                            ),
                                        );
                                    let v_max: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmax_u8(
                                            core::arch::aarch64::vmax_u8(
                                                ud_hi,
                                                core::arch::aarch64::vext_u8::<4>(ud_hi, ud_hi),
                                            ),
                                            core::arch::aarch64::vmax_u8(
                                                core::arch::aarch64::vmax_u8(p3, p4),
                                                c_v,
                                            ),
                                        );
                                    let h_c: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vmin_u8(
                                            core::arch::aarch64::vmax_u8(h_v, v_min),
                                            v_max,
                                        );
                                    let blended_v: core::arch::aarch64::uint8x8_t =
                                        core::arch::aarch64::vrhadd_u8(
                                            c_v,
                                            core::arch::aarch64::vrhadd_u8(c_v, h_c),
                                        );
                                    let out_b: [u8; 4] = core::arch::aarch64::vget_lane_u32::<0>(
                                        core::arch::aarch64::vreinterpret_u32_u8(blended_v),
                                    )
                                    .to_le_bytes();
                                    rgb[0] = out_b[0] as i32;
                                    rgb[1] = out_b[1] as i32;
                                    rgb[2] = out_b[2] as i32;
                                }
                            }
                            #[cfg(not(target_arch = "aarch64"))]
                            {
                                let h_b: [u8; 4] = h_word.to_le_bytes();
                                let hr: i32 = h_b[0] as i32;
                                let hg: i32 = h_b[1] as i32;
                                let hb: i32 = h_b[2] as i32;
                                #[cfg(target_arch = "x86_64")]
                            let (r_min, r_max, g_min, g_max, b_min, b_max): (
                                i32,
                                i32,
                                i32,
                                i32,
                                i32,
                                i32,
                            ) = {
                                // SAFETY: `coord_x >= 1`, `coord_x + 1 < width_val`, `coord_y >= 1`, `coord_y + 1 < height_val`, so every 4-byte pixel load lies inside `src`.
                                unsafe {
                                    let c_word: i32 = i32::from_ne_bytes([
                                        rgb[0] as u8,
                                        rgb[1] as u8,
                                        rgb[2] as u8,
                                        255,
                                    ]);
                                    let c_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(c_word);
                                    let p0: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(
                                            src.as_ptr()
                                                .add((row_up + coord_x - 1) * 4)
                                                .cast::<i32>()
                                                .read_unaligned(),
                                        );
                                    let p1: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(
                                            src.as_ptr()
                                                .add((row_up + coord_x) * 4)
                                                .cast::<i32>()
                                                .read_unaligned(),
                                        );
                                    let p2: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(
                                            src.as_ptr()
                                                .add((row_up + coord_x + 1) * 4)
                                                .cast::<i32>()
                                                .read_unaligned(),
                                        );
                                    let p3: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(
                                            src.as_ptr()
                                                .add((row + coord_x - 1) * 4)
                                                .cast::<i32>()
                                                .read_unaligned(),
                                        );
                                    let p4: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(
                                            src.as_ptr()
                                                .add((row + coord_x + 1) * 4)
                                                .cast::<i32>()
                                                .read_unaligned(),
                                        );
                                    let p5: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(
                                            src.as_ptr()
                                                .add((row_dn + coord_x - 1) * 4)
                                                .cast::<i32>()
                                                .read_unaligned(),
                                        );
                                    let p6: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(
                                            src.as_ptr()
                                                .add((row_dn + coord_x) * 4)
                                                .cast::<i32>()
                                                .read_unaligned(),
                                        );
                                    let p7: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_cvtsi32_si128(
                                            src.as_ptr()
                                                .add((row_dn + coord_x + 1) * 4)
                                                .cast::<i32>()
                                                .read_unaligned(),
                                        );
                                    let lo_a: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_min_epu8(
                                            core::arch::x86_64::_mm_min_epu8(p0, p1),
                                            core::arch::x86_64::_mm_min_epu8(p2, p3),
                                        );
                                    let lo_b: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_min_epu8(
                                            core::arch::x86_64::_mm_min_epu8(p4, p5),
                                            core::arch::x86_64::_mm_min_epu8(p6, p7),
                                        );
                                    let v_min: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_min_epu8(
                                            core::arch::x86_64::_mm_min_epu8(lo_a, lo_b),
                                            c_v,
                                        );
                                    let hi_a: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_max_epu8(
                                            core::arch::x86_64::_mm_max_epu8(p0, p1),
                                            core::arch::x86_64::_mm_max_epu8(p2, p3),
                                        );
                                    let hi_b: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_max_epu8(
                                            core::arch::x86_64::_mm_max_epu8(p4, p5),
                                            core::arch::x86_64::_mm_max_epu8(p6, p7),
                                        );
                                    let v_max: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_max_epu8(
                                            core::arch::x86_64::_mm_max_epu8(hi_a, hi_b),
                                            c_v,
                                        );
                                    let min_b: [u8; 4] =
                                        core::arch::x86_64::_mm_cvtsi128_si32(v_min).to_ne_bytes();
                                    let max_b: [u8; 4] =
                                        core::arch::x86_64::_mm_cvtsi128_si32(v_max).to_ne_bytes();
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
                                #[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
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
                                rgb[0] = ((rgb[0] * 192 + hr_c * 64 + 128) >> 8).clamp(0, 255);
                                rgb[1] = ((rgb[1] * 192 + hg_c * 64 + 128) >> 8).clamp(0, 255);
                                rgb[2] = ((rgb[2] * 192 + hb_c * 64 + 128) >> 8).clamp(0, 255);
                            }
                        }
                    }
                }
                if !geom_edge && (4..=56).contains(&contrast) {
                    let off_u: usize = (row_up + coord_x) * 4;
                    let off_d: usize = (row_dn + coord_x) * 4;
                    let off_l: usize = (row + coord_x - 1) * 4;
                    let off_r: usize = (row + coord_x + 1) * 4;
                    // SAFETY: `coord_x >= 1`, `coord_x + 1 < width_val`, `coord_y >= 1`, `coord_y + 1 < height_val`, so all 4 neighbor pixel offsets lie inside `src`.
                    unsafe {
                        let sp: *const u8 = src.as_ptr();
                        for (ch, rgb_ch) in rgb.iter_mut().enumerate() {
                            let cu: i32 = *sp.add(off_u + ch) as i32;
                            let cd: i32 = *sp.add(off_d + ch) as i32;
                            let cl: i32 = *sp.add(off_l + ch) as i32;
                            let cr: i32 = *sp.add(off_r + ch) as i32;
                            let cur: i32 = *rgb_ch;
                            let nbr_min: i32 = cu.min(cd).min(cl).min(cr).min(cur);
                            let nbr_max: i32 = cu.max(cd).max(cl).max(cr).max(cur);
                            let lap: i32 = cur * 4 - (cu + cd + cl + cr);
                            *rgb_ch = (cur + ((lap * 56) >> 10)).clamp(nbr_min, nbr_max);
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
                        rgb[0] = (rgb[0] + (bl[0] * 78.0) as i32).min(255);
                        rgb[1] = (rgb[1] + (bl[1] * 78.0) as i32).min(255);
                        rgb[2] = (rgb[2] + (bl[2] * 78.0) as i32).min(255);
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
            if use_fxaa || has_bloom {
                let v_norm: f32 = (((coord_y as f32) + 0.5) / (height_val.max(1) as f32)) - 0.5;
                let v_sq: f32 = v_norm * v_norm;
                let wf: f32 = width_val.max(1) as f32;
                let inv_wf: f32 = 1.0 / wf;
                // SAFETY: `dst_ptr.add(dst_off)` points to `width_val * 4` writable bytes for this row.
                unsafe {
                    let row_dst: *mut u8 = dst_ptr.add(dst_off);
                    if v_sq >= 0.16 {
                        Self::apply_vignette_span(row_dst, (0, width_val), (inv_wf, v_sq));
                    } else {
                        let max_u: f32 = (0.16 - v_sq).sqrt();
                        let left_end: usize = (((0.5 - max_u) * wf).ceil() as isize)
                            .clamp(0, width_val as isize)
                            as usize;
                        let right_start: usize = (((0.5 + max_u) * wf - 1.0).floor() as isize)
                            .clamp(left_end as isize, width_val as isize)
                            as usize;
                        if left_end > 0 {
                            Self::apply_vignette_span(row_dst, (0, left_end), (inv_wf, v_sq));
                        }
                        if right_start < width_val {
                            Self::apply_vignette_span(
                                row_dst,
                                (right_start, width_val),
                                (inv_wf, v_sq),
                            );
                        }
                    }
                }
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
        let skip_hiz_obj: bool = (obj.get_is_dynamic()
            && (obj.get_ray_trace_caster() || dist_sq < 144.0))
            || obj.get_material().get_emissive().length_sq() > 0.05
            || obj.get_material().get_surface_detail() == SurfaceDetailMode::OceanWater;
        if ctx.hiz_active && ctx.hiz_occluder_flags[vis_slot] == 0 && !skip_hiz_obj {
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
        let resolved_mesh_id: usize = match ctx.cockpit_override {
            Some((car_idx, cockpit_id)) if car_idx == obj_idx => cockpit_id,
            _ => obj.get_mesh_id(),
        };
        let Some(chain) = ctx.mesh_lib.get(resolved_mesh_id) else {
            return;
        };
        out.visible_objects += 1;
        if let Some(unique_set) = out.unique_meshes.as_deref_mut() {
            let _: bool = unique_set.insert(resolved_mesh_id);
        } else if let Some(mesh_ids) = out.mesh_ids.as_deref_mut() {
            mesh_ids.push(resolved_mesh_id);
        }
        let dist: f32 = dist_sq.sqrt();
        let obj_radius: f32 = obj.get_world_bounds().radius();
        let deformed_mesh: Option<&Mesh3D> =
            ctx.deformed_meshes.get(obj_idx).and_then(Option::as_ref);
        let (mesh, lod_idx): (&Mesh3D, usize) = if let Some(deformed) = deformed_mesh {
            (deformed, 0)
        } else {
            chain.select_screen_error(dist, obj_radius, ctx.focal_px, ctx.lod_bias)
        };
        if lod_idx > 0 {
            out.lod_simplified_objects += 1;
        }
        let transform_val: Transform3D = obj.get_transform();
        let model_mat4: Mat4 = transform_val.to_mat4();
        let mvp_mat4: Mat4 = ctx.view_proj.mul(model_mat4);
        let normal_mat3: [Vec3; 3] = transform_val.normal_mat3();
        let tr_scale: Vec3 = transform_val.get_scale();
        let det_scale: f32 = tr_scale.get_x() * tr_scale.get_y() * tr_scale.get_z();
        let principled_id: Option<u32> = obj.try_get_principled_material_id();
        let double_sided: bool = principled_id
            .and_then(|mat_idx: u32| ctx.principled_materials.get(mat_idx as usize))
            .is_some_and(PrincipledMaterial3D::get_double_sided);
        let cull_backface: bool = mesh.get_is_closed() && det_scale > 0.0 && !double_sided;
        let obj_mat: PbrMaterial = obj.get_material();
        let has_sub_mats: bool = !mesh.get_tri_materials().is_empty();
        let base_mat_base: Vec3 = obj_mat.get_base_color();
        let base_mat_emissive: Vec3 = obj_mat.get_emissive();
        let base_mat_refl: f32 = obj_mat.get_reflectivity();
        let base_metallic: f32 = obj_mat.get_metallic();
        let base_rough: f32 = obj_mat.get_roughness();
        let base_alpha: f32 = (base_rough * base_rough).max(0.018);
        let base_alpha2: f32 = base_alpha * base_alpha;
        let base_f0: Vec3 = Vec3::splat(0.04).lerp(base_mat_base, base_metallic);
        let base_diffuse_scale: f32 = 1.0 - base_metallic;
        let base_do_refl: bool = ctx.use_rt_refl && base_mat_refl > 0.25;
        let verts: &[Vertex3D] = mesh.get_vertices().as_slice();
        let indices: &[[u32; 3]] = mesh.get_indices().as_slice();
        let meshlets: &[Meshlet3D] = mesh.get_meshlets().as_slice();
        out.cluster_ranges.clear();
        if deformed_mesh.is_none()
            && lod_idx == 0
            && ctx.frustum_on
            && let Some(nanite_dag) = ctx
                .nanite_dags
                .get(obj.get_mesh_id())
                .and_then(Option::as_ref)
        {
            let hiz_opt: Option<&HiZPyramid> =
                if ctx.hiz_active && ctx.hiz_occluder_flags[vis_slot] == 0 {
                    Some(ctx.hiz_pyramid)
                } else {
                    None
                };
            let cut_ctx: NaniteCutContext<'_> = NaniteCutContext {
                camera_position: ctx.cam_pos,
                model_matrix: model_mat4,
                view_projection: ctx.view_proj,
                normal_basis: normal_mat3,
                frustum: ctx.frustum,
                hiz_pyramid: hiz_opt,
                cull_backface,
                focal_px: ctx.focal_px,
                error_threshold_px: (1.5 * ctx.lod_bias.max(0.25)).clamp(0.5, 8.0),
                near_plane: ctx.near_plane,
                viewport_width: ctx.w_f,
                viewport_height: ctx.h_f,
                total_triangles: indices.len(),
            };
            let cut_stats: NaniteCutStats = nanite_dag.select_cut(&cut_ctx, out.cluster_ranges);
            out.meshlets_drawn += cut_stats.get_clusters_drawn();
            out.meshlets_culled += cut_stats.get_clusters_frustum_culled()
                + cut_stats.get_clusters_cone_culled()
                + cut_stats.get_clusters_micro_culled()
                + cut_stats.get_clusters_hiz_culled();
        } else if deformed_mesh.is_none() && meshlets.len() > 1 && ctx.frustum_on {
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
            for (local_offset, tri) in indices[tri_start..tri_end].iter().enumerate() {
                let global_tri_idx: usize = tri_start + local_offset;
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
                let (clipped_tris, clipped_count): ([ClippedBaryVert; 6], usize) = if c0[3]
                    >= ctx.near_plane
                    && c1[3] >= ctx.near_plane
                    && c2[3] >= ctx.near_plane
                {
                    let zero_clip: ClippedBaryVert = ClippedBaryVert {
                        clip_pos: [0.0; 4],
                        world_pos: Vec3::zero(),
                        bary: [0.0; 3],
                    };
                    (
                        [
                            ClippedBaryVert {
                                clip_pos: c0,
                                world_pos: wp0,
                                bary: [1.0, 0.0, 0.0],
                            },
                            ClippedBaryVert {
                                clip_pos: c1,
                                world_pos: wp1,
                                bary: [0.0, 1.0, 0.0],
                            },
                            ClippedBaryVert {
                                clip_pos: c2,
                                world_pos: wp2,
                                bary: [0.0, 0.0, 1.0],
                            },
                            zero_clip,
                            zero_clip,
                            zero_clip,
                        ],
                        1,
                    )
                } else {
                    Self::clip_triangle_near_bary((c0, wp0), (c1, wp1), (c2, wp2), ctx.near_plane)
                };
                if clipped_count == 0 {
                    continue;
                }
                let vert0: Vertex3D = verts[i0];
                let vert1: Vertex3D = verts[i1];
                let vert2: Vertex3D = verts[i2];
                let local_n0: Vec3 = vert0.get_normal();
                let local_n1: Vec3 = vert1.get_normal();
                let local_n2: Vec3 = vert2.get_normal();
                let has_varied_normals: bool = local_n0.sub(local_n1).length_sq() > 1.0e-4
                    || local_n0.sub(local_n2).length_sq() > 1.0e-4;
                let vflags: u32 = vert0.get_flags() | vert1.get_flags() | vert2.get_flags();
                let has_uv_or_tan: bool = (vflags & 1) != 0;
                let has_vcolor: bool = (vflags & 8) != 0;
                let has_extra_attrs: bool = has_uv_or_tan || has_vcolor;
                let mut cached_wn: Option<Vec3> = None;
                for ci in 0..clipped_count {
                    let base_ci: usize = ci * 3;
                    let cv0: ClippedBaryVert = clipped_tris[base_ci];
                    let cv1: ClippedBaryVert = clipped_tris[base_ci + 1];
                    let cv2: ClippedBaryVert = clipped_tris[base_ci + 2];
                    let (tc0, tw0, tb0): ([f32; 4], Vec3, [f32; 3]) =
                        (cv0.clip_pos, cv0.world_pos, cv0.bary);
                    let (tc1, tw1, tb1): ([f32; 4], Vec3, [f32; 3]) =
                        (cv1.clip_pos, cv1.world_pos, cv1.bary);
                    let (tc2, tw2, tb2): ([f32; 4], Vec3, [f32; 3]) =
                        (cv2.clip_pos, cv2.world_pos, cv2.bary);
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
                            let n_avg_local: Vec3 = local_n0.add(local_n1).add(local_n2);
                            let n_local: Vec3 = if n_avg_local.length_sq() > 1.0e-6 {
                                n_avg_local.normalize()
                            } else {
                                local_n0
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
                    let (
                        tri_base,
                        tri_emissive,
                        tri_f0,
                        tri_alpha2,
                        tri_diffuse_scale,
                        tri_refl,
                        tri_metallic,
                        tri_do_refl,
                        tri_surface_detail,
                    ): (
                        Vec3,
                        Vec3,
                        Vec3,
                        f32,
                        f32,
                        f32,
                        f32,
                        bool,
                        SurfaceDetailMode,
                    ) = if !has_sub_mats {
                        (
                            base_mat_base,
                            base_mat_emissive,
                            base_f0,
                            base_alpha2,
                            base_diffuse_scale,
                            base_mat_refl,
                            base_metallic,
                            base_do_refl,
                            obj_mat.get_surface_detail(),
                        )
                    } else {
                        let (resolved, _): (PbrMaterial, u16) =
                            mesh.resolve_triangle_material(global_tri_idx, obj_mat);
                        let sub_base: Vec3 = resolved.get_base_color();
                        let sub_metal: f32 = resolved.get_metallic();
                        let sub_rough: f32 = resolved.get_roughness();
                        let sub_alpha: f32 = (sub_rough * sub_rough).max(0.018);
                        let sub_refl: f32 = resolved.get_reflectivity();
                        (
                            sub_base,
                            resolved.get_emissive(),
                            Vec3::splat(0.04).lerp(sub_base, sub_metal),
                            sub_alpha * sub_alpha,
                            1.0 - sub_metal,
                            sub_refl,
                            sub_metal,
                            ctx.use_rt_refl && sub_refl > 0.25,
                            resolved.get_surface_detail(),
                        )
                    };
                    let inv_area: f32 = 1.0 / area;
                    let fold_small_vcolor: bool = principled_id.is_none()
                        && tri_surface_detail == SurfaceDetailMode::None
                        && !ctx.use_agx_tonemap
                        && !has_uv_or_tan
                        && has_vcolor
                        && area.abs() < 36.0;
                    let (tri_base_eff, tri_f0_eff): (Vec3, Vec3) = if fold_small_vcolor {
                        let c0_u8: [u8; 4] = vert0.get_color0();
                        let c1_u8: [u8; 4] = vert1.get_color0();
                        let c2_u8: [u8; 4] = vert2.get_color0();
                        let avg_r: f32 = (srgb_u8_to_linear(c0_u8[0])
                            + srgb_u8_to_linear(c1_u8[0])
                            + srgb_u8_to_linear(c2_u8[0]))
                            * (1.0 / 3.0);
                        let avg_g: f32 = (srgb_u8_to_linear(c0_u8[1])
                            + srgb_u8_to_linear(c1_u8[1])
                            + srgb_u8_to_linear(c2_u8[1]))
                            * (1.0 / 3.0);
                        let avg_b: f32 = (srgb_u8_to_linear(c0_u8[2])
                            + srgb_u8_to_linear(c1_u8[2])
                            + srgb_u8_to_linear(c2_u8[2]))
                            * (1.0 / 3.0);
                        let mod_base: Vec3 = Vec3::new(
                            tri_base.get_x() * avg_r,
                            tri_base.get_y() * avg_g,
                            tri_base.get_z() * avg_b,
                        );
                        (mod_base, Vec3::splat(0.04).lerp(mod_base, tri_metallic))
                    } else {
                        (tri_base, tri_f0)
                    };
                    let smooth_extra_attrs: bool = has_extra_attrs && !fold_small_vcolor;
                    let smooth_normal_or_agx: bool =
                        ctx.use_agx_tonemap || (has_varied_normals && area.abs() >= 36.0);
                    let legacy_needs_smooth: bool = smooth_extra_attrs || smooth_normal_or_agx;
                    let use_smooth: bool = principled_id.is_some()
                        || (tri_surface_detail == SurfaceDetailMode::None && legacy_needs_smooth);
                    let smooth_idx: u32 = if use_smooth {
                        let world_n0: Vec3 =
                            Mat4::transform_normal_with_basis(local_n0, normal_mat3);
                        let world_n1: Vec3 =
                            Mat4::transform_normal_with_basis(local_n1, normal_mat3);
                        let world_n2: Vec3 =
                            Mat4::transform_normal_with_basis(local_n2, normal_mat3);
                        let bary_list: [[f32; 3]; 3] = [tb0, tb1, tb2];
                        let mut interp_normals: [Vec3; 3] = [Vec3::zero(); 3];
                        let mut interp_tangents: [[f32; 4]; 3] = [[1.0, 0.0, 0.0, 1.0]; 3];
                        let mut interp_uv0: [[f32; 2]; 3] = [[0.0; 2]; 3];
                        let mut interp_uv1: [[f32; 2]; 3] = [[0.0; 2]; 3];
                        let mut interp_col: [[f32; 4]; 3] = [[1.0; 4]; 3];
                        if principled_id.is_some() || has_extra_attrs {
                            let tan_raw0: [f32; 4] = vert0.get_tangent();
                            let tan_raw1: [f32; 4] = vert1.get_tangent();
                            let tan_raw2: [f32; 4] = vert2.get_tangent();
                            let world_t0_v: Vec3 = Mat4::transform_normal_with_basis(
                                Vec3::new(tan_raw0[0], tan_raw0[1], tan_raw0[2]),
                                normal_mat3,
                            );
                            let world_t1_v: Vec3 = Mat4::transform_normal_with_basis(
                                Vec3::new(tan_raw1[0], tan_raw1[1], tan_raw1[2]),
                                normal_mat3,
                            );
                            let world_t2_v: Vec3 = Mat4::transform_normal_with_basis(
                                Vec3::new(tan_raw2[0], tan_raw2[1], tan_raw2[2]),
                                normal_mat3,
                            );
                            let uv0_orig: [[f32; 2]; 3] =
                                [vert0.get_uv0(), vert1.get_uv0(), vert2.get_uv0()];
                            let uv1_orig: [[f32; 2]; 3] =
                                [vert0.get_uv1(), vert1.get_uv1(), vert2.get_uv1()];
                            let unpack_col: fn([u8; 4]) -> [f32; 4] =
                                |rgba_u8: [u8; 4]| -> [f32; 4] {
                                    [
                                        srgb_u8_to_linear(rgba_u8[0]),
                                        srgb_u8_to_linear(rgba_u8[1]),
                                        srgb_u8_to_linear(rgba_u8[2]),
                                        f32::from(rgba_u8[3]) / 255.0,
                                    ]
                                };
                            let col_orig: [[f32; 4]; 3] = [
                                unpack_col(vert0.get_color0()),
                                unpack_col(vert1.get_color0()),
                                unpack_col(vert2.get_color0()),
                            ];
                            for corner_idx in 0..3usize {
                                let b_w: [f32; 3] = bary_list[corner_idx];
                                let n_mix: Vec3 = world_n0
                                    .scale(b_w[0])
                                    .add(world_n1.scale(b_w[1]))
                                    .add(world_n2.scale(b_w[2]));
                                interp_normals[corner_idx] = if n_mix.length_sq() > 1.0e-8 {
                                    n_mix.normalize()
                                } else {
                                    shade_n
                                };
                                let t_mix: Vec3 = world_t0_v
                                    .scale(b_w[0])
                                    .add(world_t1_v.scale(b_w[1]))
                                    .add(world_t2_v.scale(b_w[2]));
                                let t_unit: Vec3 = if t_mix.length_sq() > 1.0e-8 {
                                    t_mix.normalize()
                                } else {
                                    Vec3::new(1.0, 0.0, 0.0)
                                };
                                let t_hand: f32 = tan_raw0[3] * b_w[0]
                                    + tan_raw1[3] * b_w[1]
                                    + tan_raw2[3] * b_w[2];
                                interp_tangents[corner_idx] = [
                                    t_unit.get_x(),
                                    t_unit.get_y(),
                                    t_unit.get_z(),
                                    if t_hand < 0.0 { -1.0 } else { 1.0 },
                                ];
                                interp_uv0[corner_idx] = [
                                    uv0_orig[0][0] * b_w[0]
                                        + uv0_orig[1][0] * b_w[1]
                                        + uv0_orig[2][0] * b_w[2],
                                    uv0_orig[0][1] * b_w[0]
                                        + uv0_orig[1][1] * b_w[1]
                                        + uv0_orig[2][1] * b_w[2],
                                ];
                                interp_uv1[corner_idx] = [
                                    uv1_orig[0][0] * b_w[0]
                                        + uv1_orig[1][0] * b_w[1]
                                        + uv1_orig[2][0] * b_w[2],
                                    uv1_orig[0][1] * b_w[0]
                                        + uv1_orig[1][1] * b_w[1]
                                        + uv1_orig[2][1] * b_w[2],
                                ];
                                for ch_idx in 0..4usize {
                                    interp_col[corner_idx][ch_idx] = col_orig[0][ch_idx] * b_w[0]
                                        + col_orig[1][ch_idx] * b_w[1]
                                        + col_orig[2][ch_idx] * b_w[2];
                                }
                            }
                        } else {
                            for corner_idx in 0..3usize {
                                let b_w: [f32; 3] = bary_list[corner_idx];
                                let n_mix: Vec3 = world_n0
                                    .scale(b_w[0])
                                    .add(world_n1.scale(b_w[1]))
                                    .add(world_n2.scale(b_w[2]));
                                interp_normals[corner_idx] = if n_mix.length_sq() > 1.0e-8 {
                                    n_mix.normalize()
                                } else {
                                    shade_n
                                };
                            }
                        }
                        let new_smooth_id: u32 = out.smooth_tris.len() as u32;
                        out.smooth_tris.push(GSmoothTri {
                            screen_x: [sx0, sx1, sx2],
                            screen_y: [sy0, sy1, sy2],
                            inv_w: [inv_w0, inv_w1, inv_w2],
                            inv_area,
                            normals: interp_normals,
                            tangents: interp_tangents,
                            uv0: interp_uv0,
                            uv1: interp_uv1,
                            color0: interp_col,
                            principled_material_id: principled_id.unwrap_or(u32::MAX),
                            double_sided: !cull_backface,
                        });
                        new_smooth_id
                    } else {
                        u32::MAX
                    };
                    out.shaded_tris.push(GShadeTri {
                        shade_n,
                        mat_base: tri_base_eff,
                        mat_emissive: tri_emissive,
                        ambient_sky,
                        f0: tri_f0_eff,
                        n_dot_l,
                        alpha2: tri_alpha2,
                        diffuse_scale: tri_diffuse_scale,
                        mat_refl: tri_refl,
                        metallic: tri_metallic,
                        do_refl: tri_do_refl,
                        surface_detail: tri_surface_detail,
                        smooth_idx,
                    });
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
        let min_width: u32 = viewport_w.clamp(1, 240);
        let min_height: u32 = viewport_h.clamp(1, 144);
        let span_width: u32 = (((viewport_w as f32) * scale).round() as u32).max(min_width);
        let span_height: u32 = (((viewport_h as f32) * scale).round() as u32).max(min_height);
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
                aa_buffer,
                depth_buffer,
                g_tri_idx,
                luma_buffer,
                bloom_a,
                bloom_b,
                bloom_tile_active,
                hiz_pyramid,
                tsr_internal_scratch,
                has_taa_history,
                has_probe_history,
                ..
            } = self;
            let rgba_bytes: usize = pixel_count * 4;
            let bloom_cells: usize = border_width * bh;
            color_buffer.resize(rgba_bytes, 0);
            aa_buffer.resize(rgba_bytes, 0);
            depth_buffer.resize(pixel_count, 0.0);
            g_tri_idx.resize(pixel_count, u32::MAX);
            luma_buffer.resize(pixel_count, 0);
            bloom_a.resize(bloom_cells, [0.0; 4]);
            bloom_b.resize(bloom_cells, [0.0; 4]);
            bloom_tile_active.resize(bloom_cells, 0);
            hiz_pyramid.ensure_dimensions(w_usize, h_usize);
            tsr_internal_scratch.clear();
            if tsr_internal_scratch.capacity() < rgba_bytes {
                tsr_internal_scratch.reserve_exact(rgba_bytes);
            }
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
        self.ensure_sky_lut(&sun);
        let cam: Camera3D = world.get_camera();
        let aspect: f32 = (span_width as f32) / (span_height as f32).max(1.0);
        let matrix_value: Mat4 = world.active_view_projection(aspect);
        let frustum: Frustum3D = Frustum3D::from_view_proj(&matrix_value);
        let cam_fwd: Vec3 = cam.forward();
        let cam_right: Vec3 = cam.right();
        let cam_up: Vec3 = cam_right.cross(cam_fwd).normalize();
        let eff_fov_rad: f32 = Camera3D::effective_vertical_fov_rad(cam.get_fov_deg(), aspect);
        let half_h: f32 = (eff_fov_rad * 0.5).tan();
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
        let use_vsm: bool = quality.get_virtual_shadow_maps()
            && (rt_mode == RayTracingMode::Off || !world.get_principled_materials().is_empty());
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
        {
            let Self {
                render_graph,
                cached_rdg_schedule,
                cached_rdg_key,
                last_executed_rdg_passes,
                ..
            } = self;
            if *cached_rdg_key != quality_fp || cached_rdg_schedule.get_ordered_passes().is_empty()
            {
                *render_graph =
                    RenderGraph3D::build_ue5_frame_graph(span_width, span_height, quality);
                *cached_rdg_schedule = render_graph.compile();
                *cached_rdg_key = quality_fp;
            }
            let executed_count: usize = render_graph.execute(
                cached_rdg_schedule,
                |_pass_kind: RenderPassKind3D, _pass_name: &str| -> u64 { 0 },
            );
            *last_executed_rdg_passes = executed_count;
        }
        let objects: &[SceneObject3D] = world.get_objects().as_slice();
        let mesh_lib: &[MeshLodChain] = world.get_mesh_library().as_slice();
        let deformed_meshes_slice: &[Option<Mesh3D>] = world.deformed_meshes.as_slice();
        let principled_mats_slice: &[PrincipledMaterial3D] =
            world.get_principled_materials().as_slice();
        let textures_slice: &[Texture2D3D] = world.get_textures().as_slice();
        let area_lights_slice: &[AreaLight3D] = world.get_area_lights().as_slice();
        let environment_ibl_ref: Option<&EnvironmentIbl3D> = world.environment_ibl();
        let use_agx_tonemap: bool = world.get_use_agx_tonemap();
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
        } else if w_usize >= 1120 {
            7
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
        let prior_taa_acc: u32 = self.get_taa_accumulated_frames();
        let static_tsr_converged: bool =
            self.get_last_world_revision() == world_rev && prior_taa_acc >= 4 && {
                let Self {
                    last_quality_fingerprint,
                    ..
                } = self;
                *last_quality_fingerprint == quality_fp
            };
        let Self {
            color_buffer,
            aa_buffer,
            depth_buffer,
            g_tri_idx,
            luma_buffer,
            shaded_tris,
            smooth_tris,
            nanite_dags_cache,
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
            sky_lut,
            aces_lut,
            saved_objs_scratch,
            reserved_object_cap,
            reserved_mesh_cap,
            ..
        } = self;
        if nanite_dags_cache.len() < mesh_lib.len() {
            let start_dag_idx: usize = nanite_dags_cache.len();
            for chain_item in mesh_lib[start_dag_idx..].iter() {
                let dag_entry: Option<NaniteClusterDag> = chain_item
                    .get_levels()
                    .first()
                    .filter(|lod0: &&Mesh3D| lod0.get_meshlets().len() > 1)
                    .map(NaniteClusterDag::from_mesh);
                nanite_dags_cache.push(dag_entry);
            }
        }
        let cur_frame_idx: usize = *frame_index as usize;
        let (jitter_x, jitter_y): (f32, f32) =
            if aa_mode == AntiAliasingMode::Tsr && !static_tsr_converged {
                HALTON_JITTER_8[cur_frame_idx & 7]
            } else {
                (0.0, 0.0)
            };
        *frame_index = frame_index.wrapping_add(1);
        if *reserved_object_cap < objects.len()
            || *reserved_mesh_cap < mesh_lib.len()
            || shaded_tris.capacity() == 0
        {
            let mut lod0_tris_sum: usize = 0;
            for scene_obj in objects.iter() {
                if let Some(chain) = mesh_lib.get(scene_obj.get_mesh_id())
                    && let Some(level0) = chain.get_levels().first()
                {
                    lod0_tris_sum = lod0_tris_sum.saturating_add(level0.get_indices().len());
                }
            }
            let mut max_mesh_verts: usize = 1_024;
            let mut max_mesh_clusters: usize = 128;
            for chain in mesh_lib.iter() {
                if let Some(level0) = chain.get_levels().first() {
                    max_mesh_verts = max_mesh_verts.max(level0.get_vertices().len());
                    max_mesh_clusters = max_mesh_clusters.max(level0.get_meshlets().len());
                }
            }
            let obj_cap: usize = objects.len().max(128);
            let mesh_cap: usize = mesh_lib.len().max(64);
            let max_scene_tris: usize = lod0_tris_sum.saturating_mul(2).max(8_192);
            let chunk_tri_cap: usize = (max_scene_tris / 2).max(2_048);
            if visible_scratch.capacity() < obj_cap {
                visible_scratch.reserve(obj_cap.saturating_sub(visible_scratch.len()));
            }
            if hiz_occluder_flags_scratch.capacity() < obj_cap {
                hiz_occluder_flags_scratch
                    .reserve(obj_cap.saturating_sub(hiz_occluder_flags_scratch.len()));
            }
            if saved_objs_scratch.capacity() < obj_cap {
                saved_objs_scratch.reserve(obj_cap.saturating_sub(saved_objs_scratch.len()));
            }
            if unique_meshes_scratch.capacity() < mesh_cap {
                unique_meshes_scratch.reserve(mesh_cap.saturating_sub(unique_meshes_scratch.len()));
            }
            if shaded_tris.capacity() < max_scene_tris {
                shaded_tris.reserve(max_scene_tris.saturating_sub(shaded_tris.len()));
            }
            if smooth_tris.capacity() < max_scene_tris {
                smooth_tris.reserve(max_scene_tris.saturating_sub(smooth_tris.len()));
            }
            if raster_tris_scratch.capacity() < max_scene_tris {
                raster_tris_scratch
                    .reserve(max_scene_tris.saturating_sub(raster_tris_scratch.len()));
            }
            if projected_verts_scratch.capacity() < max_mesh_verts {
                projected_verts_scratch
                    .reserve(max_mesh_verts.saturating_sub(projected_verts_scratch.len()));
            }
            if cluster_ranges_scratch.capacity() < max_mesh_clusters {
                cluster_ranges_scratch
                    .reserve(max_mesh_clusters.saturating_sub(cluster_ranges_scratch.len()));
            }
            if geom_chunks_scratch.len() != GEOM_PARALLEL_CHUNKS {
                geom_chunks_scratch.resize_with(GEOM_PARALLEL_CHUNKS, GeomChunkScratch::default);
            }
            for chunk_buf in geom_chunks_scratch.iter_mut() {
                if chunk_buf.shaded_tris.capacity() < chunk_tri_cap {
                    chunk_buf
                        .shaded_tris
                        .reserve(chunk_tri_cap.saturating_sub(chunk_buf.shaded_tris.len()));
                }
                if chunk_buf.smooth_tris.capacity() < chunk_tri_cap {
                    chunk_buf
                        .smooth_tris
                        .reserve(chunk_tri_cap.saturating_sub(chunk_buf.smooth_tris.len()));
                }
                if chunk_buf.raster_tris.capacity() < chunk_tri_cap {
                    chunk_buf
                        .raster_tris
                        .reserve(chunk_tri_cap.saturating_sub(chunk_buf.raster_tris.len()));
                }
                if chunk_buf.projected_verts.capacity() < max_mesh_verts {
                    chunk_buf
                        .projected_verts
                        .reserve(max_mesh_verts.saturating_sub(chunk_buf.projected_verts.len()));
                }
                if chunk_buf.cluster_ranges.capacity() < max_mesh_clusters {
                    chunk_buf
                        .cluster_ranges
                        .reserve(max_mesh_clusters.saturating_sub(chunk_buf.cluster_ranges.len()));
                }
                if chunk_buf.mesh_ids.capacity() < obj_cap {
                    chunk_buf
                        .mesh_ids
                        .reserve(obj_cap.saturating_sub(chunk_buf.mesh_ids.len()));
                }
            }
            *reserved_object_cap = obj_cap;
            *reserved_mesh_cap = mesh_cap;
        }
        visible_scratch.clear();
        unique_meshes_scratch.clear();
        if tile_counts_scratch.capacity() < total_tiles {
            tile_counts_scratch.reserve(total_tiles.saturating_sub(tile_counts_scratch.len()));
        }
        if tile_offsets_scratch.capacity() < total_tiles + 1 {
            tile_offsets_scratch
                .reserve((total_tiles + 1).saturating_sub(tile_offsets_scratch.len()));
        }
        if tile_cursors_scratch.capacity() < total_tiles {
            tile_cursors_scratch.reserve(total_tiles.saturating_sub(tile_cursors_scratch.len()));
        }
        let min_tile_indices: usize = total_tiles
            .saturating_mul(256)
            .max(shaded_tris.capacity().saturating_mul(8));
        if tile_tri_indices_scratch.capacity() < min_tile_indices {
            tile_tri_indices_scratch
                .reserve(min_tile_indices.saturating_sub(tile_tri_indices_scratch.len()));
        }
        for (obj_idx, obj) in objects.iter().enumerate() {
            if !world.is_object_visible(obj_idx) {
                culled_objects += 1;
                continue;
            }
            let bounds: AxisAlignedBox3D = obj.get_world_bounds();
            let dist_sq: f32 = bounds.center().sub(cam_pos).length_sq();
            if chunk_on {
                let bmin: Vec3 = bounds.get_min();
                let bmax: Vec3 = bounds.get_max();
                let cx: f32 = cam_pos.get_x().clamp(bmin.get_x(), bmax.get_x());
                let cy: f32 = cam_pos.get_y().clamp(bmin.get_y(), bmax.get_y());
                let cz: f32 = cam_pos.get_z().clamp(bmin.get_z(), bmax.get_z());
                let closest_dist_sq: f32 = Vec3::new(cx, cy, cz).sub(cam_pos).length_sq();
                if closest_dist_sq > draw_dist_sq {
                    culled_objects += 1;
                    continue;
                }
            }
            if frustum_on && !frustum.intersects_bounds(&bounds) {
                culled_objects += 1;
                continue;
            }
            visible_scratch.push((dist_sq, obj_idx));
        }
        visible_scratch.sort_unstable_by(|alpha_val: &(f32, usize), blue_val: &(f32, usize)| {
            alpha_val
                .0
                .total_cmp(&blue_val.0)
                .then_with(|| alpha_val.1.cmp(&blue_val.1))
        });
        shaded_tris.clear();
        smooth_tris.clear();
        raster_tris_scratch.clear();
        let near_plane: f32 = if world.active_cockpit_mesh_override().is_some() {
            cam.get_near().max(0.06)
        } else {
            cam.get_near().max(0.15)
        };
        let w_f: f32 = span_width as f32;
        let h_f: f32 = span_height as f32;
        let w_max_i: i32 = (span_width as i32) - 1;
        let h_max_i: i32 = (span_height as i32) - 1;
        let hiz_active: bool =
            quality.get_occlusion_culling() && objects.len() >= 220 && visible_scratch.len() >= 64;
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
            deformed_meshes: deformed_meshes_slice,
            principled_materials: principled_mats_slice,
            nanite_dags: nanite_dags_cache.as_slice(),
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
            cockpit_override: world.active_cockpit_mesh_override(),
            use_agx_tonemap,
        };
        let vis_len: usize = visible_scratch.len();
        let tile_px_u32: u32 = (tile_px as u32).max(1);
        let inv_tile_mul: u32 = (1u32 << 20).div_ceil(tile_px_u32);
        let tiles_x_max: usize = tiles_x.saturating_sub(1);
        let tiles_y_max: usize = tiles_y.saturating_sub(1);
        if vis_len >= GEOM_PARALLEL_MIN_OBJECTS {
            if geom_chunks_scratch.len() != GEOM_PARALLEL_CHUNKS {
                geom_chunks_scratch.resize_with(GEOM_PARALLEL_CHUNKS, || GeomChunkScratch {
                    shaded_tris: Vec::with_capacity(512),
                    smooth_tris: Vec::with_capacity(512),
                    raster_tris: Vec::with_capacity(512),
                    mesh_ids: Vec::with_capacity(64),
                    projected_verts: Vec::with_capacity(512),
                    cluster_ranges: Vec::with_capacity(64),
                    tile_counts: Vec::with_capacity(total_tiles),
                    tile_cursors: Vec::with_capacity(total_tiles),
                    visible_objects: 0,
                    hiz_culled_objects: 0,
                    lod_simplified_objects: 0,
                    meshlets_drawn: 0,
                    meshlets_culled: 0,
                });
            }
            for chunk_buf in geom_chunks_scratch.iter_mut() {
                if chunk_buf.tile_counts.capacity() < total_tiles {
                    chunk_buf
                        .tile_counts
                        .reserve(total_tiles.saturating_sub(chunk_buf.tile_counts.len()));
                }
                if chunk_buf.tile_cursors.capacity() < total_tiles {
                    chunk_buf
                        .tile_cursors
                        .reserve(total_tiles.saturating_sub(chunk_buf.tile_cursors.len()));
                }
            }
            let vis_slice: &[(f32, usize)] = visible_scratch.as_slice();
            let chunks_base: usize = geom_chunks_scratch.as_mut_ptr() as usize;
            parallel_for_ranges(GEOM_PARALLEL_CHUNKS, 1, |c0: usize, c1: usize| {
                for ci in c0..c1 {
                    // SAFETY: `parallel_for_ranges` partitions `0..GEOM_PARALLEL_CHUNKS` into strictly disjoint indices.
                    let chunk: &mut GeomChunkScratch =
                        unsafe { &mut *(chunks_base as *mut GeomChunkScratch).add(ci) };
                    chunk.shaded_tris.clear();
                    chunk.smooth_tris.clear();
                    chunk.raster_tris.clear();
                    chunk.mesh_ids.clear();
                    chunk.visible_objects = 0;
                    chunk.hiz_culled_objects = 0;
                    chunk.lod_simplified_objects = 0;
                    chunk.meshlets_drawn = 0;
                    chunk.meshlets_culled = 0;
                    let mut out_view: GeomPassOut<'_> = GeomPassOut {
                        shaded_tris: &mut chunk.shaded_tris,
                        smooth_tris: &mut chunk.smooth_tris,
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
                    let mut vis_slot: usize = ci;
                    while vis_slot < vis_len {
                        let (dist_sq, obj_idx): (f32, usize) = vis_slice[vis_slot];
                        Self::process_visible_object_geom(
                            &geom_ctx,
                            vis_slot,
                            dist_sq,
                            obj_idx,
                            &mut out_view,
                        );
                        vis_slot += GEOM_PARALLEL_CHUNKS;
                    }
                    chunk.visible_objects = out_view.visible_objects;
                    chunk.hiz_culled_objects = out_view.hiz_culled_objects;
                    chunk.lod_simplified_objects = out_view.lod_simplified_objects;
                    chunk.meshlets_drawn = out_view.meshlets_drawn;
                    chunk.meshlets_culled = out_view.meshlets_culled;
                    chunk.tile_counts.clear();
                    chunk.tile_counts.resize(total_tiles, 0);
                    for tri in chunk.raster_tris.iter() {
                        let tx0: usize =
                            (((tri.min_x as u32).wrapping_mul(inv_tile_mul)) >> 20) as usize;
                        let tx1: usize = ((((tri.min_x + tri.span_max) as u32)
                            .wrapping_mul(inv_tile_mul))
                            >> 20)
                            .min(tiles_x_max as u32)
                            as usize;
                        let ty0: usize =
                            (((tri.min_y as u32).wrapping_mul(inv_tile_mul)) >> 20) as usize;
                        let ty1: usize = (((tri.max_y as u32).wrapping_mul(inv_tile_mul)) >> 20)
                            .min(tiles_y_max as u32)
                            as usize;
                        if tx0 == tx1 && ty0 == ty1 {
                            chunk.tile_counts[ty0 * tiles_x + tx0] += 1;
                        } else {
                            for ty in ty0..=ty1 {
                                let row_t: usize = ty * tiles_x;
                                for tx in tx0..=tx1 {
                                    chunk.tile_counts[row_t + tx] += 1;
                                }
                            }
                        }
                    }
                }
            });
            let mut chunk_tri_bases: [u32; GEOM_PARALLEL_CHUNKS] = [0; GEOM_PARALLEL_CHUNKS];
            let mut chunk_smooth_bases: [u32; GEOM_PARALLEL_CHUNKS] = [0; GEOM_PARALLEL_CHUNKS];
            let mut total_chunk_tris: usize = 0;
            let mut total_chunk_smooth: usize = 0;
            for (ci, chunk) in geom_chunks_scratch.iter_mut().enumerate() {
                chunk_tri_bases[ci] = total_chunk_tris as u32;
                chunk_smooth_bases[ci] = total_chunk_smooth as u32;
                total_chunk_tris += chunk.shaded_tris.len();
                total_chunk_smooth += chunk.smooth_tris.len();
                visible_objects += chunk.visible_objects;
                hiz_culled_objects += chunk.hiz_culled_objects;
                culled_objects += chunk.hiz_culled_objects;
                lod_simplified_objects += chunk.lod_simplified_objects;
                meshlets_drawn += chunk.meshlets_drawn;
                meshlets_culled += chunk.meshlets_culled;
                for &mesh_id in chunk.mesh_ids.iter() {
                    let _: bool = unique_meshes_scratch.insert(mesh_id);
                }
                chunk.tile_cursors.clear();
                chunk.tile_cursors.resize(total_tiles, 0);
            }
            tile_offsets_scratch.clear();
            tile_offsets_scratch.reserve(total_tiles + 1);
            let mut prefix_sum: u32 = 0;
            tile_offsets_scratch.push(0);
            for tile_idx in 0..total_tiles {
                for chunk in geom_chunks_scratch.iter_mut() {
                    chunk.tile_cursors[tile_idx] = prefix_sum;
                    prefix_sum += chunk.tile_counts[tile_idx];
                }
                tile_offsets_scratch.push(prefix_sum);
            }
            let total_tile_indices: usize = prefix_sum as usize;
            if shaded_tris.capacity() < total_chunk_tris {
                shaded_tris.reserve(total_chunk_tris - shaded_tris.len());
            }
            if smooth_tris.capacity() < total_chunk_smooth {
                smooth_tris.reserve(total_chunk_smooth - smooth_tris.len());
            }
            if raster_tris_scratch.capacity() < total_chunk_tris {
                raster_tris_scratch.reserve(total_chunk_tris - raster_tris_scratch.len());
            }
            tile_tri_indices_scratch.clear();
            if tile_tri_indices_scratch.capacity() < total_tile_indices {
                tile_tri_indices_scratch
                    .reserve(total_tile_indices - tile_tri_indices_scratch.len());
            }
            let shaded_dst_base: usize = shaded_tris.as_mut_ptr() as usize;
            let smooth_dst_base: usize = smooth_tris.as_mut_ptr() as usize;
            let raster_dst_base: usize = raster_tris_scratch.as_mut_ptr() as usize;
            let tile_idx_dst_base: usize = tile_tri_indices_scratch.as_mut_ptr() as usize;
            parallel_for_ranges(GEOM_PARALLEL_CHUNKS, 1, |c0: usize, c1: usize| {
                for ci in c0..c1 {
                    // SAFETY: `parallel_for_ranges` partitions `0..GEOM_PARALLEL_CHUNKS` into disjoint chunks; prefix sums assign strictly disjoint destination slices in `smooth_tris`, `shaded_tris`, `raster_tris_scratch`, and `tile_tri_indices_scratch`.
                    unsafe {
                        let chunk: &mut GeomChunkScratch =
                            &mut *(chunks_base as *mut GeomChunkScratch).add(ci);
                        let tri_base: usize = chunk_tri_bases[ci] as usize;
                        let tri_base_u32: u32 = chunk_tri_bases[ci];
                        let smooth_base: usize = chunk_smooth_bases[ci] as usize;
                        let smooth_base_u32: u32 = chunk_smooth_bases[ci];
                        let smooth_len: usize = chunk.smooth_tris.len();
                        if smooth_len > 0 {
                            (smooth_dst_base as *mut GSmoothTri)
                                .add(smooth_base)
                                .copy_from_nonoverlapping(chunk.smooth_tris.as_ptr(), smooth_len);
                        }
                        let shaded_dst: *mut GShadeTri =
                            (shaded_dst_base as *mut GShadeTri).add(tri_base);
                        for (local_i, &shaded_rec) in chunk.shaded_tris.iter().enumerate() {
                            let mut shifted_tri: GShadeTri = shaded_rec;
                            if shifted_tri.smooth_idx != u32::MAX {
                                shifted_tri.smooth_idx += smooth_base_u32;
                            }
                            shaded_dst.add(local_i).write(shifted_tri);
                        }
                        let raster_dst: *mut RasterTri2D =
                            (raster_dst_base as *mut RasterTri2D).add(tri_base);
                        let tile_idx_dst: *mut u32 = tile_idx_dst_base as *mut u32;
                        for (local_slot, &rt) in chunk.raster_tris.iter().enumerate() {
                            let mut shifted: RasterTri2D = rt;
                            shifted.tri_id += tri_base_u32;
                            raster_dst.add(local_slot).write(shifted);
                            let global_slot_u32: u32 = tri_base_u32 + (local_slot as u32);
                            let tx0: usize =
                                (((rt.min_x as u32).wrapping_mul(inv_tile_mul)) >> 20) as usize;
                            let tx1: usize = ((((rt.min_x + rt.span_max) as u32)
                                .wrapping_mul(inv_tile_mul))
                                >> 20)
                                .min(tiles_x_max as u32)
                                as usize;
                            let ty0: usize =
                                (((rt.min_y as u32).wrapping_mul(inv_tile_mul)) >> 20) as usize;
                            let ty1: usize = (((rt.max_y as u32).wrapping_mul(inv_tile_mul)) >> 20)
                                .min(tiles_y_max as u32)
                                as usize;
                            if tx0 == tx1 && ty0 == ty1 {
                                let t_idx: usize = ty0 * tiles_x + tx0;
                                let dst_pos: usize = chunk.tile_cursors[t_idx] as usize;
                                chunk.tile_cursors[t_idx] = (dst_pos as u32) + 1;
                                tile_idx_dst.add(dst_pos).write(global_slot_u32);
                            } else {
                                for ty in ty0..=ty1 {
                                    let row_t: usize = ty * tiles_x;
                                    for tx in tx0..=tx1 {
                                        let t_idx: usize = row_t + tx;
                                        let dst_pos: usize = chunk.tile_cursors[t_idx] as usize;
                                        chunk.tile_cursors[t_idx] = (dst_pos as u32) + 1;
                                        tile_idx_dst.add(dst_pos).write(global_slot_u32);
                                    }
                                }
                            }
                        }
                    }
                }
            });
            // SAFETY: Every chunk initialized its exact prefix-assigned disjoint range covering `0..total_chunk_tris`, `0..total_chunk_smooth`, and `0..total_tile_indices`.
            unsafe {
                smooth_tris.set_len(total_chunk_smooth);
                shaded_tris.set_len(total_chunk_tris);
                raster_tris_scratch.set_len(total_chunk_tris);
                tile_tri_indices_scratch.set_len(total_tile_indices);
            }
        } else {
            let mut seq_out: GeomPassOut<'_> = GeomPassOut {
                shaded_tris,
                smooth_tris,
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
            tile_counts_scratch.clear();
            tile_counts_scratch.resize(total_tiles, 0);
            for tri in raster_tris_scratch.iter() {
                let tx0: usize = (((tri.min_x as u32).wrapping_mul(inv_tile_mul)) >> 20) as usize;
                let tx1: usize = ((((tri.min_x + tri.span_max) as u32).wrapping_mul(inv_tile_mul))
                    >> 20)
                    .min(tiles_x_max as u32) as usize;
                let ty0: usize = (((tri.min_y as u32).wrapping_mul(inv_tile_mul)) >> 20) as usize;
                let ty1: usize = (((tri.max_y as u32).wrapping_mul(inv_tile_mul)) >> 20)
                    .min(tiles_y_max as u32) as usize;
                if tx0 == tx1 && ty0 == ty1 {
                    tile_counts_scratch[ty0 * tiles_x + tx0] += 1;
                } else {
                    for ty in ty0..=ty1 {
                        let row_t: usize = ty * tiles_x;
                        for tx in tx0..=tx1 {
                            tile_counts_scratch[row_t + tx] += 1;
                        }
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
                let tx0: usize = (((tri.min_x as u32).wrapping_mul(inv_tile_mul)) >> 20) as usize;
                let tx1: usize = ((((tri.min_x + tri.span_max) as u32).wrapping_mul(inv_tile_mul))
                    >> 20)
                    .min(tiles_x_max as u32) as usize;
                let ty0: usize = (((tri.min_y as u32).wrapping_mul(inv_tile_mul)) >> 20) as usize;
                let ty1: usize = (((tri.max_y as u32).wrapping_mul(inv_tile_mul)) >> 20)
                    .min(tiles_y_max as u32) as usize;
                if tx0 == tx1 && ty0 == ty1 {
                    let t_idx: usize = ty0 * tiles_x + tx0;
                    let dst_pos: usize = tile_cursors_scratch[t_idx] as usize;
                    tile_cursors_scratch[t_idx] = (dst_pos as u32) + 1;
                    tile_tri_indices_scratch[dst_pos] = slot_u32;
                } else {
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
            }
        }
        let triangles_drawn: usize = shaded_tris.len();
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
            inv_fog_distance: 0.92 / quality.get_draw_distance().max(40.0),
            exposure_scale: *adapted_exposure,
            bloom_on,
            has_clustered_lights: active_local_lights > 0,
            probe_frame_generation: PROBE_SCRATCH_FRAME_GEN.fetch_add(1, Ordering::Relaxed),
            world_time_secs: world.get_world_time_secs(),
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
            let same_camera_pose: bool = probe_hist_valid
                && *prev_render_dims == (w_usize, h_usize)
                && *prev_rt_step == rt_step
                && *prev_probe_gw == gw
                && *prev_probe_gh == gh
                && prev_view_proj.get_elements() == matrix_value.get_elements();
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
                same_camera_pose,
                tile_px,
                tiles_x,
                sky_lut: sky_lut.as_slice(),
            };
            let depth_base: usize = depth_buffer.as_mut_ptr() as usize;
            let gtri_base: usize = g_tri_idx.as_mut_ptr() as usize;
            let probe_ptrs: RtProbeGridMutPtrs = rt_probes.mut_ptrs();
            let tile_grain: usize = 2;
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
            let clusters_shade_ref: Option<&LightClusterGrid3D> = if active_local_lights > 0 {
                Some(&*light_clusters)
            } else {
                None
            };
            let vsm_shade_ref: Option<&VirtualShadowMap> = if use_vsm {
                Some(&*virtual_shadow_map)
            } else {
                None
            };
            let shade_inputs: ShadeBandInputs<'_> = ShadeBandInputs {
                depth_buf: depth_buffer.as_slice(),
                g_tri_idx: g_tri_idx.as_slice(),
                shaded_tris: shaded_tris.as_slice(),
                smooth_tris: smooth_tris.as_slice(),
                principled_materials: principled_mats_slice,
                textures: textures_slice,
                area_lights: area_lights_slice,
                light_clusters: clusters_shade_ref,
                vsm: vsm_shade_ref,
                environment_ibl: environment_ibl_ref,
                use_agx_tonemap,
                raw_probes: rt_probes,
                wide_denoised_probes: rt_probes_wide_denoised,
                denoise_probes,
                denoise_gi_channels: rt_mode == RayTracingMode::FullPathTracedGi,
                static_bvh,
                dyn_instances,
                local_bvhs,
                bloom_row_bits: &bloom_row_bits,
                sky_lut: sky_lut.as_slice(),
                aces_lut: aces_lut.as_slice(),
            };
            let color_base: usize = color_buffer.as_mut_ptr() as usize;
            let luma_base: usize = luma_buffer.as_mut_ptr() as usize;
            let bloom_base: usize = bloom_a.as_mut_ptr() as usize;
            let bloom_total_len: usize = bloom_a.len();
            let shade_grain: usize = 8;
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
            let sample_stride: usize = (luma_len / 1024).max(1);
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
                let exp_delta: f32 = desired_exp - *adapted_exposure;
                let deadband: f32 = if static_tsr_converged { 0.04 } else { 0.015 };
                if exp_delta.abs() > deadband {
                    let adapt_rate: f32 = if !*has_prev_vp || prior_taa_acc < 3 {
                        0.75
                    } else {
                        AUTO_EXPOSURE_ADAPT_RATE
                    };
                    *adapted_exposure += exp_delta * adapt_rate;
                }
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
                    tsr_internal_scratch.reserve_exact(byte_len);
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
        let min_width: u32 = viewport_w.clamp(1, 240);
        let min_height: u32 = viewport_h.clamp(1, 144);
        let width_val: u32 = ((viewport_w as f32 * scale).round() as u32).max(min_width);
        let height_val: u32 = ((viewport_h as f32 * scale).round() as u32).max(min_height);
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
        self.render_world_interpolated_dispatch_into_pool(
            world,
            snapshots,
            alpha,
            viewport,
            quality,
            (target_pool.0, target_pool.1, false),
        )
    }

    /// Renders `world` at sub-native resolution using discontinuity-safe snapshot interpolation at `alpha` and reconstructs native TSR output into `target_pool`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `&mut World3D` - 3D world holding shared mesh library, lighting, and BVH acceleration structures.
    /// - `&DoubleBufferedSnapshot<World3DSnapshot>` - Immutable `(prev_state, curr_state)` snapshot buffer.
    /// - `f32` - Normalized interpolation alpha in `[0.0, 1.0]`.
    /// - `(u32, u32)` - Target native output `(width, height)` in pixels.
    /// - `&RenderQualityConfig` - Runtime quality settings controlling internal TSR scale.
    /// - `(&RenderBufferPool, u64)` - Bounded CPU output buffer pool and submission fence value.
    ///
    /// # Returns
    ///
    /// - `Option<PooledFrameLease>` - Rendered interpolated TSR frame lease, or `None` under pool backpressure.
    #[must_use]
    pub fn render_world_interpolated_tsr_into_pool(
        &mut self,
        world: &mut World3D,
        snapshots: &DoubleBufferedSnapshot<World3DSnapshot>,
        alpha: f32,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        target_pool: (&RenderBufferPool, u64),
    ) -> Option<PooledFrameLease> {
        self.render_world_interpolated_dispatch_into_pool(
            world,
            snapshots,
            alpha,
            viewport,
            quality,
            (target_pool.0, target_pool.1, true),
        )
    }

    /// Applies discontinuity-safe snapshot interpolation to `world`, invokes either native or TSR pooled rendering, and restores `world` state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable 3D renderer.
    /// - `&mut World3D` - 3D world updated temporarily during interpolated rendering.
    /// - `&DoubleBufferedSnapshot<World3DSnapshot>` - Immutable `(prev_state, curr_state)` snapshot buffer.
    /// - `f32` - Normalized interpolation alpha in `[0.0, 1.0]`.
    /// - `(u32, u32)` - Target viewport `(width, height)` in pixels.
    /// - `&RenderQualityConfig` - Runtime quality settings.
    /// - `(&RenderBufferPool, u64, bool)` - Output buffer pool, submission fence value, and whether to dispatch through TSR (`true`) or native (`false`).
    ///
    /// # Returns
    ///
    /// - `Option<PooledFrameLease>` - Rendered interpolated frame lease, or `None` under pool backpressure.
    #[must_use]
    fn render_world_interpolated_dispatch_into_pool(
        &mut self,
        world: &mut World3D,
        snapshots: &DoubleBufferedSnapshot<World3DSnapshot>,
        alpha: f32,
        viewport: (u32, u32),
        quality: &RenderQualityConfig,
        target_pool: (&RenderBufferPool, u64, bool),
    ) -> Option<PooledFrameLease> {
        let (viewport_w, viewport_h): (u32, u32) = viewport;
        let (pool, fence_id, use_tsr): (&RenderBufferPool, u64, bool) = target_pool;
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
        if saved_objs.capacity() < next_objs.len() {
            saved_objs.reserve(next_objs.len());
        }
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
        let result: Option<PooledFrameLease> = if use_tsr {
            self.render_world_tsr_into_pool(
                world,
                (viewport_w, viewport_h),
                quality,
                (pool, fence_id),
            )
        } else {
            self.render_world_into_pool(world, viewport_w, viewport_h, quality, pool, fence_id)
        };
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
        let dst_w: u32 = viewport_w.max(1);
        let dst_h: u32 = viewport_h.max(1);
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
        let eff_fov_rad: f32 = Camera3D::effective_vertical_fov_rad(cam.get_fov_deg(), aspect);
        let half_h: f32 = (eff_fov_rad * 0.5).tan();
        let half_w: f32 = half_h * aspect;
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
            jitter_offset: (0.0, 0.0),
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
        let dst_w: u32 = viewport_w.max(1);
        let dst_h: u32 = viewport_h.max(1);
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
        let target_hz: f32 = quality.get_target_fps().max(30.0);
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

    /// Clips a triangle against the camera near plane `w >= near_w` (Sutherland-Hodgman) while tracking original barycentric weights for exact attribute interpolation.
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
    /// - `([ClippedBaryVert; 6], usize)` - Packed output triangles with barycentric weights and valid triangle count (`0..=2`).
    #[must_use]
    fn clip_triangle_near_bary(
        vert0: ([f32; 4], Vec3),
        vert1: ([f32; 4], Vec3),
        vert2: ([f32; 4], Vec3),
        near_w: f32,
    ) -> ([ClippedBaryVert; 6], usize) {
        let zero_vert: ClippedBaryVert = ClippedBaryVert {
            clip_pos: [0.0; 4],
            world_pos: Vec3::zero(),
            bary: [0.0; 3],
        };
        let mut out_tris: [ClippedBaryVert; 6] = [zero_vert; 6];
        let input: [ClippedBaryVert; 3] = [
            ClippedBaryVert {
                clip_pos: vert0.0,
                world_pos: vert0.1,
                bary: [1.0, 0.0, 0.0],
            },
            ClippedBaryVert {
                clip_pos: vert1.0,
                world_pos: vert1.1,
                bary: [0.0, 1.0, 0.0],
            },
            ClippedBaryVert {
                clip_pos: vert2.0,
                world_pos: vert2.1,
                bary: [0.0, 0.0, 1.0],
            },
        ];
        let mut poly: [ClippedBaryVert; 4] = [zero_vert; 4];
        let mut count: usize = 0;
        for edge_idx in 0..3usize {
            let cur: ClippedBaryVert = input[edge_idx];
            let nxt: ClippedBaryVert = input[(edge_idx + 1) % 3];
            let cur_in: bool = cur.clip_pos[3] >= near_w;
            let nxt_in: bool = nxt.clip_pos[3] >= near_w;
            if cur_in && count < 4 {
                poly[count] = cur;
                count += 1;
            }
            if cur_in != nxt_in && count < 4 {
                let denom: f32 = nxt.clip_pos[3] - cur.clip_pos[3];
                let blend_factor: f32 = if denom.abs() > 1.0e-6 {
                    ((near_w - cur.clip_pos[3]) / denom).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                let interp_clip: [f32; 4] = [
                    cur.clip_pos[0] + (nxt.clip_pos[0] - cur.clip_pos[0]) * blend_factor,
                    cur.clip_pos[1] + (nxt.clip_pos[1] - cur.clip_pos[1]) * blend_factor,
                    cur.clip_pos[2] + (nxt.clip_pos[2] - cur.clip_pos[2]) * blend_factor,
                    near_w,
                ];
                let interp_world: Vec3 = cur.world_pos.lerp(nxt.world_pos, blend_factor);
                let interp_bary: [f32; 3] = [
                    cur.bary[0] + (nxt.bary[0] - cur.bary[0]) * blend_factor,
                    cur.bary[1] + (nxt.bary[1] - cur.bary[1]) * blend_factor,
                    cur.bary[2] + (nxt.bary[2] - cur.bary[2]) * blend_factor,
                ];
                poly[count] = ClippedBaryVert {
                    clip_pos: interp_clip,
                    world_pos: interp_world,
                    bary: interp_bary,
                };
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

    /// Samples an optional `TextureSlot3D` with `KHR_texture_transform` and isotropic trilinear mip selection.
    ///
    /// # Arguments
    ///
    /// - `Option<TextureSlot3D>` - Optional texture binding slot.
    /// - `([f32; 2], [f32; 2])` - Interpolated `(uv0, uv1)` coordinates.
    /// - `(f32, f32, f32)` - `(uv0_area, uv1_area, screen_area_px)` for mip LOD estimation.
    /// - `&[Texture2D3D]` - Scene texture pool.
    ///
    /// # Returns
    ///
    /// - `Option<[f32; 4]>` - Linear RGBA sample when the slot references a valid texture.
    #[must_use]
    fn sample_principled_slot(
        slot_opt: Option<TextureSlot3D>,
        uv_pair: ([f32; 2], [f32; 2]),
        area_terms: (f32, f32, f32),
        textures: &[Texture2D3D],
    ) -> Option<[f32; 4]> {
        let slot: TextureSlot3D = slot_opt?;
        let texture: &Texture2D3D = textures.get(slot.get_texture_index() as usize)?;
        let (uv0_coord, uv1_coord): ([f32; 2], [f32; 2]) = uv_pair;
        let (uv0_area, uv1_area, screen_area): (f32, f32, f32) = area_terms;
        let (raw_uv, uv_area): ([f32; 2], f32) = if slot.get_tex_coord() == 1 {
            (uv1_coord, uv1_area)
        } else {
            (uv0_coord, uv0_area)
        };
        let transformed_uv: Vec2 = slot
            .get_transform()
            .apply_uv(Vec2::new(raw_uv[0], raw_uv[1]));
        let tex_scale: Vec2 = slot.get_transform().get_scale();
        let scale_area: f32 = (tex_scale.get_x() * tex_scale.get_y()).abs().max(1.0e-4);
        let tex_pixels: f32 =
            (texture.get_width().max(1) as f32) * (texture.get_height().max(1) as f32);
        let texels_per_px: f32 = (uv_area * scale_area * tex_pixels) / screen_area.max(1.0);
        let mip_lod: f32 = if texels_per_px > 1.0 {
            0.5 * texels_per_px.log2()
        } else {
            0.0
        };
        Some(texture.sample_trilinear(transformed_uv.get_x(), transformed_uv.get_y(), mip_lod))
    }

    /// Evaluates the Estevez-Kulla Charlie sheen microfacet NDF and Ashikhmin visibility term.
    ///
    /// # Arguments
    ///
    /// - `f32` - Perceptual sheen roughness in `[0.07, 1.0]`.
    /// - `f32` - Clamped `N·H` cosine.
    /// - `f32` - Clamped `N·V` cosine.
    /// - `f32` - Clamped `N·L` cosine.
    ///
    /// # Returns
    ///
    /// - `f32` - Scalar Charlie sheen BRDF factor.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn eval_charlie_sheen(sheen_rough: f32, n_dot_h: f32, n_dot_v: f32, n_dot_l: f32) -> f32 {
        let clamped_r: f32 = sheen_rough.clamp(0.07, 1.0);
        let alpha_g: f32 = clamped_r * clamped_r;
        let inv_r: f32 = 1.0 / alpha_g.max(1.0e-4);
        let sin2_h: f32 = (1.0 - n_dot_h * n_dot_h).max(1.0e-4);
        let ndf_charlie: f32 = (2.0 + inv_r) * sin2_h.powf(inv_r * 0.5) / (2.0 * PI);
        let vis_ashikhmin: f32 = 1.0 / (4.0 * (n_dot_l + n_dot_v - n_dot_l * n_dot_v)).max(1.0e-3);
        (ndf_charlie * vis_ashikhmin).min(8.0)
    }

    /// Computes Snell refraction direction for unit incident vector `incident` and outward unit `normal` at IOR ratio `eta`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Unit incident vector pointing toward surface (`-view_dir`).
    /// - `Vec3` - Unit outward surface normal.
    /// - `f32` - Refractive index ratio `eta_i / eta_t`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit refracted direction (falls back to reflection on total internal reflection).
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn refract_unit_ray(incident: Vec3, normal: Vec3, eta: f32) -> Vec3 {
        let cos_i: f32 = (-incident.dot(normal)).clamp(-1.0, 1.0);
        let sin2_t: f32 = eta * eta * (1.0 - cos_i * cos_i).max(0.0);
        if sin2_t >= 1.0 {
            return incident.reflect(normal).normalize();
        }
        let cos_t: f32 = (1.0 - sin2_t).sqrt();
        incident
            .scale(eta)
            .add(normal.scale(eta * cos_i - cos_t))
            .normalize()
    }

    /// Encodes a display-referred linear RGB `[0..1]` color into exact sRGB `[u8; 4]` RGBA bytes.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Linear RGB color in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `[u8; 4]` - Opaque sRGB RGBA8 pixel.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn encode_srgb_rgba8(linear_rgb: Vec3) -> [u8; 4] {
        [
            linear_to_srgb_u8(linear_rgb.get_x()),
            linear_to_srgb_u8(linear_rgb.get_y()),
            linear_to_srgb_u8(linear_rgb.get_z()),
            255,
        ]
    }

    /// Shades a single deferred pixel with perspective-correct barycentric attribute interpolation and full Blender Principled BSDF parity (IOR/specular, clearcoat, Charlie sheen, transmission+volume, normal maps, 4-cascade CSM, clustered/area lights, IBL, AgX/ACES).
    ///
    /// # Arguments
    ///
    /// - `&DeferredFrameContext` - Per-frame camera, sun, exposure, and ray-tracing settings.
    /// - `&ShadeBandInputs<'_>` - Read-only scene textures, Principled materials, lights, CSM, IBL, and BVH references.
    /// - `&GShadeTri` - Precomputed legacy fallback material record.
    /// - `&GSmoothTri` - Perspective-correct per-vertex normal, tangent, UV, and color record.
    /// - `(usize, usize)` - Pixel coordinates `(pixel_x, pixel_y)`.
    /// - `(Vec3, Vec3, f32, Option<f32>)` - `(world_pos, raw_ray, linear_depth, probe_shadow_opt)` pixel geometry sample.
    ///
    /// # Returns
    ///
    /// - `[u8; 4]` - Tone-mapped sRGB RGBA8 output pixel.
    #[must_use]
    fn shade_pixel_principled_smooth(
        frame_context: &DeferredFrameContext,
        inputs: &ShadeBandInputs<'_>,
        tri: &GShadeTri,
        smooth_tri: &GSmoothTri,
        pixel_coords: (usize, usize),
        geom_sample: (Vec3, Vec3, f32, Option<f32>),
    ) -> [u8; 4] {
        let (pixel_x, pixel_y): (usize, usize) = pixel_coords;
        let (world_pos, raw_ray, linear_depth, probe_shadow_opt): (Vec3, Vec3, f32, Option<f32>) =
            geom_sample;
        let sample_x: f32 = (pixel_x as f32) + 0.5;
        let sample_y: f32 = (pixel_y as f32) + 0.5;
        let sx: [f32; 3] = smooth_tri.screen_x;
        let sy: [f32; 3] = smooth_tri.screen_y;
        let inv_area: f32 = smooth_tri.inv_area;
        let screen_w0: f32 = ((sx[1] - sample_x) * (sy[2] - sample_y)
            - (sy[1] - sample_y) * (sx[2] - sample_x))
            * inv_area;
        let screen_w1: f32 = ((sx[2] - sample_x) * (sy[0] - sample_y)
            - (sy[2] - sample_y) * (sx[0] - sample_x))
            * inv_area;
        let screen_w2: f32 = 1.0 - screen_w0 - screen_w1;
        let persp_0: f32 = screen_w0.max(0.0) * smooth_tri.inv_w[0];
        let persp_1: f32 = screen_w1.max(0.0) * smooth_tri.inv_w[1];
        let persp_2: f32 = screen_w2.max(0.0) * smooth_tri.inv_w[2];
        let inv_persp_sum: f32 = 1.0 / (persp_0 + persp_1 + persp_2).max(1.0e-9);
        let bary_0: f32 = persp_0 * inv_persp_sum;
        let bary_1: f32 = persp_1 * inv_persp_sum;
        let bary_2: f32 = persp_2 * inv_persp_sum;
        let view_dir: Vec3 = raw_ray.normalize().scale(-1.0);
        let raw_normal: Vec3 = smooth_tri.normals[0]
            .scale(bary_0)
            .add(smooth_tri.normals[1].scale(bary_1))
            .add(smooth_tri.normals[2].scale(bary_2));
        let mut geom_normal: Vec3 = if raw_normal.length_sq() > 1.0e-8 {
            raw_normal.normalize()
        } else {
            tri.shade_n
        };
        if smooth_tri.double_sided && geom_normal.dot(view_dir) < 0.0 {
            geom_normal = geom_normal.scale(-1.0);
        }
        let vcol_r: f32 = smooth_tri.color0[0][0] * bary_0
            + smooth_tri.color0[1][0] * bary_1
            + smooth_tri.color0[2][0] * bary_2;
        let vcol_g: f32 = smooth_tri.color0[0][1] * bary_0
            + smooth_tri.color0[1][1] * bary_1
            + smooth_tri.color0[2][1] * bary_2;
        let vcol_b: f32 = smooth_tri.color0[0][2] * bary_0
            + smooth_tri.color0[1][2] * bary_1
            + smooth_tri.color0[2][2] * bary_2;
        let vcol_a: f32 = smooth_tri.color0[0][3] * bary_0
            + smooth_tri.color0[1][3] * bary_1
            + smooth_tri.color0[2][3] * bary_2;
        let mat_opt: Option<&PrincipledMaterial3D> =
            if smooth_tri.principled_material_id != u32::MAX {
                inputs
                    .principled_materials
                    .get(smooth_tri.principled_material_id as usize)
            } else {
                None
            };
        let mut albedo: Vec3 = Vec3::new(
            tri.mat_base.get_x() * vcol_r,
            tri.mat_base.get_y() * vcol_g,
            tri.mat_base.get_z() * vcol_b,
        );
        let mut alpha_val: f32 = vcol_a;
        let mut metallic: f32 = tri.metallic.clamp(0.0, 1.0);
        let mut roughness: f32 = tri.alpha2.sqrt().sqrt().clamp(0.04, 1.0);
        let mut shade_normal: Vec3 = geom_normal;
        let mut coat_normal: Vec3 = geom_normal;
        let mut ao_factor: f32 = 1.0;
        let mut emissive_rgb: Vec3 = tri.mat_emissive;
        let mut ior_val: f32 = 1.5;
        let mut spec_factor: f32 = 1.0;
        let mut spec_color: Vec3 = Vec3::splat(1.0);
        let mut coat_weight: f32 = 0.0;
        let mut coat_rough: f32 = 0.04;
        let mut sheen_color: Vec3 = Vec3::zero();
        let mut sheen_rough: f32 = 0.5;
        let mut transmission: f32 = 0.0;
        let mut thickness: f32 = 0.0;
        let mut atten_dist: f32 = f32::INFINITY;
        let mut atten_color: Vec3 = Vec3::splat(1.0);
        let mut is_unlit: bool = false;
        let mut alpha_masked: bool = false;
        if let Some(pmat) = mat_opt {
            let raw_tangent: Vec3 = Vec3::new(
                smooth_tri.tangents[0][0] * bary_0
                    + smooth_tri.tangents[1][0] * bary_1
                    + smooth_tri.tangents[2][0] * bary_2,
                smooth_tri.tangents[0][1] * bary_0
                    + smooth_tri.tangents[1][1] * bary_1
                    + smooth_tri.tangents[2][1] * bary_2,
                smooth_tri.tangents[0][2] * bary_0
                    + smooth_tri.tangents[1][2] * bary_1
                    + smooth_tri.tangents[2][2] * bary_2,
            );
            let ortho_tangent: Vec3 =
                raw_tangent.sub(geom_normal.scale(raw_tangent.dot(geom_normal)));
            let tangent_dir: Vec3 = if ortho_tangent.length_sq() > 1.0e-6 {
                ortho_tangent.normalize()
            } else {
                let helper_axis: Vec3 = if geom_normal.get_y().abs() < 0.9 {
                    Vec3::new(0.0, 1.0, 0.0)
                } else {
                    Vec3::new(1.0, 0.0, 0.0)
                };
                helper_axis.cross(geom_normal).normalize()
            };
            let tan_sign: f32 = if smooth_tri.tangents[0][3] < 0.0 {
                -1.0
            } else {
                1.0
            };
            let bitangent_dir: Vec3 = geom_normal.cross(tangent_dir).scale(tan_sign);
            let uv0_interp: [f32; 2] = [
                smooth_tri.uv0[0][0] * bary_0
                    + smooth_tri.uv0[1][0] * bary_1
                    + smooth_tri.uv0[2][0] * bary_2,
                smooth_tri.uv0[0][1] * bary_0
                    + smooth_tri.uv0[1][1] * bary_1
                    + smooth_tri.uv0[2][1] * bary_2,
            ];
            let uv1_interp: [f32; 2] = [
                smooth_tri.uv1[0][0] * bary_0
                    + smooth_tri.uv1[1][0] * bary_1
                    + smooth_tri.uv1[2][0] * bary_2,
                smooth_tri.uv1[0][1] * bary_0
                    + smooth_tri.uv1[1][1] * bary_1
                    + smooth_tri.uv1[2][1] * bary_2,
            ];
            let screen_area_px: f32 = 0.5 / inv_area.abs().max(1.0e-8);
            let uv0_area: f32 = ((smooth_tri.uv0[1][0] - smooth_tri.uv0[0][0])
                * (smooth_tri.uv0[2][1] - smooth_tri.uv0[0][1])
                - (smooth_tri.uv0[1][1] - smooth_tri.uv0[0][1])
                    * (smooth_tri.uv0[2][0] - smooth_tri.uv0[0][0]))
                .abs()
                * 0.5;
            let uv1_area: f32 = ((smooth_tri.uv1[1][0] - smooth_tri.uv1[0][0])
                * (smooth_tri.uv1[2][1] - smooth_tri.uv1[0][1])
                - (smooth_tri.uv1[1][1] - smooth_tri.uv1[0][1])
                    * (smooth_tri.uv1[2][0] - smooth_tri.uv1[0][0]))
                .abs()
                * 0.5;
            let area_terms: (f32, f32, f32) = (uv0_area, uv1_area, screen_area_px);
            let uv_pair: ([f32; 2], [f32; 2]) = (uv0_interp, uv1_interp);
            let base_fac: [f32; 4] = pmat.get_base_color_factor();
            let base_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_base_color_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            albedo = Vec3::new(
                base_fac[0] * base_tex[0] * vcol_r,
                base_fac[1] * base_tex[1] * vcol_g,
                base_fac[2] * base_tex[2] * vcol_b,
            );
            alpha_val = base_fac[3] * base_tex[3] * vcol_a;
            if pmat.get_alpha_mode() == AlphaMode3D::Mask && alpha_val < pmat.get_alpha_cutoff() {
                alpha_masked = true;
            }
            is_unlit = pmat.get_unlit();
            let mr_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_metallic_roughness_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            metallic = (pmat.get_metallic_factor() * mr_tex[2]).clamp(0.0, 1.0);
            roughness = (pmat.get_roughness_factor() * mr_tex[1]).clamp(0.04, 1.0);
            if let Some(norm_tex) = Self::sample_principled_slot(
                pmat.try_get_normal_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            ) {
                let nscale: f32 = pmat.get_normal_scale();
                let ts_x: f32 = (norm_tex[0] * 2.0 - 1.0) * nscale;
                let ts_y: f32 = (norm_tex[1] * 2.0 - 1.0) * nscale;
                let ts_z: f32 = (norm_tex[2] * 2.0 - 1.0).max(0.05);
                let perturbed: Vec3 = tangent_dir
                    .scale(ts_x)
                    .add(bitangent_dir.scale(ts_y))
                    .add(geom_normal.scale(ts_z));
                if perturbed.length_sq() > 1.0e-8 {
                    shade_normal = perturbed.normalize();
                }
            }
            if let Some(occ_tex) = Self::sample_principled_slot(
                pmat.try_get_occlusion_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            ) {
                ao_factor =
                    (1.0 + pmat.get_occlusion_strength() * (occ_tex[0] - 1.0)).clamp(0.0, 1.0);
            }
            let em_fac: [f32; 3] = pmat.get_emissive_factor();
            let em_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_emissive_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            let em_str: f32 = pmat.get_emissive_strength().max(0.0);
            emissive_rgb = Vec3::new(
                em_fac[0] * em_tex[0] * em_str,
                em_fac[1] * em_tex[1] * em_str,
                em_fac[2] * em_tex[2] * em_str,
            );
            ior_val = pmat.get_ior().max(1.0);
            let sp_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_specular_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            spec_factor = (pmat.get_specular_factor() * sp_tex[3]).clamp(0.0, 1.0);
            let sp_col_fac: [f32; 3] = pmat.get_specular_color_factor();
            let sp_col_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_specular_color_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            spec_color = Vec3::new(
                sp_col_fac[0] * sp_col_tex[0],
                sp_col_fac[1] * sp_col_tex[1],
                sp_col_fac[2] * sp_col_tex[2],
            );
            let cc_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_clearcoat_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            coat_weight = (pmat.get_clearcoat_factor() * cc_tex[0]).clamp(0.0, 1.0);
            let cc_r_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_clearcoat_roughness_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            coat_rough = (pmat.get_clearcoat_roughness_factor() * cc_r_tex[1]).clamp(0.04, 1.0);
            if let Some(cc_norm_tex) = Self::sample_principled_slot(
                pmat.try_get_clearcoat_normal_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            ) {
                let cc_x: f32 = cc_norm_tex[0] * 2.0 - 1.0;
                let cc_y: f32 = cc_norm_tex[1] * 2.0 - 1.0;
                let cc_z: f32 = (cc_norm_tex[2] * 2.0 - 1.0).max(0.05);
                let cc_pert: Vec3 = tangent_dir
                    .scale(cc_x)
                    .add(bitangent_dir.scale(cc_y))
                    .add(geom_normal.scale(cc_z));
                if cc_pert.length_sq() > 1.0e-8 {
                    coat_normal = cc_pert.normalize();
                }
            }
            let sh_col_fac: [f32; 3] = pmat.get_sheen_color_factor();
            let sh_col_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_sheen_color_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            sheen_color = Vec3::new(
                sh_col_fac[0] * sh_col_tex[0],
                sh_col_fac[1] * sh_col_tex[1],
                sh_col_fac[2] * sh_col_tex[2],
            );
            let sh_r_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_sheen_roughness_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            sheen_rough = (pmat.get_sheen_roughness_factor() * sh_r_tex[3]).clamp(0.07, 1.0);
            let tr_tex: [f32; 4] = Self::sample_principled_slot(
                pmat.try_get_transmission_texture(),
                uv_pair,
                area_terms,
                inputs.textures,
            )
            .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            transmission =
                (pmat.get_transmission_factor() * tr_tex[0]).clamp(0.0, 1.0) * (1.0 - metallic);
            thickness = pmat.get_thickness_factor().max(0.0);
            atten_dist = pmat.get_attenuation_distance();
            atten_color = Vec3::from_array(pmat.get_attenuation_color());
        }
        if alpha_masked {
            let sky_hdr: Vec3 =
                Self::sample_sky_lut(inputs.sky_lut, raw_ray.normalize(), &frame_context.sun)
                    .scale(frame_context.exposure_scale);
            let sky_ldr: Vec3 = if inputs.use_agx_tonemap {
                agx_tonemap(sky_hdr)
            } else {
                aces_filmic_tonemap(sky_hdr)
            };
            return Self::encode_srgb_rgba8(sky_ldr);
        }
        if is_unlit {
            let unlit_hdr: Vec3 = albedo.scale(frame_context.exposure_scale);
            let unlit_ldr: Vec3 = if inputs.use_agx_tonemap {
                agx_tonemap(unlit_hdr)
            } else {
                aces_filmic_tonemap(unlit_hdr)
            };
            return Self::encode_srgb_rgba8(unlit_ldr);
        }
        let dielectric_f0_s: f32 = dielectric_f0_from_ior(ior_val);
        let dielectric_f0: Vec3 = Vec3::new(
            (dielectric_f0_s * spec_color.get_x()).min(1.0) * spec_factor,
            (dielectric_f0_s * spec_color.get_y()).min(1.0) * spec_factor,
            (dielectric_f0_s * spec_color.get_z()).min(1.0) * spec_factor,
        );
        let f0: Vec3 = dielectric_f0.lerp(albedo, metallic);
        let diffuse_albedo: Vec3 = albedo.scale((1.0 - metallic) * (1.0 - transmission));
        let alpha_rough: f32 = roughness * roughness;
        let alpha2: f32 = (alpha_rough * alpha_rough).max(1.0e-4);
        let n_dot_v: f32 = shade_normal.dot(view_dir).max(0.001);
        let sun_dir: Vec3 = frame_context.sun.get_direction();
        let sun_color: Vec3 = frame_context.sun.get_color();
        let sun_vis: f32 = if let Some(probe_sh) = probe_shadow_opt {
            probe_sh
        } else if let Some(vsm) = inputs.vsm {
            vsm.sample_visibility(world_pos, shade_normal, sun_dir)
        } else if frame_context.raytrace_mode != RayTracingMode::Off {
            let shadow_origin: Vec3 = world_pos.add(shade_normal.scale(0.05));
            let mut static_hint: u32 = u32::MAX;
            let mut dyn_hint: u32 = u32::MAX;
            if World3D::trace_any_shadow_with_instances(
                inputs.static_bvh,
                inputs.dyn_instances,
                inputs.local_bvhs,
                (shadow_origin, sun_dir, frame_context.inv_sun_dir),
                (0.04, 140.0),
                (&mut static_hint, &mut dyn_hint),
            ) {
                0.15
            } else {
                1.0
            }
        } else {
            1.0
        };
        let brdf_lut_sample: [f32; 2] = inputs
            .environment_ibl
            .map_or([0.82, 0.08], |ibl: &EnvironmentIbl3D| {
                ibl.sample_brdf_lut(n_dot_v, roughness)
            });
        let multi_scatter: Vec3 =
            kulla_conty_multiscatter_factor(f0, brdf_lut_sample[0] + brdf_lut_sample[1]);
        let n_dot_l: f32 = shade_normal.dot(sun_dir).max(0.0);
        let mut direct_rgb: Vec3 = Vec3::zero();
        if n_dot_l > 0.0 && sun_vis > 0.0 {
            let half_vec: Vec3 = sun_dir.add(view_dir).normalize();
            let n_dot_h: f32 = shade_normal.dot(half_vec).max(0.0);
            let v_dot_h: f32 = view_dir.dot(half_vec).clamp(0.0, 1.0);
            let ggx_den: f32 = n_dot_h * n_dot_h * (alpha2 - 1.0) + 1.0;
            let ggx_d: f32 = alpha2 / (PI * ggx_den * ggx_den).max(1.0e-5);
            let vis_v: f32 = n_dot_l * (n_dot_v * (n_dot_v - n_dot_v * alpha2) + alpha2).sqrt();
            let vis_l: f32 = n_dot_v * (n_dot_l * (n_dot_l - n_dot_l * alpha2) + alpha2).sqrt();
            let smith_vis: f32 = 0.5 / (vis_v + vis_l).max(1.0e-4);
            let om_vh: f32 = 1.0 - v_dot_h;
            let pow5_vh: f32 = om_vh * om_vh * om_vh * om_vh * om_vh;
            let fresnel_base: Vec3 = f0.add(Vec3::splat(1.0).sub(f0).scale(pow5_vh));
            let base_spec: Vec3 = fresnel_base.mul(multi_scatter).scale(ggx_d * smith_vis);
            let base_diff: Vec3 = diffuse_albedo
                .mul(Vec3::splat(1.0).sub(fresnel_base))
                .scale(1.0 / PI);
            let mut layer_brdf: Vec3 = base_diff.add(base_spec);
            let max_sheen: f32 = sheen_color
                .get_x()
                .max(sheen_color.get_y())
                .max(sheen_color.get_z());
            if max_sheen > 1.0e-4 {
                let sheen_brdf: f32 =
                    Self::eval_charlie_sheen(sheen_rough, n_dot_h, n_dot_v, n_dot_l);
                let sheen_atten: f32 = (1.0 - max_sheen * 0.25).clamp(0.25, 1.0);
                layer_brdf = layer_brdf
                    .scale(sheen_atten)
                    .add(sheen_color.scale(sheen_brdf));
            }
            if coat_weight > 1.0e-4 {
                let cc_nl: f32 = coat_normal.dot(sun_dir).max(0.0);
                let cc_nh: f32 = coat_normal.dot(half_vec).max(0.0);
                let cc_a: f32 = coat_rough * coat_rough;
                let cc_a2: f32 = (cc_a * cc_a).max(1.0e-4);
                let cc_den: f32 = cc_nh * cc_nh * (cc_a2 - 1.0) + 1.0;
                let cc_d: f32 = cc_a2 / (PI * cc_den * cc_den).max(1.0e-5);
                let cc_vis: f32 = 0.25 / (v_dot_h * v_dot_h).max(0.04);
                let f_coat: f32 = 0.04 + 0.96 * pow5_vh;
                let coat_spec: f32 = (cc_d * cc_vis * f_coat * coat_weight).min(12.0);
                let coat_atten: f32 = (1.0 - coat_weight * f_coat).clamp(0.0, 1.0);
                layer_brdf = layer_brdf.scale(coat_atten).add(Vec3::splat(
                    coat_spec * (cc_nl / n_dot_l.max(1.0e-4)).min(1.5),
                ));
            }
            direct_rgb = layer_brdf.mul(sun_color).scale(n_dot_l * sun_vis);
        }
        let mut local_rgb: Vec3 = Vec3::zero();
        if let Some(clusters) = inputs.light_clusters {
            let screen_u: f32 = sample_x * frame_context.inv_width;
            let screen_v: f32 = sample_y * frame_context.inv_height;
            local_rgb = clusters.evaluate_pixel(
                world_pos,
                shade_normal,
                view_dir,
                (albedo, f0, alpha2, (1.0 - metallic) * (1.0 - transmission)),
                (screen_u, screen_v, linear_depth),
            );
        }
        for area_light in inputs.area_lights.iter() {
            local_rgb = local_rgb.add(area_light.evaluate_pbr(
                world_pos,
                shade_normal,
                view_dir,
                (
                    albedo,
                    f0,
                    roughness,
                    (1.0 - metallic) * (1.0 - transmission),
                ),
            ));
        }
        let refl_dir: Vec3 = view_dir.scale(-1.0).reflect(shade_normal).normalize();
        let om_nv: f32 = (1.0 - n_dot_v).clamp(0.0, 1.0);
        let pow5_nv: f32 = om_nv * om_nv * om_nv * om_nv * om_nv;
        let max_smooth_f0: Vec3 = Vec3::new(
            (1.0 - roughness).max(f0.get_x()),
            (1.0 - roughness).max(f0.get_y()),
            (1.0 - roughness).max(f0.get_z()),
        );
        let fresnel_ibl: Vec3 = f0.add(max_smooth_f0.sub(f0).scale(pow5_nv));
        let mut ibl_rgb: Vec3 = if let Some(ibl) = inputs.environment_ibl {
            let irradiance: Vec3 = ibl.evaluate_sh_diffuse(shade_normal);
            let prefiltered: Vec3 = ibl.sample_specular_octahedral(refl_dir, roughness);
            let ibl_diff: Vec3 = irradiance
                .mul(diffuse_albedo)
                .mul(Vec3::splat(1.0).sub(fresnel_ibl));
            let ibl_spec: Vec3 = prefiltered
                .mul(
                    f0.scale(brdf_lut_sample[0])
                        .add(Vec3::splat(brdf_lut_sample[1])),
                )
                .mul(multi_scatter);
            let mut combined_ibl: Vec3 = ibl_diff.add(ibl_spec);
            if coat_weight > 1.0e-4 {
                let cc_nv: f32 = coat_normal.dot(view_dir).max(0.001);
                let cc_om: f32 = (1.0 - cc_nv).clamp(0.0, 1.0);
                let f_coat_v: f32 = 0.04 + 0.96 * cc_om * cc_om * cc_om * cc_om * cc_om;
                let cc_refl: Vec3 = view_dir.scale(-1.0).reflect(coat_normal).normalize();
                let cc_pref: Vec3 = ibl.sample_specular_octahedral(cc_refl, coat_rough);
                combined_ibl = combined_ibl
                    .scale(1.0 - coat_weight * f_coat_v)
                    .add(cc_pref.scale(coat_weight * f_coat_v));
            }
            combined_ibl.scale(ao_factor)
        } else {
            let sky_hemi: Vec3 = frame_context.sun.get_sky_horizon().lerp(
                frame_context.sun.get_sky_zenith(),
                (shade_normal.get_y() * 0.5 + 0.5).clamp(0.0, 1.0),
            );
            let sky_spec: Vec3 = Self::sample_sky_lut(inputs.sky_lut, refl_dir, &frame_context.sun);
            let hemi_diff: Vec3 = sky_hemi
                .mul(diffuse_albedo)
                .mul(Vec3::splat(1.0).sub(fresnel_ibl))
                .scale(0.45);
            let hemi_spec: Vec3 = sky_spec
                .mul(fresnel_ibl)
                .mul(multi_scatter)
                .scale((1.0 - roughness * 0.65).clamp(0.15, 1.0));
            hemi_diff.add(hemi_spec).scale(ao_factor)
        };
        if sheen_color.length_sq() > 1.0e-6 {
            let sheen_grazing: f32 = pow5_nv * (0.35 + 0.65 * sheen_rough);
            ibl_rgb = ibl_rgb.add(sheen_color.scale(sheen_grazing * 0.45 * ao_factor));
        }
        let transmitted_rgb: Vec3 = if transmission > 1.0e-4 {
            let refr_dir: Vec3 =
                Self::refract_unit_ray(view_dir.scale(-1.0), shade_normal, 1.0 / ior_val);
            let bg_radiance: Vec3 = if let Some(ibl) = inputs.environment_ibl {
                ibl.sample_specular_octahedral(refr_dir, roughness)
            } else {
                Self::sample_sky_lut(inputs.sky_lut, refr_dir, &frame_context.sun)
            };
            let beer_atten: Vec3 =
                if thickness > 1.0e-4 && atten_dist.is_finite() && atten_dist > 1.0e-4 {
                    let sigma_r: f32 = -(atten_color.get_x().clamp(1.0e-4, 1.0)).ln() / atten_dist;
                    let sigma_g: f32 = -(atten_color.get_y().clamp(1.0e-4, 1.0)).ln() / atten_dist;
                    let sigma_b: f32 = -(atten_color.get_z().clamp(1.0e-4, 1.0)).ln() / atten_dist;
                    Vec3::new(
                        (-sigma_r * thickness).exp(),
                        (-sigma_g * thickness).exp(),
                        (-sigma_b * thickness).exp(),
                    )
                } else {
                    Vec3::splat(1.0)
                };
            bg_radiance
                .mul(albedo)
                .mul(beer_atten)
                .mul(Vec3::splat(1.0).sub(fresnel_ibl))
                .scale(transmission)
        } else {
            Vec3::zero()
        };
        let _alpha_blend_guard: f32 = alpha_val;
        let hdr_rgb: Vec3 = direct_rgb
            .add(local_rgb)
            .add(ibl_rgb)
            .add(transmitted_rgb)
            .add(emissive_rgb)
            .scale(frame_context.exposure_scale);
        if !inputs.use_agx_tonemap {
            return Self::lut_aces3d_rgba8(inputs.aces_lut, hdr_rgb);
        }
        Self::encode_srgb_rgba8(agx_tonemap(hdr_rgb))
    }
}
