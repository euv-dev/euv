use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn join_worker_pool_tester(tester: JoinHandle<()>) {
    let (joined_tx, joined_rx): (mpsc::Sender<bool>, mpsc::Receiver<bool>) = mpsc::channel();
    let _joiner: JoinHandle<()> = thread::spawn(move || {
        let joined_ok: bool = tester.join().is_ok();
        let _: Result<(), mpsc::SendError<bool>> = joined_tx.send(joined_ok);
    });
    let joined: Result<bool, mpsc::RecvTimeoutError> =
        joined_rx.recv_timeout(Duration::from_secs(5));
    assert_eq!(
        joined,
        Ok(true),
        "worker pool tester must join successfully within five seconds"
    );
}

#[test]
fn foreground_first_shading_partitions_pixels_and_bloom_rows_exactly_once() {
    for height in [
        1_usize, 3, 4, 7, 8, 9, 15, 16, 17, 143, 450, 600, 601, 1080, 2160,
    ] {
        for grain in [4_usize, 8] {
            let bands: usize = height.div_ceil(grain);
            assert_eq!(
                foreground_shade_rows(height, grain, (0, bands)),
                (0, height)
            );
            for batch in [1_usize, 2, 7, 31] {
                let mut expected_end: usize = height;
                let mut bloom_end: usize = height.div_ceil(4);
                for first in (0..bands).step_by(batch) {
                    let end: usize = (first + batch).min(bands);
                    let (y0, y1): (usize, usize) =
                        foreground_shade_rows(height, grain, (first, end));
                    assert!(y0 < y1 && y1 <= height);
                    assert_eq!(y1, expected_end);
                    assert_eq!(y0 % grain, 0);
                    assert_eq!(y1.div_ceil(4), bloom_end);
                    expected_end = y0;
                    bloom_end = y0 / 4;
                }
                assert_eq!((expected_end, bloom_end), (0, 0));
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn worker_pool_last_worker_observes_waiter_in_the_completion_word() {
    let pool: EngineWorkerPool = EngineWorkerPool::with_total_threads(2);
    pool.set_spin_active(false);
    let worker_entered: AtomicBool = AtomicBool::new(false);
    let observed: AtomicBool = AtomicBool::new(false);
    let visits: AtomicUsize = AtomicUsize::new(0);
    pool.parallel_for_chunks(2, 1, |_: usize, _: usize, lane: usize| {
        let deadline: Instant = Instant::now() + Duration::from_secs(2);
        if lane == 0 {
            while !worker_entered.load(Ordering::Acquire) {
                assert!(Instant::now() < deadline);
                yield_now();
            }
        } else {
            worker_entered.store(true, Ordering::Release);
            let ptr: usize = pool.shared.active_job.load(Ordering::Acquire);
            assert_ne!(ptr, 0);
            let job: &EngineDispatchJob = unsafe { &*(ptr as *const EngineDispatchJob) };
            while Instant::now() < deadline {
                let completion: usize = job.workers_done.load(Ordering::Acquire);
                if completion & (1_usize << (usize::BITS - 1)) != 0 {
                    observed.store(true, Ordering::Release);
                    break;
                }
                yield_now();
            }
        }
        let _: usize = visits.fetch_add(1, Ordering::Relaxed);
    });
    assert_eq!(visits.load(Ordering::Acquire), 2);
    assert_eq!(pool.shared.active_job.load(Ordering::Acquire), 0);
    assert!(observed.load(Ordering::Acquire));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn worker_pool_rapid_idle_dispatch_visits_every_item_exactly_once() {
    let pool: EngineWorkerPool = EngineWorkerPool::with_total_threads(4);
    pool.set_spin_active(false);
    for _round in 0..256_usize {
        let visits: Arc<Vec<AtomicUsize>> =
            Arc::new((0..128_usize).map(|_: usize| AtomicUsize::new(0)).collect());
        let worker_visits: Arc<Vec<AtomicUsize>> = Arc::clone(&visits);
        pool.parallel_for_chunks(128, 1, |start: usize, end: usize, _lane: usize| {
            for index in start..end {
                worker_visits[index].fetch_add(1, Ordering::AcqRel);
            }
        });
        for counter in visits.iter() {
            assert_eq!(counter.load(Ordering::Acquire), 1);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn worker_pool_panic_completes_dispatch_and_later_dispatches_use_live_workers() {
    let (done_tx, done_rx): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
    let tester: JoinHandle<()> = thread::spawn(move || {
        let pool: EngineWorkerPool = EngineWorkerPool::with_total_threads(4);
        pool.set_spin_active(false);
        let worker_panicked: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let panic_flag: Arc<AtomicBool> = Arc::clone(&worker_panicked);
        pool.parallel_for_chunks(64, 32, |_start: usize, _end: usize, lane: usize| {
            if lane == 0 {
                let deadline: Instant = Instant::now() + Duration::from_secs(2);
                while !panic_flag.load(Ordering::Acquire) {
                    assert!(Instant::now() < deadline);
                    yield_now();
                }
            } else if !panic_flag.swap(true, Ordering::AcqRel) {
                panic!("injected worker panic");
            }
        });
        assert!(worker_panicked.load(Ordering::Acquire));
        let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let later_visits: Arc<AtomicUsize> = Arc::clone(&visits);
        pool.parallel_for_chunks(256, 1, |_start: usize, _end: usize, _lane: usize| {
            later_visits.fetch_add(1, Ordering::AcqRel);
        });
        assert_eq!(visits.load(Ordering::Acquire), 256);
        let _: Result<(), mpsc::SendError<usize>> = done_tx.send(256);
    });
    let completed: Result<usize, mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_secs(5));
    assert_eq!(completed, Ok(256));
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_panic_does_not_deadlock_the_caller() {
    let (done_tx, done_rx): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
    let tester: JoinHandle<()> = thread::spawn(move || {
        let pool: Engine3dWorkerPool = Engine3dWorkerPool::with_worker_count(3);
        let caller_id: thread::ThreadId = thread::current().id();
        let worker_panicked: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let panic_flag: Arc<AtomicBool> = Arc::clone(&worker_panicked);
        parallel_for_ranges_on_pool(&pool, 64, 32, |_start: usize, _end: usize| {
            if thread::current().id() == caller_id {
                let deadline: Instant = Instant::now() + Duration::from_secs(2);
                while !panic_flag.load(Ordering::Acquire) {
                    assert!(Instant::now() < deadline);
                    yield_now();
                }
            } else if !panic_flag.swap(true, Ordering::AcqRel) {
                panic!("injected 3D worker panic");
            }
        });
        assert!(worker_panicked.load(Ordering::Acquire));
        let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let later_visits: Arc<AtomicUsize> = Arc::clone(&visits);
        parallel_for_ranges_on_pool(&pool, 256, 1, |_start: usize, _end: usize| {
            later_visits.fetch_add(1, Ordering::AcqRel);
        });
        assert_eq!(visits.load(Ordering::Acquire), 256);
        let _: Result<(), mpsc::SendError<usize>> = done_tx.send(256);
    });
    let completed: Result<usize, mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_secs(5));
    assert_eq!(completed, Ok(256));
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
fn engine3d_pool_with_unresponsive_worker() -> (Engine3dWorkerPool, mpsc::Receiver<()>) {
    let (started_tx, started_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let mut pool: Engine3dWorkerPool = Engine3dWorkerPool::with_worker_count(1);
    pool.shared.shutdown.store(true, Ordering::SeqCst);
    let original: JoinHandle<()> = pool.handles.pop().unwrap();
    original.thread().unpark();
    join_worker_pool_tester(original);
    pool.shared.shutdown.store(false, Ordering::SeqCst);
    pool.shared.slots[0].alive.store(1, Ordering::Release);
    let controlled_shared: Arc<Engine3dPoolShared> = Arc::clone(&pool.shared);
    let controlled: JoinHandle<()> = thread::spawn(move || {
        assert!(started_tx.send(()).is_ok());
        while !controlled_shared.shutdown.load(Ordering::Acquire) {
            park_timeout(Duration::from_secs(60));
        }
    });
    pool.handles.push(controlled);
    (pool, started_rx)
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_returns_after_caller_drains_unclaimed_worker() {
    let (done_tx, done_rx): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
    let tester: JoinHandle<()> = thread::spawn(move || {
        let (pool, started_rx): (Engine3dWorkerPool, mpsc::Receiver<()>) =
            engine3d_pool_with_unresponsive_worker();
        assert_eq!(
            started_rx.recv_timeout(Duration::from_secs(1)),
            Ok(()),
            "controlled worker must start before dispatch"
        );
        let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let worker_visits: Arc<AtomicUsize> = Arc::clone(&visits);
        parallel_for_ranges_on_pool(&pool, 128, 1, |start: usize, end: usize| {
            worker_visits.fetch_add(end - start, Ordering::AcqRel);
        });
        assert_eq!(visits.load(Ordering::Acquire), 128);
        let _: Result<(), mpsc::SendError<usize>> = done_tx.send(128);
    });
    let completed: Result<usize, mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_millis(500));
    assert_eq!(
        completed,
        Ok(128),
        "caller must withdraw an unclaimed invitation after draining every chunk"
    );
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_caller_panic_drains_every_remaining_chunk() {
    let (done_tx, done_rx): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
    let tester: JoinHandle<()> = thread::spawn(move || {
        let (pool, started_rx): (Engine3dWorkerPool, mpsc::Receiver<()>) =
            engine3d_pool_with_unresponsive_worker();
        assert_eq!(
            started_rx.recv_timeout(Duration::from_secs(1)),
            Ok(()),
            "controlled worker must start before dispatch"
        );
        let caller_id: thread::ThreadId = thread::current().id();
        let caller_panicked: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let panic_flag: Arc<AtomicBool> = Arc::clone(&caller_panicked);
        let visits: Arc<Vec<AtomicUsize>> =
            Arc::new((0..64_usize).map(|_: usize| AtomicUsize::new(0)).collect());
        let worker_visits: Arc<Vec<AtomicUsize>> = Arc::clone(&visits);
        let result: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
            parallel_for_ranges_on_pool(&pool, 64, 1, |start: usize, end: usize| {
                for index in start..end {
                    worker_visits[index].fetch_add(1, Ordering::AcqRel);
                }
                if thread::current().id() == caller_id && !panic_flag.swap(true, Ordering::AcqRel) {
                    panic!("injected 3D caller panic");
                }
            });
        }));
        assert!(result.is_err());
        for counter in visits.iter() {
            assert_eq!(counter.load(Ordering::Acquire), 1);
        }
        let _: Result<(), mpsc::SendError<usize>> = done_tx.send(64);
    });
    let completed: Result<usize, mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_millis(500));
    assert_eq!(completed, Ok(64));
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_caller_panic_allows_responsive_worker_redispatch() {
    let (done_tx, done_rx): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
    let tester: JoinHandle<()> = thread::spawn(move || {
        let pool: Engine3dWorkerPool = Engine3dWorkerPool::with_worker_count(1);
        let caller_id: thread::ThreadId = thread::current().id();
        let caller_panicked: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let first_panic_flag: Arc<AtomicBool> = Arc::clone(&caller_panicked);
        let first_result: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
            parallel_for_ranges_on_pool(&pool, 64, 1, |_start: usize, _end: usize| {
                if thread::current().id() == caller_id {
                    if !first_panic_flag.swap(true, Ordering::AcqRel) {
                        panic!("injected 3D caller panic before redispatch");
                    }
                } else {
                    let deadline: Instant = Instant::now() + Duration::from_secs(2);
                    while !first_panic_flag.load(Ordering::Acquire) {
                        assert!(Instant::now() < deadline);
                        yield_now();
                    }
                }
            });
        }));
        let payload: Box<dyn Any + Send> = first_result.unwrap_err();
        assert_eq!(
            payload.downcast_ref::<&str>(),
            Some(&"injected 3D caller panic before redispatch")
        );
        let worker_started: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let release_worker: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let worker_visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let callback_visits: Arc<AtomicUsize> = Arc::clone(&visits);
        let callback_worker_visits: Arc<AtomicUsize> = Arc::clone(&worker_visits);
        let callback_worker_started: Arc<AtomicBool> = Arc::clone(&worker_started);
        let callback_release_worker: Arc<AtomicBool> = Arc::clone(&release_worker);
        parallel_for_ranges_on_pool(&pool, 256, 1, |start: usize, end: usize| {
            callback_visits.fetch_add(end - start, Ordering::AcqRel);
            if thread::current().id() == caller_id {
                let deadline: Instant = Instant::now() + Duration::from_secs(2);
                while !callback_worker_started.load(Ordering::Acquire) {
                    assert!(Instant::now() < deadline);
                    yield_now();
                }
                callback_release_worker.store(true, Ordering::Release);
            } else {
                callback_worker_visits.fetch_add(end - start, Ordering::AcqRel);
                callback_worker_started.store(true, Ordering::Release);
                let deadline: Instant = Instant::now() + Duration::from_secs(2);
                while !callback_release_worker.load(Ordering::Acquire) {
                    assert!(Instant::now() < deadline);
                    yield_now();
                }
            }
        });
        assert!(worker_started.load(Ordering::Acquire));
        assert!(worker_visits.load(Ordering::Acquire) > 0);
        assert_eq!(visits.load(Ordering::Acquire), 256);
        let _: Result<(), mpsc::SendError<usize>> = done_tx.send(256);
    });
    let completed: Result<usize, mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_secs(5));
    assert_eq!(completed, Ok(256));
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_publication_leaves_a_wake_token_before_park() {
    let tester: JoinHandle<()> = thread::spawn(|| {
        let mut pool: Engine3dWorkerPool = Engine3dWorkerPool::with_worker_count(1);
        pool.shared.shutdown.store(true, Ordering::SeqCst);
        let original: JoinHandle<()> = pool.handles.pop().unwrap();
        original.thread().unpark();
        join_worker_pool_tester(original);
        pool.shared.shutdown.store(false, Ordering::SeqCst);
        pool.shared.slots[0].alive.store(1, Ordering::Release);
        let shared: Arc<Engine3dPoolShared> = Arc::clone(&pool.shared);
        let (ready_tx, ready_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
        let (awake_tx, awake_rx): (mpsc::Sender<bool>, mpsc::Receiver<bool>) = mpsc::channel();
        let controlled: JoinHandle<()> = thread::spawn(move || {
            assert_eq!(shared.slots[0].pending.load(Ordering::Acquire), 0);
            ready_tx.send(()).unwrap();
            while shared.slots[0].pending.load(Ordering::Acquire) == 0 {
                if shared.shutdown.load(Ordering::Acquire) {
                    return;
                }
                spin_loop();
            }
            park();
            let _: Result<(), mpsc::SendError<bool>> =
                awake_tx.send(shared.slots[0].pending.load(Ordering::Acquire) != 0);
        });
        pool.handles.push(controlled);
        ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        let response: Mutex<mpsc::Receiver<bool>> = Mutex::new(awake_rx);
        let visits: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
        parallel_for_ranges_on_pool(&pool, 2, 1, |start: usize, end: usize| {
            if start == 0 {
                let woke: Result<bool, mpsc::RecvTimeoutError> = response
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(1));
                assert_eq!(woke, Ok(true));
            }
            visits.lock().unwrap().push((start, end));
        });
        assert_eq!(visits.into_inner().unwrap(), [(0, 1), (1, 2)]);
        assert_eq!(pool.shared.slots[0].pending.load(Ordering::Acquire), 0);
    });
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_panicking_payload_drop_cannot_interrupt_cleanup() {
    let tester: JoinHandle<()> = thread::spawn(|| {
        struct PanickingDropPayload {
            index: usize,
            pool: Arc<Engine3dPoolShared>,
            released: Arc<AtomicUsize>,
            early: Arc<AtomicBool>,
        }
        impl Drop for PanickingDropPayload {
            fn drop(&mut self) {
                if self.pool.slots[0].pending.load(Ordering::Acquire) != 0 {
                    self.early.store(true, Ordering::Release);
                }
                self.released.fetch_add(1, Ordering::AcqRel);
                if self.index == 1 {
                    panic!("secondary payload destructor");
                }
            }
        }
        let (pool, started_rx): (Engine3dWorkerPool, mpsc::Receiver<()>) =
            engine3d_pool_with_unresponsive_worker();
        assert_eq!(started_rx.recv_timeout(Duration::from_secs(1)), Ok(()));
        let released: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let early: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let visits: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
        let result: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
            parallel_for_ranges_on_pool(&pool, 4, 1, |start: usize, end: usize| {
                assert_eq!(end, start + 1);
                visits[start].fetch_add(1, Ordering::AcqRel);
                panic_any(PanickingDropPayload {
                    index: start,
                    pool: Arc::clone(&pool.shared),
                    released: Arc::clone(&released),
                    early: Arc::clone(&early),
                });
            });
        }));
        assert_eq!(pool.shared.slots[0].pending.load(Ordering::Acquire), 0);
        let payload: Box<dyn Any + Send> = result.unwrap_err();
        assert_eq!(
            payload
                .downcast_ref::<PanickingDropPayload>()
                .unwrap()
                .index,
            0
        );
        for counter in &visits {
            assert_eq!(counter.load(Ordering::Acquire), 1);
        }
        assert_eq!(released.load(Ordering::Acquire), 3);
        drop(payload);
        assert_eq!(released.load(Ordering::Acquire), 4);
        assert!(!early.load(Ordering::Acquire));
        let later_visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let later_callback_visits: Arc<AtomicUsize> = Arc::clone(&later_visits);
        parallel_for_ranges_on_pool(&pool, 8, 1, |start: usize, end: usize| {
            later_callback_visits.fetch_add(end - start, Ordering::AcqRel);
        });
        assert_eq!(later_visits.load(Ordering::Acquire), 8);
        assert_eq!(pool.shared.slots[0].pending.load(Ordering::Acquire), 0);
    });
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_repeated_dispatch_visits_every_item_exactly_once() {
    let (done_tx, done_rx): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
    let tester: JoinHandle<()> = thread::spawn(move || {
        let pool: Engine3dWorkerPool = Engine3dWorkerPool::with_worker_count(3);
        let caller_id: thread::ThreadId = thread::current().id();
        let processed_by_workers: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        for round in 0..256_usize {
            let total_items: usize = 128 + round % 97;
            let grain: usize = 1 + round % 7;
            let visits: Arc<Vec<AtomicUsize>> = Arc::new(
                (0..total_items)
                    .map(|_: usize| AtomicUsize::new(0))
                    .collect(),
            );
            let worker_visits: Arc<Vec<AtomicUsize>> = Arc::clone(&visits);
            let round_worker_visits: Arc<AtomicUsize> = Arc::clone(&processed_by_workers);
            parallel_for_ranges_on_pool(&pool, total_items, grain, |start: usize, end: usize| {
                for index in start..end {
                    worker_visits[index].fetch_add(1, Ordering::AcqRel);
                }
                if thread::current().id() != caller_id {
                    round_worker_visits.fetch_add(end - start, Ordering::AcqRel);
                } else if round_worker_visits.load(Ordering::Acquire) == 0 {
                    yield_now();
                }
            });
            for counter in visits.iter() {
                assert_eq!(counter.load(Ordering::Acquire), 1);
            }
        }
        assert!(processed_by_workers.load(Ordering::Acquire) > 0);
        let _: Result<(), mpsc::SendError<usize>> = done_tx.send(256);
    });
    let completed: Result<usize, mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_secs(10));
    assert_eq!(completed, Ok(256));
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_reentrant_dispatch_runs_every_item_exactly_once() {
    let (done_tx, done_rx): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
    let tester: JoinHandle<()> = thread::spawn(move || {
        let pool: Engine3dWorkerPool = Engine3dWorkerPool::with_worker_count(3);
        let caller_id: thread::ThreadId = thread::current().id();
        let outer_visits: Arc<Vec<AtomicUsize>> =
            Arc::new((0..64_usize).map(|_: usize| AtomicUsize::new(0)).collect());
        let inner_visits: Arc<Vec<AtomicUsize>> =
            Arc::new((0..32_usize).map(|_: usize| AtomicUsize::new(0)).collect());
        let worker_reentered: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let outer_worker_visits: Arc<Vec<AtomicUsize>> = Arc::clone(&outer_visits);
        let inner_worker_visits: Arc<Vec<AtomicUsize>> = Arc::clone(&inner_visits);
        let worker_reentered_flag: Arc<AtomicBool> = Arc::clone(&worker_reentered);
        parallel_for_ranges_on_pool(&pool, 64, 16, |start: usize, end: usize| {
            for index in start..end {
                outer_worker_visits[index].fetch_add(1, Ordering::AcqRel);
            }
            if thread::current().id() == caller_id {
                let deadline: Instant = Instant::now() + Duration::from_secs(2);
                while !worker_reentered_flag.load(Ordering::Acquire) {
                    assert!(Instant::now() < deadline);
                    yield_now();
                }
            } else {
                worker_reentered_flag.store(true, Ordering::Release);
            }
            parallel_for_ranges_on_pool(&pool, 32, 8, |inner_start: usize, inner_end: usize| {
                for index in inner_start..inner_end {
                    inner_worker_visits[index].fetch_add(1, Ordering::AcqRel);
                }
            });
        });
        assert!(worker_reentered.load(Ordering::Acquire));
        for counter in outer_visits.iter() {
            assert_eq!(counter.load(Ordering::Acquire), 1);
        }
        for counter in inner_visits.iter() {
            assert_eq!(counter.load(Ordering::Acquire), 4);
        }
        let _: Result<(), mpsc::SendError<usize>> = done_tx.send(64);
    });
    let completed: Result<usize, mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_secs(5));
    assert_eq!(completed, Ok(64));
    join_worker_pool_tester(tester);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn engine3d_worker_pool_warmed_dispatch_does_not_allocate_on_caller() {
    let (done_tx, done_rx): (mpsc::Sender<u64>, mpsc::Receiver<u64>) = mpsc::channel();
    let tester: JoinHandle<()> = thread::spawn(move || {
        let pool: Engine3dWorkerPool = Engine3dWorkerPool::with_worker_count(3);
        let warm_visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let warm_worker_visits: Arc<AtomicUsize> = Arc::clone(&warm_visits);
        parallel_for_ranges_on_pool(&pool, 4096, 64, |start: usize, end: usize| {
            warm_worker_visits.fetch_add(end - start, Ordering::AcqRel);
        });
        assert_eq!(warm_visits.load(Ordering::Acquire), 4096);
        let visits: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let worker_visits: Arc<AtomicUsize> = Arc::clone(&visits);
        allocation_probe::r#fn::begin_allocations();
        parallel_for_ranges_on_pool(&pool, 4096, 64, |start: usize, end: usize| {
            worker_visits.fetch_add(end - start, Ordering::AcqRel);
        });
        let (allocation_count, allocation_bytes): (u64, u64) =
            allocation_probe::r#fn::end_allocations();
        assert_eq!(visits.load(Ordering::Acquire), 4096);
        assert_eq!(allocation_bytes, 0);
        let _: Result<(), mpsc::SendError<u64>> = done_tx.send(allocation_count);
    });
    let completed: Result<u64, mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_secs(5));
    assert_eq!(completed, Ok(0));
    join_worker_pool_tester(tester);
}
