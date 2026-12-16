use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn stress_execution_lock_acquires_under_current_thread_tokio_contention() {
    let _: &'static RwLock<()> = &STRESS_EXECUTION_LOCK;
    let lock: Arc<RwLock<()>> = Arc::new(RwLock::new(()));
    let holder_lock: Arc<RwLock<()>> = Arc::clone(&lock);
    let (held_tx, held_rx): (Sender<()>, Receiver<()>) = mpsc::channel();
    let holder: JoinHandle<()> = spawn(move || {
        let guard: RwLockWriteGuard<'_, ()> = SafeSync::rwlock_write(&holder_lock).unwrap();
        held_tx.send(()).unwrap();
        thread::sleep(Duration::from_millis(100));
        drop(guard);
    });
    held_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let runtime: runtime::Runtime = match runtime::Builder::new_current_thread().build() {
        Ok(runtime) => runtime,
        Err(error) => panic!("{}", error),
    };
    let acquired_while_held: bool = runtime.block_on(async {
        let guard: Option<RwLockWriteGuard<'_, ()>> = SafeSync::try_rwlock_write(&lock);
        let acquired: bool = guard.is_some();
        drop(guard);
        acquired
    });
    holder.join().unwrap();
    assert!(!acquired_while_held);
    let acquired_after_release: bool = runtime.block_on(async {
        let guard: Option<RwLockWriteGuard<'_, ()>> = SafeSync::try_rwlock_write(&lock);
        let acquired: bool = guard.is_some();
        drop(guard);
        acquired
    });
    assert!(acquired_after_release);
}

#[test]
fn stress_safe_clamps_handle_inverted_and_nan_bounds_without_panic() {
    let inverted_f32: f32 = SafeSync::clamp_f32(5.0, 10.0, 2.0);
    assert_eq!(inverted_f32, 5.0);
    let nan_bound_f32: f32 = SafeSync::clamp_f32(4.0, f32::NAN, 3.0);
    assert_eq!(nan_bound_f32, 3.0);
    let nan_value_f32: f32 = SafeSync::clamp_f32(f32::NAN, 2.0, 8.0);
    assert_eq!(nan_value_f32, 2.0);
    let inverted_f64: f64 = SafeSync::clamp_f64(12.0, 8.0, 2.0);
    assert_eq!(inverted_f64, 8.0);
    let nan_bound_f64: f64 = SafeSync::clamp_f64(4.0, 3.0, f64::NAN);
    assert_eq!(nan_bound_f64, 3.0);
    let nan_value_f64: f64 = SafeSync::clamp_f64(f64::NAN, -3.0, 5.0);
    assert_eq!(nan_value_f64, -3.0);
}
