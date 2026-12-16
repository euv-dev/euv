use super::*;

#[cfg(any(target_os = "macos", target_os = "ios"))]
unsafe extern "C" {
    /// Sets the Apple Darwin Quality-of-Service class of the calling pthread so background resource workers never preempt the UI render thread.
    ///
    /// # Arguments
    ///
    /// - `u32` - Darwin `qos_class_t` identifier (`QOS_CLASS_UTILITY` or `QOS_CLASS_BACKGROUND`).
    /// - `i32` - Relative priority offset within the QoS class (`0` default).
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success, or POSIX error code on failure.
    fn pthread_set_qos_class_self_np(qos_class: u32, relative_priority: i32) -> i32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Returns the Win32 pseudo-handle of the calling thread.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Calling thread pseudo-handle.
    fn GetCurrentThread() -> *mut c_void;

    /// Lowers the Win32 scheduling priority of `h_thread` so background resource workers cannot starve UI frames.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target thread handle.
    /// - `i32` - Win32 thread priority constant.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn SetThreadPriority(h_thread: *mut c_void, n_priority: i32) -> i32;
}

/// Computes the recommended bounded worker count for [`ResourceIsolationPool`] given `total_cpus`, always reserving physical cores for the UI render pipeline.
///
/// # Arguments
///
/// - `usize` - Total logical CPU count reported by the OS.
///
/// # Returns
///
/// - `usize` - Safe background worker count in `1..=RESOURCE_ISOLATION_MAX_WORKERS`.
#[must_use]
pub(crate) fn recommended_background_worker_count(total_cpus: usize) -> usize {
    if total_cpus <= 4 {
        1
    } else if total_cpus <= 8 {
        2
    } else {
        (total_cpus / 3).clamp(2, RESOURCE_ISOLATION_MAX_WORKERS)
    }
}

/// Lowers the OS scheduling priority / QoS of the calling background resource worker thread so heavy audio, media, or file I/O cannot preempt UI rendering.
///
/// # Arguments
///
/// - `ResourcePriority` - Target background workload priority tier.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn apply_background_thread_qos(priority: ResourcePriority) {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        let qos: u32 = match priority {
            ResourcePriority::Background => DARWIN_QOS_CLASS_BACKGROUND,
            ResourcePriority::Media | ResourcePriority::Interactive => DARWIN_QOS_CLASS_UTILITY,
        };
        // SAFETY: `pthread_set_qos_class_self_np` only adjusts the calling thread's QoS class with valid Darwin constants.
        let _: i32 = unsafe { pthread_set_qos_class_self_np(qos, 0) };
    }
    #[cfg(windows)]
    {
        let level: i32 = match priority {
            ResourcePriority::Background => WIN32_THREAD_PRIORITY_LOWEST,
            ResourcePriority::Media | ResourcePriority::Interactive => {
                WIN32_THREAD_PRIORITY_BELOW_NORMAL
            }
        };
        // SAFETY: `GetCurrentThread` and `SetThreadPriority` operate strictly on the calling OS thread.
        let _: i32 = unsafe { SetThreadPriority(GetCurrentThread(), level) };
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", windows)))]
    {
        let _: ResourcePriority = priority;
    }
}

/// Acquires the Tokio `Mutex` protecting `ResourceQueueState` without panicking on a `CurrentThread` runtime.
///
/// # Arguments
///
/// - `&Mutex<ResourceQueueState>` - Target prioritized queue lock.
///
/// # Returns
///
/// - `Option<MutexGuard<'_, ResourceQueueState>>` - Acquired queue lock guard, or `None` if bounded spin contention expired.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn lock_resource_queue(
    lock: &Mutex<ResourceQueueState>,
) -> Option<MutexGuard<'_, ResourceQueueState>> {
    if let Ok(guard) = lock.try_lock() {
        return Some(guard);
    }
    match Handle::try_current() {
        Ok(handle) if handle.runtime_flavor() == RuntimeFlavor::MultiThread => {
            Some(block_in_place(|| lock.blocking_lock()))
        }
        Ok(_) => {
            for _ in 0..SAFE_RWLOCK_CURRENT_THREAD_MAX_ATTEMPTS {
                if let Ok(guard) = lock.try_lock() {
                    return Some(guard);
                }
                yield_now();
                sleep(Duration::from_micros(SAFE_RWLOCK_CURRENT_THREAD_BACKOFF_US));
            }
            None
        }
        Err(_) => Some(lock.blocking_lock()),
    }
}

/// Pops the highest-priority pending job from `shared`, returning `None` when all queues are empty.
///
/// # Arguments
///
/// - `&ResourcePoolShared` - Shared pool queue state.
///
/// # Returns
///
/// - `Option<(ResourcePriority, ResourceJob)>` - Next job and its priority tier, if any.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn pop_next_resource_job(
    shared: &ResourcePoolShared,
) -> Option<(ResourcePriority, ResourceJob)> {
    let mut guard: MutexGuard<'_, ResourceQueueState> = lock_resource_queue(&shared.queues)?;
    if let Some(job) = guard.interactive.pop_front() {
        return Some((ResourcePriority::Interactive, job));
    }
    if let Some(job) = guard.media.pop_front() {
        return Some((ResourcePriority::Media, job));
    }
    guard
        .background
        .pop_front()
        .map(|job: ResourceJob| (ResourcePriority::Background, job))
}

/// Runs one persistent low-priority background resource worker loop until `shared.shutdown` is signaled and queues drain.
///
/// # Arguments
///
/// - `Arc<ResourcePoolShared>` - Shared prioritized task queue and shutdown telemetry.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_resource_worker_loop(shared: Arc<ResourcePoolShared>) {
    apply_background_thread_qos(ResourcePriority::Media);
    loop {
        if let Some((priority, job)) = pop_next_resource_job(&shared) {
            apply_background_thread_qos(priority);
            let _: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(job));
            let _: u64 = shared.completed.fetch_add(1, Ordering::AcqRel);
            let _: usize = shared.in_flight.fetch_sub(1, Ordering::AcqRel);
            continue;
        }
        if shared.shutdown.load(Ordering::Acquire) {
            break;
        }
        if let Some(mut guard) = lock_resource_queue(&shared.queues) {
            let has_work: bool = !guard.interactive.is_empty()
                || !guard.media.is_empty()
                || !guard.background.is_empty();
            if has_work {
                continue;
            }
            if shared.shutdown.load(Ordering::Acquire) {
                break;
            }
            guard.parked_workers.push(current());
        }
        park_timeout(Duration::from_millis(RESOURCE_WORKER_PARK_TIMEOUT_MS));
    }
}
