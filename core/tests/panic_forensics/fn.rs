use super::*;

static PANIC_FORENSICS_TEST_SERIAL: Mutex<()> = Mutex::new(());

#[test]
fn panic_forensics_captures_forced_backtrace_location_message_and_runtime_breadcrumbs() {
    let _forensics_test_guard: MutexGuard<'_, ()> = PANIC_FORENSICS_TEST_SERIAL
        .lock()
        .unwrap_or_else(|poison: PoisonError<MutexGuard<'_, ()>>| poison.into_inner());
    install_panic_forensics_hook();
    assert!(PanicForensicsRecord::is_hook_installed());
    let expected_msg: &str = "deliberate panic forensics probe failure";
    let mut captured: Option<PanicForensicsRecord> = None;
    for _ in 0..8_usize {
        PanicForensicsRecord::reset_runtime_breadcrumbs();
        let _: Vec<PanicForensicsRecord> = PanicForensicsRecord::drain();
        update_runtime_context(
            Some("/charts"),
            Some((1280.0, 800.0, 2.0)),
            Some("Shadcn:Dark"),
            Some("EuvCommand,EuvSheet"),
            Some(42),
            Some(false),
        );
        record_runtime_breadcrumb("ui_event", "click:fullscreen_btn");
        record_runtime_breadcrumb("ui_event", "scroll:delta_y=64");
        let caught: Result<(), String> = run_isolated(|| {
            panic!("{expected_msg}");
        });
        assert_eq!(caught, Err(expected_msg.to_string()));
        assert!(PanicForensicsRecord::latest().is_some());
        let drained: Vec<PanicForensicsRecord> = PanicForensicsRecord::drain();
        assert!(!drained.is_empty());
        if let Some(rec) = drained
            .into_iter()
            .rev()
            .find(|item: &PanicForensicsRecord| item.get_message() == expected_msg)
        {
            #[cfg(any(debug_assertions, feature = "devtools"))]
            {
                let ctx: &PanicRuntimeContext = rec.get_runtime_context();
                let ctx_clean: bool = ctx.get_active_route() == "/charts"
                    && (ctx.get_viewport_width() - 1280.0).abs() <= 0.01
                    && (ctx.get_viewport_height() - 800.0).abs() <= 0.01
                    && (ctx.get_scale_factor() - 2.0).abs() <= 0.01
                    && ctx.get_frame_seq() == 42;
                if !ctx_clean {
                    continue;
                }
            }
            captured = Some(rec);
            break;
        }
    }
    let record: PanicForensicsRecord = captured.expect("captured panic forensics record");
    assert_eq!(record.get_message(), expected_msg);
    assert!(record.get_location_file().ends_with("fn.rs"));
    assert!(record.get_location_line() > 0);
    assert!(!record.get_timestamp_utc().is_empty());
    assert!(!record.get_raw_backtrace().is_empty());
    assert!(!record.get_backtrace_frames().is_empty());
    assert!(
        record.get_raw_backtrace().contains(
            "panic_forensics_captures_forced_backtrace_location_message_and_runtime_breadcrumbs"
        ) || record
            .get_backtrace_frames()
            .iter()
            .any(|frame: &String| frame.contains("panic_forensics"))
    );
    let ctx: &PanicRuntimeContext = record.get_runtime_context();
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        assert_eq!(ctx.get_active_route(), "/charts");
        assert!((ctx.get_viewport_width() - 1280.0).abs() <= 0.01);
        assert!((ctx.get_viewport_height() - 800.0).abs() <= 0.01);
        assert!((ctx.get_scale_factor() - 2.0).abs() <= 0.01);
        assert_eq!(ctx.get_theme(), "Shadcn:Dark");
        assert_eq!(
            ctx.get_active_overlays(),
            &vec!["EuvCommand".to_string(), "EuvSheet".to_string()]
        );
        assert_eq!(ctx.get_frame_seq(), 42);
        assert!(
            ctx.get_recent_breadcrumbs()
                .iter()
                .any(|crumb: &RuntimeEventBreadcrumb| crumb.get_detail() == "click:fullscreen_btn")
        );
        assert!(
            ctx.get_recent_breadcrumbs()
                .iter()
                .any(|crumb: &RuntimeEventBreadcrumb| crumb.get_detail() == "scroll:delta_y=64")
        );
    }
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    {
        assert!(ctx.get_recent_breadcrumbs().is_empty());
        assert_eq!(ctx.get_frame_seq(), 0);
    }
}

