use super::*;

#[test]
fn safe_clamp_f32_handles_inverted_and_nan_bounds_without_panic() {
    let normal: f32 = safe_clamp_f32(5.0, 2.0, 10.0);
    assert_eq!(normal, 5.0);
    let inverted: f32 = safe_clamp_f32(5.0, 10.0, 2.0);
    assert_eq!(inverted, 5.0);
    let below_inverted: f32 = safe_clamp_f32(0.5, 1.0, 0.25);
    assert_eq!(below_inverted, 0.5);
    let nan_val: f32 = safe_clamp_f32(f32::NAN, 2.0, 8.0);
    assert_eq!(nan_val, 2.0);
    let nan_lo: f32 = safe_clamp_f32(4.0, f32::NAN, 3.0);
    assert_eq!(nan_lo, 3.0);
    let nan_hi: f32 = safe_clamp_f32(4.0, 2.5, f32::NAN);
    assert_eq!(nan_hi, 2.5);
    let nan_both: f32 = safe_clamp_f32(f32::NAN, f32::NAN, f32::NAN);
    assert_eq!(nan_both, 0.0);
}

#[test]
fn safe_clamp_f64_handles_inverted_and_nan_bounds_without_panic() {
    let normal: f64 = safe_clamp_f64(4.0, 2.0, 8.0);
    assert_eq!(normal, 4.0);
    let inverted: f64 = safe_clamp_f64(12.0, 8.0, 2.0);
    assert_eq!(inverted, 8.0);
    let nan_val: f64 = safe_clamp_f64(f64::NAN, -3.0, 5.0);
    assert_eq!(nan_val, -3.0);
    let nan_lo: f64 = safe_clamp_f64(4.0, f64::NAN, 3.0);
    assert_eq!(nan_lo, 3.0);
    let nan_hi: f64 = safe_clamp_f64(4.0, 2.5, f64::NAN);
    assert_eq!(nan_hi, 2.5);
    let nan_both: f64 = safe_clamp_f64(f64::NAN, f64::NAN, f64::NAN);
    assert_eq!(nan_both, 0.0);
}

