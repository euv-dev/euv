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
    let work: &CallbackFn = unsafe { &*(ctx_ptr as *const CallbackFn) };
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
    let mut live_slots: [usize; ENGINE3D_WORKER_MAX_THREADS] = [0; ENGINE3D_WORKER_MAX_THREADS];
    let mut live_count: usize = 0;
    for (slot_idx, handle) in pool.handles.iter().enumerate() {
        if pool.shared.slots[slot_idx].alive.load(Ordering::Acquire) != 0 && !handle.is_finished() {
            live_slots[live_count] = slot_idx;
            live_count += 1;
        }
    }
    let dispatch_workers: usize = live_count.min(total_chunks.saturating_sub(1));
    if dispatch_workers == 0 {
        work(0, total_items);
        return;
    }
    let job: Engine3dJob = Engine3dJob {
        trampoline: invoke_engine3d_chunk::<CallbackFn>,
        ctx_ptr: (&raw const work) as usize,
        total_items,
        chunk_size: grain,
        total_chunks,
        dispatch_workers,
        caller_parked: AtomicUsize::new(0),
        caller_thread: current(),
        next_chunk: AlignedAtomicUsize {
            value: AtomicUsize::new(0),
        },
        workers_done: AlignedAtomicUsize {
            value: AtomicUsize::new(0),
        },
    };
    let shared: &Engine3dPoolShared = &pool.shared;
    shared
        .active_job
        .store((&raw const job) as usize, Ordering::Release);
    for &slot_idx in &live_slots[..dispatch_workers] {
        let slot: &Engine3dWorkerSlot = &shared.slots[slot_idx];
        let next_epoch: usize = slot.epoch.load(Ordering::Relaxed).wrapping_add(1);
        slot.epoch.store(next_epoch, Ordering::SeqCst);
        if slot.parked.load(Ordering::SeqCst) != 0
            && let Some(worker_handle) = pool.handles.get(slot_idx)
        {
            worker_handle.thread().unpark();
        }
    }
    let caller_result: Result<(), Box<dyn Any + Send>> =
        catch_unwind(AssertUnwindSafe(|| run_engine3d_job_loop(&job)));
    let mut caller_spins: u32 = 0;
    while job.workers_done.value.load(Ordering::Acquire) < dispatch_workers {
        if caller_spins < ENGINE3D_CALLER_SPIN_LIMIT {
            caller_spins += 1;
            spin_loop();
            continue;
        }
        job.caller_parked.store(1, Ordering::SeqCst);
        if job.workers_done.value.load(Ordering::SeqCst) < dispatch_workers {
            park_timeout(Duration::from_micros(ENGINE3D_POOL_POLL_INTERVAL_US));
        }
        job.caller_parked.store(0, Ordering::Relaxed);
    }
    shared.active_job.store(0, Ordering::Release);
    if let Err(payload) = caller_result {
        resume_unwind(payload);
    }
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