#[test]
fn panic_forensics_contended_write_waits_and_retains_the_record() {
    let _forensics_test_guard: MutexGuard<'_, ()> = PANIC_FORENSICS_TEST_SERIAL
        .lock()
        .unwrap_or_else(|poison: PoisonError<MutexGuard<'_, ()>>| poison.into_inner());
    install_panic_forensics_hook();
    let _: Vec<PanicForensicsRecord> = PanicForensicsRecord::drain();
    let expected_message: &str = "panic forensics contended write retention probe";
    let guard: RwLockWriteGuard<'_, VecDeque<PanicForensicsRecord>> =
        PANIC_FORENSICS_RING.blocking_write();
    let (started_tx, started_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (done_tx, done_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let writer: thread::JoinHandle<()> = thread::spawn(move || {
        let _: Result<(), mpsc::SendError<()>> = started_tx.send(());
        let _: Result<(), String> = run_isolated(|| {
            panic!("{expected_message}");
        });
        let _: Result<(), mpsc::SendError<()>> = done_tx.send(());
    });
    let started: Result<(), mpsc::RecvTimeoutError> =
        started_rx.recv_timeout(Duration::from_secs(2));
    let blocked: Result<(), mpsc::RecvTimeoutError> =
        done_rx.recv_timeout(Duration::from_millis(100));
    drop(guard);
    started.expect("contended panic writer started");
    assert_eq!(
        blocked,
        Err(mpsc::RecvTimeoutError::Timeout),
        "panic recording must wait for the contended ring instead of dropping its record"
    );
    done_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("panic writer resumed after unlock");
    writer.join().expect("contended panic writer joined");
    let records: Vec<PanicForensicsRecord> = all_panic_forensics();
    assert!(
        records
            .iter()
            .any(|record: &PanicForensicsRecord| record.get_message() == expected_message),
        "the panic captured during write-lock contention must remain queryable"
    );
    let _: Vec<PanicForensicsRecord> = PanicForensicsRecord::drain();
}

#[test]
fn panic_forensics_contended_reads_never_report_a_false_empty_ring() {
    let _forensics_test_guard: MutexGuard<'_, ()> = PANIC_FORENSICS_TEST_SERIAL
        .lock()
        .unwrap_or_else(|poison: PoisonError<MutexGuard<'_, ()>>| poison.into_inner());
    install_panic_forensics_hook();
    let _: Vec<PanicForensicsRecord> = PanicForensicsRecord::drain();
    let expected_message: &str = "panic forensics contended read snapshot probe";
    let _: Result<(), String> = run_isolated(|| {
        panic!("{expected_message}");
    });
    let guard: RwLockWriteGuard<'_, VecDeque<PanicForensicsRecord>> =
        PANIC_FORENSICS_RING.blocking_write();
    let (done_tx, done_rx): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
    let reader: thread::JoinHandle<()> = thread::spawn(move || {
        let matching: usize = all_panic_forensics()
            .iter()
            .filter(|record: &&PanicForensicsRecord| record.get_message() == expected_message)
            .count();
        let _: Result<(), mpsc::SendError<usize>> = done_tx.send(matching);
    });
    let blocked: bool = done_rx.recv_timeout(Duration::from_millis(100)).is_err();
    drop(guard);
    assert!(
        blocked,
        "panic readers must wait for the contended ring instead of returning empty defaults"
    );
    reader.join().expect("contended panic reader joined");
    let matching: usize = done_rx
        .recv_timeout(Duration::from_secs(2))
        .expect("contended panic reader snapshot");
    assert_eq!(matching, 1);
    assert!(
        all_panic_forensics()
            .iter()
            .any(|record: &PanicForensicsRecord| record.get_message() == expected_message)
    );
    let _: Vec<PanicForensicsRecord> = PanicForensicsRecord::drain();
}
