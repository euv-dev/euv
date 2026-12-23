use super::*;

fn build_work_item(key_hash: u64, priority: StreamPriority) -> StreamWorkItem {
    StreamWorkItem {
        key_hash,
        priority,
        kind: StreamJobKind::RawBytes,
        target_tier: TextureResidencyTier::Unloaded,
        texture_slot: 0,
        generation: 0,
        cancel_token: CancelToken::default(),
        is_srgb: false,
    }
}

#[test]
fn empty_worker_has_zero_write_lock_checks_and_bounded_park_calls() {
    let queue: Arc<PriorityStreamQueue> = Arc::new(PriorityStreamQueue::default());
    let (ready_tx, ready_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (result_tx, result_rx): (
        mpsc::Sender<Option<StreamWorkItem>>,
        mpsc::Receiver<Option<StreamWorkItem>>,
    ) = mpsc::channel();
    let worker_queue: Arc<PriorityStreamQueue> = Arc::clone(&queue);
    let worker: JoinHandle<()> = thread::spawn(move || {
        let _: Result<(), mpsc::SendError<()>> = ready_tx.send(());
        let work: Option<StreamWorkItem> = worker_queue.wait_pop_or_steal(0);
        let _: Result<(), mpsc::SendError<Option<StreamWorkItem>>> = result_tx.send(work);
    });
    ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    sleep(Duration::from_millis(150));
    let write_lock_checks: usize = queue.wait_write_lock_checks.load(Ordering::Relaxed);
    let park_calls: usize = queue.wait_park_calls.load(Ordering::Relaxed);
    println!("idle_write_lock_checks={write_lock_checks}");
    println!("idle_park_calls={park_calls}");
    queue.request_shutdown();
    let _: Result<Option<StreamWorkItem>, mpsc::RecvTimeoutError> =
        result_rx.recv_timeout(Duration::from_secs(1));
    worker.join().unwrap();
    assert_eq!(
        write_lock_checks, 0,
        "empty idle workers must not poll the write lock"
    );
    assert!(
        (1..=3).contains(&park_calls),
        "idle parking must remain bounded and minimal"
    );
}

#[test]
fn blocked_empty_worker_wakes_for_push_and_returns_correct_work() {
    let queue: Arc<PriorityStreamQueue> = Arc::new(PriorityStreamQueue::default());
    let telemetry: StreamingTelemetryCounters = StreamingTelemetryCounters::default();
    let (ready_tx, ready_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (result_tx, result_rx): (
        mpsc::Sender<Option<StreamWorkItem>>,
        mpsc::Receiver<Option<StreamWorkItem>>,
    ) = mpsc::channel();
    let worker_queue: Arc<PriorityStreamQueue> = Arc::clone(&queue);
    let worker: JoinHandle<()> = thread::spawn(move || {
        let _: Result<(), mpsc::SendError<()>> = ready_tx.send(());
        let work: Option<StreamWorkItem> = worker_queue.wait_pop_or_steal(0);
        let _: Result<(), mpsc::SendError<Option<StreamWorkItem>>> = result_tx.send(work);
    });
    ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    sleep(Duration::from_millis(40));
    let early: Result<Option<StreamWorkItem>, mpsc::RecvTimeoutError> =
        result_rx.recv_timeout(Duration::from_millis(20));
    assert!(early.is_err(), "an empty worker must remain blocked");
    let key_hash: u64 = 0xE0BA_7A11;
    let item: StreamWorkItem = build_work_item(key_hash, StreamPriority::VisibleHigh);
    let started: Instant = Instant::now();
    let (_handle, enqueued): (StreamRequestHandle, bool) =
        queue.enqueue_or_coalesce(item, &telemetry);
    let received: Option<StreamWorkItem> = result_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    let wake_latency: Duration = started.elapsed();
    queue.request_shutdown();
    worker.join().unwrap();
    let work: StreamWorkItem = received.unwrap();
    assert!(enqueued);
    assert_eq!(work.get_key_hash(), key_hash);
    assert_eq!(work.get_priority(), StreamPriority::VisibleHigh);
    assert_eq!(work.get_kind(), StreamJobKind::RawBytes);
    assert!(work.get_generation() > 0);
    let wake_limit: Duration = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        Duration::from_millis(500)
    } else {
        Duration::from_millis(100)
    };
    assert!(
        wake_latency < wake_limit,
        "push wake latency must be immediate"
    );
    println!("push_wake_latency_us={}", wake_latency.as_micros());
}

#[test]
fn shutdown_wakes_blocked_empty_worker_with_none() {
    let queue: Arc<PriorityStreamQueue> = Arc::new(PriorityStreamQueue::default());
    let (ready_tx, ready_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (result_tx, result_rx): (
        mpsc::Sender<Option<StreamWorkItem>>,
        mpsc::Receiver<Option<StreamWorkItem>>,
    ) = mpsc::channel();
    let worker_queue: Arc<PriorityStreamQueue> = Arc::clone(&queue);
    let worker: JoinHandle<()> = thread::spawn(move || {
        let _: Result<(), mpsc::SendError<()>> = ready_tx.send(());
        let work: Option<StreamWorkItem> = worker_queue.wait_pop_or_steal(0);
        let _: Result<(), mpsc::SendError<Option<StreamWorkItem>>> = result_tx.send(work);
    });
    ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    sleep(Duration::from_millis(40));
    let early: Result<Option<StreamWorkItem>, mpsc::RecvTimeoutError> =
        result_rx.recv_timeout(Duration::from_millis(20));
    assert!(early.is_err(), "an empty worker must remain blocked");
    let started: Instant = Instant::now();
    queue.request_shutdown();
    let received: Option<StreamWorkItem> = result_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    let wake_latency: Duration = started.elapsed();
    worker.join().unwrap();
    assert!(received.is_none());
    let wake_limit: Duration = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        Duration::from_millis(500)
    } else {
        Duration::from_millis(100)
    };
    assert!(
        wake_latency < wake_limit,
        "shutdown wake latency must be immediate"
    );
    println!("shutdown_wake_latency_us={}", wake_latency.as_micros());
}

#[test]
fn shutdown_wakes_all_blocked_workers() {
    let queue: Arc<PriorityStreamQueue> = Arc::new(PriorityStreamQueue::default());
    let mut ready_receivers: Vec<mpsc::Receiver<()>> = Vec::new();
    let mut result_receivers: Vec<mpsc::Receiver<Option<StreamWorkItem>>> = Vec::new();
    let mut workers: Vec<JoinHandle<()>> = Vec::new();
    for worker_index in 0..4usize {
        let (ready_tx, ready_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
        let (result_tx, result_rx): (
            mpsc::Sender<Option<StreamWorkItem>>,
            mpsc::Receiver<Option<StreamWorkItem>>,
        ) = mpsc::channel();
        let worker_queue: Arc<PriorityStreamQueue> = Arc::clone(&queue);
        let worker: JoinHandle<()> = thread::spawn(move || {
            let _: Result<(), mpsc::SendError<()>> = ready_tx.send(());
            let work: Option<StreamWorkItem> = worker_queue.wait_pop_or_steal(worker_index);
            let _: Result<(), mpsc::SendError<Option<StreamWorkItem>>> = result_tx.send(work);
        });
        ready_receivers.push(ready_rx);
        result_receivers.push(result_rx);
        workers.push(worker);
    }
    for ready_rx in ready_receivers {
        ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    }
    sleep(Duration::from_millis(40));
    let started: Instant = Instant::now();
    queue.request_shutdown();
    for result_rx in result_receivers {
        let received: Option<StreamWorkItem> =
            result_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(received.is_none());
    }
    let wake_latency: Duration = started.elapsed();
    for worker in workers {
        worker.join().unwrap();
    }
    let wake_limit: Duration = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        Duration::from_millis(500)
    } else {
        Duration::from_millis(100)
    };
    assert!(
        wake_latency < wake_limit,
        "shutdown must wake every blocked worker immediately"
    );
    println!("shutdown_all_wake_latency_us={}", wake_latency.as_micros());
}

#[test]
fn reprioritize_wakes_empty_worker_with_promoted_work() {
    let queue: Arc<PriorityStreamQueue> = Arc::new(PriorityStreamQueue::default());
    let telemetry: StreamingTelemetryCounters = StreamingTelemetryCounters::default();
    let key_hash: u64 = 0x1234_5678;
    let item: StreamWorkItem = build_work_item(key_hash, StreamPriority::BackgroundLow);
    let (_handle, enqueued): (StreamRequestHandle, bool) =
        queue.enqueue_or_coalesce(item, &telemetry);
    assert!(enqueued);
    let in_flight: StreamWorkItem = queue.pop_highest_priority().unwrap();
    let (ready_tx, ready_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (result_tx, result_rx): (
        mpsc::Sender<Option<StreamWorkItem>>,
        mpsc::Receiver<Option<StreamWorkItem>>,
    ) = mpsc::channel();
    let worker_queue: Arc<PriorityStreamQueue> = Arc::clone(&queue);
    let worker: JoinHandle<()> = thread::spawn(move || {
        let _: Result<(), mpsc::SendError<()>> = ready_tx.send(());
        let work: Option<StreamWorkItem> = worker_queue.wait_pop_or_steal(0);
        let _: Result<(), mpsc::SendError<Option<StreamWorkItem>>> = result_tx.send(work);
    });
    ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    sleep(Duration::from_millis(40));
    let early: Result<Option<StreamWorkItem>, mpsc::RecvTimeoutError> =
        result_rx.recv_timeout(Duration::from_millis(20));
    assert!(early.is_err(), "an empty worker must remain blocked");
    let started: Instant = Instant::now();
    let reprioritized: bool = queue.reprioritize(key_hash, StreamPriority::Critical);
    let received: Option<StreamWorkItem> = result_rx.recv_timeout(Duration::from_secs(1)).unwrap();
    let wake_latency: Duration = started.elapsed();
    queue.request_shutdown();
    worker.join().unwrap();
    let work: StreamWorkItem = received.unwrap();
    assert!(reprioritized);
    assert_eq!(work.get_key_hash(), key_hash);
    assert_eq!(work.get_priority(), StreamPriority::Critical);
    assert!(work.get_generation() > in_flight.get_generation());
    let wake_limit: Duration = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        Duration::from_millis(500)
    } else {
        Duration::from_millis(100)
    };
    assert!(
        wake_latency < wake_limit,
        "reprioritize wake latency must be immediate"
    );
    println!("reprioritize_wake_latency_us={}", wake_latency.as_micros());
}

#[test]
fn push_before_worker_registration_is_not_lost() {
    for iteration in 0..32u64 {
        let queue: Arc<PriorityStreamQueue> = Arc::new(PriorityStreamQueue::default());
        let telemetry: StreamingTelemetryCounters = StreamingTelemetryCounters::default();
        let (ready_tx, ready_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
        let (result_tx, result_rx): (
            mpsc::Sender<Option<StreamWorkItem>>,
            mpsc::Receiver<Option<StreamWorkItem>>,
        ) = mpsc::channel();
        let worker_queue: Arc<PriorityStreamQueue> = Arc::clone(&queue);
        let worker: JoinHandle<()> = thread::spawn(move || {
            let _: Result<(), mpsc::SendError<()>> = ready_tx.send(());
            let work: Option<StreamWorkItem> = worker_queue.wait_pop_or_steal(0);
            let _: Result<(), mpsc::SendError<Option<StreamWorkItem>>> = result_tx.send(work);
        });
        ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        let key_hash: u64 = 0xBEEF_0000u64 + iteration;
        let item: StreamWorkItem = build_work_item(key_hash, StreamPriority::Critical);
        let (_handle, enqueued): (StreamRequestHandle, bool) =
            queue.enqueue_or_coalesce(item, &telemetry);
        let received: Option<StreamWorkItem> =
            result_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        queue.request_shutdown();
        worker.join().unwrap();
        let work: StreamWorkItem = received.unwrap();
        assert!(enqueued);
        assert_eq!(work.get_key_hash(), key_hash);
    }
}

#[test]
fn shutdown_before_worker_registration_returns_none() {
    for _ in 0..16u64 {
        let queue: Arc<PriorityStreamQueue> = Arc::new(PriorityStreamQueue::default());
        let (ready_tx, ready_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
        let (result_tx, result_rx): (
            mpsc::Sender<Option<StreamWorkItem>>,
            mpsc::Receiver<Option<StreamWorkItem>>,
        ) = mpsc::channel();
        let worker_queue: Arc<PriorityStreamQueue> = Arc::clone(&queue);
        let worker: JoinHandle<()> = thread::spawn(move || {
            let _: Result<(), mpsc::SendError<()>> = ready_tx.send(());
            let work: Option<StreamWorkItem> = worker_queue.wait_pop_or_steal(0);
            let _: Result<(), mpsc::SendError<Option<StreamWorkItem>>> = result_tx.send(work);
        });
        ready_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        queue.request_shutdown();
        let received: Option<StreamWorkItem> =
            result_rx.recv_timeout(Duration::from_secs(1)).unwrap();
        worker.join().unwrap();
        assert!(received.is_none());
    }
}
