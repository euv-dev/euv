use super::*;

#[test]
fn allocation_scope_serializes_parallel_threads() {
    let started: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let finished: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let outer: AllocationScopeGuard = AllocationScopeGuard::enter();
    let worker_started: Arc<AtomicU64> = Arc::clone(&started);
    let worker_finished: Arc<AtomicU64> = Arc::clone(&finished);
    let worker: thread::JoinHandle<()> = thread::spawn(move || {
        worker_started.fetch_add(1, Ordering::AcqRel);
        let _inner: AllocationScopeGuard = AllocationScopeGuard::enter();
        worker_finished.fetch_add(1, Ordering::AcqRel);
    });
    while started.load(Ordering::Acquire) == 0 {
        thread::yield_now();
    }
    thread::sleep(Duration::from_millis(50));
    assert_eq!(finished.load(Ordering::Acquire), 0);
    drop(outer);
    worker.join().unwrap();
    assert_eq!(finished.load(Ordering::Acquire), 1);
}

#[test]
fn allocation_scope_releases_lock_after_unwind() {
    let outcome: Result<AllocationScopeGuard, Box<dyn Any + Send>> = catch_unwind(|| {
        let _guard: AllocationScopeGuard = AllocationScopeGuard::enter();
        panic_any(AllocationScopePanic);
    });
    assert!(outcome.is_err());
    let (sender, receiver): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let worker: thread::JoinHandle<()> = thread::spawn(move || {
        let _guard: AllocationScopeGuard = AllocationScopeGuard::enter();
        let _: Result<(), mpsc::SendError<()>> = sender.send(());
    });
    assert!(receiver.recv_timeout(Duration::from_secs(2)).is_ok());
    worker.join().unwrap();
}

struct AllocationScopePanic;
