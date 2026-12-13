use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn explicit_open_panic_is_propagated_when_result_channel_disconnects() {
    let backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let result: Result<Result<PcmOutputWorker, AudioOutputError>, Box<dyn Any + Send>> =
        catch_unwind(AssertUnwindSafe(|| {
            PcmOutputWorker::start(
                Arc::clone(backend.get_core()),
                48_000,
                true,
                |_: u32| -> Result<(), AudioOutputError> { panic!("pcm explicit opener panic") },
                |_: &mut (), _: &[f32]| unreachable!(),
            )
        }));
    let payload: Box<dyn Any + Send> = match result {
        Err(payload) => payload,
        Ok(_) => panic!("explicit opener panic must propagate to the caller"),
    };
    let message: Option<&str> = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    assert_eq!(message, Some("pcm explicit opener panic"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn explicit_open_timeout_tracks_late_openers_and_rejects_new_starts() {
    const CHILD_ENV: &str = "EUV_PCM_STARTUP_CHILD";
    const TEST_NAME: &str = "tests::pcm_startup::r#fn::explicit_open_timeout_tracks_late_openers_and_rejects_new_starts";
    if env::var_os(CHILD_ENV).is_some() {
        type StartupResult = Result<PcmOutputWorker, AudioOutputError>;
        let backend: AudioOutputBackend =
            AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
        let (progress_tx, progress_rx): (SyncSender<bool>, Receiver<bool>) = sync_channel(4);
        PcmOutputWorker::set_startup_progress(progress_tx);
        let mut entered_receivers: Vec<Receiver<()>> = Vec::new();
        let mut release_senders: Vec<SyncSender<()>> = Vec::new();
        let mut result_receivers: Vec<Receiver<StartupResult>> = Vec::new();
        let mut callers: Vec<JoinHandle<()>> = Vec::new();
        for _ in 0..4 {
            let (entered_tx, entered_rx): (SyncSender<()>, Receiver<()>) = sync_channel(1);
            let (release_tx, release_rx): (SyncSender<()>, Receiver<()>) = sync_channel(1);
            let (result_tx, result_rx): (SyncSender<StartupResult>, Receiver<StartupResult>) =
                sync_channel(1);
            let core: Arc<RwLock<AudioMixerCore>> = Arc::clone(backend.get_core());
            entered_receivers.push(entered_rx);
            release_senders.push(release_tx);
            result_receivers.push(result_rx);
            callers.push(thread::spawn(move || {
                let result: StartupResult = PcmOutputWorker::start(
                    core,
                    48_000,
                    true,
                    move |_: u32| -> Result<(), AudioOutputError> {
                        let _: Result<(), _> = entered_tx.send(());
                        let _: Result<(), _> = release_rx.recv();
                        panic!("late pcm opener panic")
                    },
                    |_: &mut (), _: &[f32]| unreachable!(),
                );
                let _: Result<(), _> = result_tx.send(result);
            }));
        }
        for entered in &entered_receivers {
            let _: () = entered.recv_timeout(Duration::from_secs(2)).unwrap();
        }
        let mut startup_results: Vec<StartupResult> = Vec::new();
        for result_rx in &result_receivers {
            let result: StartupResult = result_rx.recv_timeout(Duration::from_secs(3)).unwrap();
            startup_results.push(result);
        }
        let rejected: StartupResult = PcmOutputWorker::start(
            Arc::clone(backend.get_core()),
            48_000,
            true,
            |_: u32| Ok(()),
            |_: &mut (), _: &[f32]| Ok(0),
        );
        for release in release_senders {
            let _: Result<(), _> = release.send(());
        }
        let mut late_panics: Vec<bool> = Vec::new();
        for _ in 0..4 {
            let panicked: bool = progress_rx.recv_timeout(Duration::from_secs(3)).unwrap();
            late_panics.push(panicked);
        }
        let released: StartupResult = PcmOutputWorker::start(
            Arc::clone(backend.get_core()),
            48_000,
            true,
            |_: u32| Ok(()),
            |_: &mut (), _: &[f32]| Ok(0),
        );
        for caller in callers {
            let _: () = caller.join().unwrap();
        }
        assert!(
            startup_results
                .iter()
                .all(|result: &StartupResult| matches!(
                    result,
                    Err(AudioOutputError::DriverUnavailable)
                ))
        );
        assert!(matches!(rejected, Err(AudioOutputError::DriverUnavailable)));
        assert!(late_panics.iter().all(|panicked: &bool| *panicked));
        assert!(
            released.is_ok(),
            "released startup failed: {:?}",
            released.as_ref().err()
        );
        drop(released);
        return;
    }
    let output: Output = Command::new(env::current_exe().unwrap())
        .args(["--exact", TEST_NAME, "--test-threads=1", "--nocapture"])
        .env(CHILD_ENV, "1")
        .output()
        .unwrap();
    assert!(
        output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "child startup ownership test failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
