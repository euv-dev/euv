#[cfg(not(target_arch = "wasm32"))]
use super::*;

#[cfg(target_os = "macos")]
unsafe extern "C" {
    /// Elevates the calling Darwin thread's quality-of-service class for real-time 3D rendering.
    ///
    /// # Arguments
    ///
    /// - `u32` - A 32-bit unsigned integer (`u32`).
    /// - `i32` - A 32-bit signed integer (`i32`).
    ///
    /// # Returns
    ///
    /// - `i32` - A 32-bit signed integer.
    fn pthread_set_qos_class_self_np(qos_class: u32, relative_priority: i32) -> i32;
}

/// Elevates the calling 3D render worker thread to interactive QoS on macOS so XNU prioritizes P-cores over background tasks.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn elevate_engine3d_worker_qos() {
    #[cfg(target_os = "macos")]
    {
        // SAFETY: `pthread_set_qos_class_self_np` operates strictly on the calling thread with standard `QOS_CLASS_USER_INTERACTIVE` (`0x21`).
        let _: i32 = unsafe { pthread_set_qos_class_self_np(MACOS_QOS_CLASS_USER_INTERACTIVE, 0) };
    }
}

/// Returns the process-wide persistent 3D worker pool, lazily spawning warm worker threads once.
///
/// # Returns
///
/// - `&'static Engine3dWorkerPool` - Shared persistent worker pool reference.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn global_engine3d_pool() -> &'static Engine3dWorkerPool {
    ENGINE3D_WORKER_POOL.get_or_init(Engine3dWorkerPool::new)
}

/// Executes dynamic work-stealing chunks for `job` until all chunks are claimed.
///
/// # Arguments
///
/// - `&Engine3dJob` - Caller-pinned parallel chunk job descriptor.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_engine3d_job_loop(job: &Engine3dJob) {
    loop {
        let chunk_idx: usize = job.next_chunk.value.fetch_add(1, Ordering::Relaxed);
        if chunk_idx >= job.total_chunks {
            break;
        }
        let start: usize = chunk_idx * job.chunk_size;
        let end: usize = (start + job.chunk_size).min(job.total_items);
        if start < end {
            (job.trampoline)(job.ctx_ptr, start, end);
        }
    }
}

/// Type-erased trampoline invoking `F(start, end)` on a claimed range `[start, end)`.
///
/// # Arguments
///
/// - `usize` - Type-erased `&F` pointer address.
/// - `usize` - Inclusive start row/item index.
/// - `usize` - Exclusive end row/item index.
#[cfg(not(target_arch = "wasm32"))]
fn invoke_engine3d_chunk<CallbackFn>(ctx_ptr: usize, start: usize, end: usize)
where
    CallbackFn: Fn(usize, usize) + Sync,
{
    let work: &CallbackFn = unsafe { RawAddr::ref_from_addr::<CallbackFn>(ctx_ptr) };
    work(start, end);
}

