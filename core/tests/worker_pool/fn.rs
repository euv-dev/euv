use super::*;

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
    let _: Result<(), Box<dyn Any + Send>> = tester.join();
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
    let _: Result<(), Box<dyn Any + Send>> = tester.join();
}