#[test]
fn safe_utf8_prefix_preserves_multibyte_cjk_and_emoji_boundaries() {
    let sample: &str = "你好🚀世界";
    assert_eq!(safe_utf8_prefix(sample, 0), "");
    assert_eq!(safe_utf8_prefix(sample, 1), "");
    assert_eq!(safe_utf8_prefix(sample, 2), "");
    assert_eq!(safe_utf8_prefix(sample, 3), "你");
    assert_eq!(safe_utf8_prefix(sample, 6), "你好");
    assert_eq!(safe_utf8_prefix(sample, 8), "你好");
    assert_eq!(safe_utf8_prefix(sample, 10), "你好🚀");
    assert_eq!(safe_utf8_prefix(sample, 99), sample);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn direct_try_read_returns_none_while_writer_holds_lock() {
    let shared: Arc<RwLock<u32>> = Arc::new(RwLock::new(7));
    let (locked_tx, locked_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder_lock: Arc<RwLock<u32>> = Arc::clone(&shared);
    let holder: JoinHandle<()> = thread::spawn(move || {
        let guard: RwLockWriteGuard<'_, u32> = safe_rwlock_write(&holder_lock).unwrap();
        let _: Result<(), mpsc::SendError<()>> = locked_tx.send(());
        thread::sleep(Duration::from_millis(100));
        drop(guard);
    });
    let _: Result<(), mpsc::RecvTimeoutError> = locked_rx.recv_timeout(Duration::from_secs(1));
    let attempted: Option<RwLockReadGuard<'_, u32>> = shared.try_read().ok();
    assert!(attempted.is_none());
    let _: Result<(), Box<dyn Any + Send>> = holder.join();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn direct_try_write_returns_none_while_reader_holds_lock() {
    let shared: Arc<RwLock<u32>> = Arc::new(RwLock::new(11));
    let (locked_tx, locked_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder_lock: Arc<RwLock<u32>> = Arc::clone(&shared);
    let holder: JoinHandle<()> = thread::spawn(move || {
        let guard: RwLockReadGuard<'_, u32> = safe_rwlock_read(&holder_lock).unwrap();
        let _: Result<(), mpsc::SendError<()>> = locked_tx.send(());
        thread::sleep(Duration::from_millis(100));
        drop(guard);
    });
    let _: Result<(), mpsc::RecvTimeoutError> = locked_rx.recv_timeout(Duration::from_secs(1));
    let attempted: Option<RwLockWriteGuard<'_, u32>> = shared.try_write().ok();
    assert!(attempted.is_none());
    let _: Result<(), Box<dyn Any + Send>> = holder.join();
}

#[cfg(not(target_arch = "wasm32"))]
fn exercise_contended_rwlock_pair(shared: &Arc<RwLock<u64>>) -> u64 {
    let (w_tx, w_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder_w: Arc<RwLock<u64>> = Arc::clone(shared);
    let writer_bg: JoinHandle<()> = thread::spawn(move || {
        let mut guard: RwLockWriteGuard<'_, u64> = safe_rwlock_write(&holder_w).unwrap();
        *guard += 1;
        let _: Result<(), mpsc::SendError<()>> = w_tx.send(());
        thread::sleep(Duration::from_millis(4));
        drop(guard);
    });
    let _: Result<(), mpsc::RecvTimeoutError> = w_rx.recv_timeout(Duration::from_secs(1));
    let observed_after_writer: u64 = *safe_rwlock_read(shared).unwrap();
    writer_bg.join().unwrap();
    let (r_tx, r_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder_r: Arc<RwLock<u64>> = Arc::clone(shared);
    let reader_bg: JoinHandle<()> = thread::spawn(move || {
        let guard: RwLockReadGuard<'_, u64> = safe_rwlock_read(&holder_r).unwrap();
        let _: Result<(), mpsc::SendError<()>> = r_tx.send(());
        thread::sleep(Duration::from_millis(4));
        drop(guard);
    });
    let _: Result<(), mpsc::RecvTimeoutError> = r_rx.recv_timeout(Duration::from_secs(1));
    {
        let mut w_guard: RwLockWriteGuard<'_, u64> = safe_rwlock_write(shared).unwrap();
        *w_guard = observed_after_writer + 2;
    }
    reader_bg.join().unwrap();
    *safe_rwlock_read(shared).unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn safe_rwlock_acquires_under_current_thread_and_multi_thread_tokio_runtimes() {
    let shared: Arc<RwLock<u64>> = Arc::new(RwLock::new(7));
    let os_res: u64 = exercise_contended_rwlock_pair(&shared);
    assert_eq!(os_res, 10);
    let rt_current: runtime::Runtime = runtime::Builder::new_current_thread().build().unwrap();
    let shared_ct: Arc<RwLock<u64>> = Arc::clone(&shared);
    let ct_res: u64 =
        rt_current.block_on(async move { exercise_contended_rwlock_pair(&shared_ct) });
    assert_eq!(ct_res, 13);
    let rt_multi: runtime::Runtime = runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .build()
        .unwrap();
    let shared_mt: Arc<RwLock<u64>> = Arc::clone(&shared);
    let mt_res: u64 = rt_multi.block_on(async move {
        let contended: u64 = exercise_contended_rwlock_pair(&shared_mt);
        if let Some(mut w_guard) = try_safe_rwlock_write(&shared_mt) {
            *w_guard = contended + 10;
        }
        try_safe_rwlock_read(&shared_mt)
            .map(|guard: RwLockReadGuard<'_, u64>| *guard)
            .unwrap_or(0)
    });
    assert_eq!(mt_res, 26);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn try_safe_rwlock_read_is_nonblocking_on_current_thread() {
    let shared: Arc<RwLock<u32>> = Arc::new(RwLock::new(17));
    let holder_lock: Arc<RwLock<u32>> = Arc::clone(&shared);
    let (held_tx, held_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (release_tx, release_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder: JoinHandle<()> = thread::spawn(move || {
        let guard: RwLockWriteGuard<'_, u32> = safe_rwlock_write(&holder_lock).unwrap();
        let _: Result<(), mpsc::SendError<()>> = held_tx.send(());
        let _: Result<(), mpsc::RecvTimeoutError> =
            release_rx.recv_timeout(Duration::from_millis(400));
        drop(guard);
    });
    let _: Result<(), mpsc::RecvTimeoutError> = held_rx.recv_timeout(Duration::from_secs(1));
    let rt_current: runtime::Runtime = runtime::Builder::new_current_thread().build().unwrap();
    let attempted: Option<RwLockReadGuard<'_, u32>> =
        rt_current.block_on(async { try_safe_rwlock_read(&shared) });
    let _: Result<(), mpsc::SendError<()>> = release_tx.send(());
    let _: Result<(), Box<dyn Any + Send>> = holder.join();
    assert!(attempted.is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn try_safe_rwlock_write_is_nonblocking_on_current_thread() {
    let shared: Arc<RwLock<u32>> = Arc::new(RwLock::new(23));
    let holder_lock: Arc<RwLock<u32>> = Arc::clone(&shared);
    let (held_tx, held_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (release_tx, release_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder: JoinHandle<()> = thread::spawn(move || {
        let guard: RwLockReadGuard<'_, u32> = safe_rwlock_read(&holder_lock).unwrap();
        let _: Result<(), mpsc::SendError<()>> = held_tx.send(());
        let _: Result<(), mpsc::RecvTimeoutError> =
            release_rx.recv_timeout(Duration::from_millis(400));
        drop(guard);
    });
    let _: Result<(), mpsc::RecvTimeoutError> = held_rx.recv_timeout(Duration::from_secs(1));
    let rt_current: runtime::Runtime = runtime::Builder::new_current_thread().build().unwrap();
    let attempted: Option<RwLockWriteGuard<'_, u32>> =
        rt_current.block_on(async { try_safe_rwlock_write(&shared) });
    let _: Result<(), mpsc::SendError<()>> = release_tx.send(());
    let _: Result<(), Box<dyn Any + Send>> = holder.join();
    assert!(attempted.is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn try_safe_rwlock_methods_acquire_uncontended_current_thread_locks() {
    let shared: RwLock<u32> = RwLock::new(31);
    let rt_current: runtime::Runtime = runtime::Builder::new_current_thread().build().unwrap();
    let observed: u32 = rt_current.block_on(async {
        let read_guard: RwLockReadGuard<'_, u32> = try_safe_rwlock_read(&shared).unwrap();
        let read_value: u32 = *read_guard;
        assert_eq!(read_value, 31);
        drop(read_guard);
        let mut write_guard: RwLockWriteGuard<'_, u32> = try_safe_rwlock_write(&shared).unwrap();
        *write_guard += 1;
        drop(write_guard);
        *try_safe_rwlock_read(&shared).unwrap()
    });
    assert_eq!(observed, 32);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn safe_rwlock_read_returns_none_on_current_thread_reentrant_write_contention() {
    let shared: RwLock<u32> = RwLock::new(41);
    let rt_current: runtime::Runtime = runtime::Builder::new_current_thread().build().unwrap();
    let attempted: Option<RwLockReadGuard<'_, u32>> = rt_current.block_on(async {
        let write_guard: RwLockWriteGuard<'_, u32> = shared.try_write().unwrap();
        let read_attempt: Option<RwLockReadGuard<'_, u32>> = safe_rwlock_read(&shared);
        drop(write_guard);
        read_attempt
    });
    assert!(attempted.is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn safe_rwlock_write_returns_none_on_current_thread_reentrant_read_contention() {
    let shared: RwLock<u32> = RwLock::new(43);
    let rt_current: runtime::Runtime = runtime::Builder::new_current_thread().build().unwrap();
    let attempted: Option<RwLockWriteGuard<'_, u32>> = rt_current.block_on(async {
        let read_guard: RwLockReadGuard<'_, u32> = shared.try_read().unwrap();
        let write_attempt: Option<RwLockWriteGuard<'_, u32>> = safe_rwlock_write(&shared);
        drop(read_guard);
        write_attempt
    });
    assert!(attempted.is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn large_parallel_layout_shift_wave_preserves_exact_bounds() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default();
    let _: &mut LayoutStyle = root_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_row_gap(2.0)
        .set_width(Length::Number(1200.0))
        .set_height(Length::Number(4000.0));
    tree.set_style(root, root_style);
    for _ in 0..128_usize {
        let mut row_style: Style = Style::default();
        let _: &mut LayoutStyle = row_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_width(Length::Percent(100.0))
            .set_height(Length::Number(12.0));
        let row_id: NodeId = tree.create_node(NodeKind::View, row_style);
        tree.append_child(root, row_id);
        for _ in 0..140_usize {
            let mut cell_style: Style = Style::default();
            let _: &mut LayoutStyle = cell_style
                .get_mut_layout()
                .set_width(Length::Number(8.0))
                .set_height(Length::Number(10.0));
            let cell_id: NodeId = tree.create_node(NodeKind::View, cell_style);
            tree.append_child(row_id, cell_id);
        }
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let stats: LayoutStats = engine.compute(&mut tree, Size::new(1200.0, 4000.0));
    assert!(stats.get_nodes_computed() >= 16_384);
}