/// Dispatches disjoint index ranges `[start, end)` across a supplied `Engine3dWorkerPool`.
///
/// # Arguments
///
/// - `&Engine3dWorkerPool` - Target 3D worker pool instance.
/// - `usize` - Total item count (e.g., tiles or rows).
/// - `usize` - Minimum chunk granularity per worker claim.
/// - `CallbackFn` - Thread-safe range worker closure receiving `(start_idx, end_idx)`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn parallel_for_ranges_on_pool<CallbackFn>(
    pool: &Engine3dWorkerPool,
    total_items: usize,
    chunk_size: usize,
    work: CallbackFn,
) where
    CallbackFn: Fn(usize, usize) + Sync,
{
    if total_items == 0 {
        return;
    }
    let grain: usize = chunk_size.max(1);
    let total_chunks: usize = total_items.div_ceil(grain);
    if pool.worker_count == 0 || total_chunks <= 1 {
        work(0, total_items);
        return;
    }
    let Ok(_dispatch_guard) = pool.dispatch_lock.try_write() else {
        work(0, total_items);
        return;
    };
    let mut live_slots: StackBuf<usize, ENGINE3D_WORKER_MAX_THREADS> = StackBuf::new();
    for (slot_idx, handle) in pool.handles.iter().enumerate() {
        if pool.shared.slots[slot_idx].alive.load(Ordering::Acquire) != 0 && !handle.is_finished() {
            let _: Result<(), usize> = live_slots.try_push(slot_idx);
        }
    }
    let live_slice: &[usize] = live_slots.as_slice();
    let dispatch_workers: usize = live_slice.len().min(total_chunks.saturating_sub(1));
    if dispatch_workers == 0 {
        work(0, total_items);
        return;
    }
    let job: Engine3dJob = Engine3dJob {
        trampoline: invoke_engine3d_chunk::<CallbackFn>,
        ctx_ptr: RawAddr::addr_from_ref(&work),
        total_items,
        chunk_size: grain,
        total_chunks,
        caller_thread: current(),
        completion: AlignedAtomicUsize {
            value: AtomicUsize::new(dispatch_workers),
        },
        next_chunk: AlignedAtomicUsize {
            value: AtomicUsize::new(0),
        },
    };
    let shared: &Engine3dPoolShared = &pool.shared;
    let job_ptr: usize = RawAddr::addr_from_ref(&job);
    for &slot_idx in &live_slice[..dispatch_workers] {
        let slot: &Engine3dWorkerSlot = &shared.slots[slot_idx];
        slot.pending.store(job_ptr, Ordering::SeqCst);
        if !slot.spinning.load(Ordering::SeqCst) {
            pool.handles[slot_idx].thread().unpark();
        }
    }
    let mut secondary: Vec<Box<dyn Any + Send>> = Vec::new();
    let cleanup_guard: Engine3dDispatchCleanup<'_> = Engine3dDispatchCleanup {
        shared,
        job: &job,
        dispatched_slots: &live_slice[..dispatch_workers],
    };
    let Err(primary) = catch_unwind(AssertUnwindSafe(|| run_engine3d_job_loop(&job))) else {
        return;
    };
    loop {
        let chunk_idx: usize = job.next_chunk.value.fetch_add(1, Ordering::Relaxed);
        if chunk_idx >= job.total_chunks {
            break;
        }
        let start: usize = chunk_idx * job.chunk_size;
        let end: usize = start.saturating_add(job.chunk_size).min(job.total_items);
        if start < end
            && let Err(payload) = catch_unwind(AssertUnwindSafe(|| {
                (job.trampoline)(job.ctx_ptr, start, end);
            }))
        {
            secondary.push(payload);
        }
    }
    drop(cleanup_guard);
    if !secondary.is_empty() {
        let _: io::Result<()> = writeln!(
            io::stderr(),
            "{}{}",
            ENGINE3D_SECONDARY_PANIC_REPORT,
            secondary.len()
        );
    }
    for payload in secondary {
        if let Err(nested) = catch_unwind(AssertUnwindSafe(|| drop(payload)))
            && !nested.is::<String>()
            && !nested.is::<&'static str>()
        {
            // A destructor can itself panic with a payload whose destructor panics again.
            let _: &'static mut (dyn Any + Send) = Box::leak(nested);
        }
    }
    resume_unwind(primary);
}

/// Maps a claim of whole shade bands to bottom-first rows, keeping the partial band at the bottom.
///
/// # Arguments
///
/// - `usize` - Render height in pixels.
/// - `usize` - Positive row count per band, aligned to four pixels per bloom row.
/// - `(usize, usize)` - Half-open range of band indices within the dispatch.
///
/// # Returns
///
/// - `(usize, usize)` - Disjoint half-open source and output row range.
#[must_use]
pub(crate) fn foreground_shade_rows(
    height: usize,
    grain: usize,
    claim: (usize, usize),
) -> (usize, usize) {
    let bands: usize = height.div_ceil(grain);
    let (first, end): (usize, usize) = claim;
    ((bands - end) * grain, ((bands - first) * grain).min(height))
}

/// Dispatches disjoint index ranges `[start, end)` across the persistent warm 3D thread pool (zero thread creation per frame).
///
/// # Arguments
///
/// - `usize` - Total item count (e.g., tiles or rows).
/// - `usize` - Minimum chunk granularity per worker claim.
/// - `CallbackFn` - Thread-safe range worker closure receiving `(start_idx, end_idx)`.
pub(crate) fn parallel_for_ranges<CallbackFn>(
    total_items: usize,
    chunk_size: usize,
    work: CallbackFn,
) where
    CallbackFn: Fn(usize, usize) + Sync,
{
    if total_items == 0 {
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        parallel_for_ranges_on_pool(global_engine3d_pool(), total_items, chunk_size, work);
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _: usize = chunk_size;
        work(0, total_items);
    }
}
