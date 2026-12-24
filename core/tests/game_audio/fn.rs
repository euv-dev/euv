use super::*;

fn measure_rms_and_peak(samples: &[f32]) -> (f32, f32) {
    let mut sum_sq: f64 = 0.0;
    let mut peak: f32 = 0.0;
    for &sample in samples.iter() {
        assert!(sample.is_finite(), "PCM sample must be finite: {sample}");
        assert!(
            sample.abs() <= 1.0001,
            "PCM sample must be soft-limited within [-1, 1]: {sample}"
        );
        sum_sq += (sample as f64) * (sample as f64);
        if sample.abs() > peak {
            peak = sample.abs();
        }
    }
    let rms: f32 = if samples.is_empty() {
        0.0
    } else {
        (sum_sq / (samples.len() as f64)).sqrt() as f32
    };
    (rms, peak)
}

fn measure_left_zero_crossings(interleaved_stereo: &[f32]) -> usize {
    let frames: usize = interleaved_stereo.len() / 2;
    let mut crossings: usize = 0;
    let mut prev: f32 = 0.0;
    for frame in 0..frames {
        let cur: f32 = interleaved_stereo[frame * 2];
        if frame > 0 && ((prev < 0.0 && cur >= 0.0) || (prev >= 0.0 && cur < 0.0)) {
            crossings += 1;
        }
        prev = cur;
    }
    crossings
}

#[test]
fn empty_bus_mute_transitions_preserve_active_bed_and_user_preference() {
    let session: GameAudioSession = GameAudioSession::with_headless(true);
    let mut bus: AudioBus = AudioBus::default();
    let mut pcm: [f32; 960] = [0.0; 960];
    session.set_continuous_bed(ContinuousAudioBed::water(0.5, 0.5));
    assert_eq!(session.pull_interleaved_f32(&mut pcm), 480);
    assert!(measure_rms_and_peak(&pcm).0 > 0.001);
    bus.set_muted(true);
    assert_eq!(session.ingest_bus(&mut bus), 0);
    assert!(bus.get_muted());
    assert!(!session.is_muted());
    assert_eq!(session.pull_interleaved_f32(&mut pcm), 480);
    assert_eq!(measure_rms_and_peak(&pcm), (0.0, 0.0));
    bus.set_muted(false);
    assert_eq!(session.ingest_bus(&mut bus), 0);
    assert_eq!(session.pull_interleaved_f32(&mut pcm), 480);
    assert!(measure_rms_and_peak(&pcm).0 > 0.001);
    session.set_muted(true);
    assert_eq!(session.ingest_bus(&mut bus), 0);
    assert!(session.is_muted());
    assert_eq!(session.pull_interleaved_f32(&mut pcm), 480);
    assert_eq!(measure_rms_and_peak(&pcm), (0.0, 0.0));
}

#[test]
fn bus_mute_survives_lazy_start_pause_and_global_mute_cycle() {
    let session: GameAudioSession = GameAudioSession::with_headless(true);
    let mut bus: AudioBus = AudioBus::default();
    bus.set_muted(true);
    assert_eq!(session.ingest_bus(&mut bus), 0);
    assert_eq!(session.metrics().get_state(), AudioOutputState::Stopped);
    session.set_continuous_bed(ContinuousAudioBed::water(0.5, 0.5));
    let mut pcm: [f32; 960] = [1.0; 960];
    assert_eq!(session.pull_interleaved_f32(&mut pcm), 480);
    assert_eq!(measure_rms_and_peak(&pcm), (0.0, 0.0));
    session.set_muted(true);
    session.set_muted(false);
    session.set_continuous_bed(ContinuousAudioBed::water(0.5, 0.5));
    assert_eq!(session.pull_interleaved_f32(&mut pcm), 480);
    assert_eq!(measure_rms_and_peak(&pcm), (0.0, 0.0));
    session.silence_and_pause();
    bus.set_muted(false);
    assert_eq!(session.ingest_bus(&mut bus), 0);
    assert_eq!(session.metrics().get_state(), AudioOutputState::Paused);
    session.resume();
    bus.play(SoundCue::Victory, 0.85, 0.0, 1.0);
    bus.set_muted(true);
    assert_eq!(session.ingest_bus(&mut bus), 1);
    assert!(bus.get_muted());
    assert!(bus.get_queue().is_empty());
    assert_eq!(session.pull_interleaved_f32(&mut pcm), 480);
    assert_eq!(measure_rms_and_peak(&pcm), (0.0, 0.0));
    bus.set_muted(false);
    assert_eq!(session.ingest_bus(&mut bus), 0);
    assert_eq!(session.pull_interleaved_f32(&mut pcm), 480);
    assert!(measure_rms_and_peak(&pcm).0 > 0.001);
}

#[test]
fn empty_audio_ticks_neither_start_output_nor_resume_a_paused_session() {
    let session: GameAudioSession = GameAudioSession::with_headless(true);
    let mut bus: AudioBus = AudioBus::default();
    assert_eq!(session.ingest_bus(&mut bus), 0);
    assert_eq!(session.metrics().get_state(), AudioOutputState::Stopped);
    bus.play(SoundCue::WaterDroplet, 0.5, 0.0, 1.0);
    assert_eq!(session.ingest_bus(&mut bus), 1);
    session.silence_and_pause();
    assert_eq!(session.ingest_bus(&mut bus), 0);
    assert_eq!(session.metrics().get_state(), AudioOutputState::Paused);
    session.set_continuous_bed(ContinuousAudioBed::water(0.5, 0.7));
    assert_eq!(session.metrics().get_state(), AudioOutputState::Running);
}

#[test]
fn muted_backend_does_not_leak_previously_buffered_samples_after_unmute() {
    let mut backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let mut bus: AudioBus = AudioBus::default();
    bus.play(SoundCue::Victory, 0.85, 0.0, 1.0);
    assert_eq!(backend.ingest_bus(&mut bus), 1);
    assert_eq!(backend.mix_into_ring(240), 240);
    backend.set_muted(true);
    assert_eq!(backend.metrics().get_ring_buffered_frames(), 0);
    let mut pcm: [f32; 480] = [1.0; 480];
    assert_eq!(backend.pull_interleaved_f32(&mut pcm), 240);
    assert!(pcm.iter().all(|s: &f32| *s == 0.0));
    backend.set_muted(false);
    assert_eq!(backend.pull_interleaved_f32(&mut pcm), 240);
    assert!(measure_rms_and_peak(&pcm).0 > 0.01);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_stream_handles_short_writes_disconnects_and_shutdown_without_losing_stereo() {
    let mut actual: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let mut expected: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let mut bus: AudioBus = AudioBus::default();
    bus.play(SoundCue::Victory, 0.85, 0.2, 1.0);
    let mut reference: AudioBus = AudioBus::default();
    reference.play(SoundCue::Victory, 0.85, 0.2, 1.0);
    assert_eq!(actual.ingest_bus(&mut bus), 1);
    assert_eq!(expected.ingest_bus(&mut reference), 1);
    let mut block: [f32; 480] = [0.0; 480];
    assert_eq!(expected.pull_interleaved_f32(&mut block), 240);
    let (tx, rx): (mpsc::Sender<Vec<f32>>, mpsc::Receiver<Vec<f32>>) = mpsc::channel();
    let opened: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let opens: Arc<AtomicUsize> = Arc::clone(&opened);
    let worker: PcmOutputWorker = PcmOutputWorker::start(
        Arc::clone(actual.get_core()),
        48_000,
        true,
        move |rate: u32| {
            assert_eq!(rate, 48_000);
            Ok((opens.fetch_add(1, Ordering::Relaxed), 0_usize))
        },
        move |device: &mut (usize, usize), samples: &[f32]| {
            device.1 += 1;
            if *device == (0, 1) {
                return Ok(0);
            }
            if *device == (0, 3) {
                return Err(AudioOutputError::StartFailed(-1));
            }
            let frames: usize = (samples.len() / 2).min(73);
            tx.send(samples[..frames * 2].to_vec()).unwrap();
            Ok(frames)
        },
    )
    .unwrap();
    let mut received: Vec<f32> = Vec::new();
    while received.len() < block.len() {
        received.extend(rx.recv_timeout(Duration::from_secs(2)).unwrap());
    }
    worker.set_paused(true);
    worker.flush();
    drop(worker);
    assert_eq!(received.as_slice(), block.as_slice());
    assert_eq!(opened.load(Ordering::Relaxed), 2);
    assert!(rx.into_iter().all(|samples: Vec<f32>| samples.len() <= 146));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn explicit_output_reports_initialization_failure_without_consuming_audio() {
    let backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let result: Result<PcmOutputWorker, AudioOutputError> = PcmOutputWorker::start(
        Arc::clone(backend.get_core()),
        48_000,
        true,
        |_: u32| Err(AudioOutputError::InitializationFailed(-17)),
        |_: &mut (), _: &[f32]| unreachable!(),
    );
    assert_eq!(
        result.err(),
        Some(AudioOutputError::InitializationFailed(-17))
    );
    assert_eq!(backend.metrics().get_frames_mixed(), 0);
}

#[test]
fn all_twenty_game_sound_cues_synthesize_finite_bounded_non_zero_stereo_pcm() {
    let all_cues: [SoundCue; 20] = [
        SoundCue::Laser,
        SoundCue::Explosion,
        SoundCue::Pickup,
        SoundCue::Bounce,
        SoundCue::Dash,
        SoundCue::UiClick,
        SoundCue::GearShift,
        SoundCue::ExhaustBackfire,
        SoundCue::TurboBoost,
        SoundCue::BrakeScreech,
        SoundCue::CarCollision,
        SoundCue::Checkpoint,
        SoundCue::WaterSplash,
        SoundCue::WaterDroplet,
        SoundCue::WaterSlosh,
        SoundCue::ComboChime,
        SoundCue::WaveClear,
        SoundCue::GameOver,
        SoundCue::Victory,
        SoundCue::Custom(7),
    ];
    for cue in all_cues.into_iter() {
        let mut backend: AudioOutputBackend =
            AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
        let mut bus: AudioBus = AudioBus::default();
        bus.play(cue, 0.85, 0.0, 1.0);
        let ingested: usize = backend.ingest_bus(&mut bus);
        assert_eq!(ingested, 1, "cue {cue:?} must ingest 1 command");
        let mut pcm: Vec<f32> = vec![0.0; 2_048 * 2];
        let pulled: usize = backend.pull_interleaved_f32(pcm.as_mut_slice());
        assert_eq!(pulled, 2_048);
        let (rms, peak): (f32, f32) = measure_rms_and_peak(pcm.as_slice());
        assert!(
            rms > 0.01 && peak > 0.05,
            "cue {cue:?} must synthesize audible stereo PCM (rms={rms:.4}, peak={peak:.4})"
        );
    }
}

#[test]
fn racing_continuous_engine_bed_scales_frequency_with_rpm_and_adds_drift_wind_and_boost() {
    let mut low_rpm_backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    low_rpm_backend.set_continuous_bed(ContinuousAudioBed::racing(
        0.10, 0.5, 0.0, 12, 0.0, 0.0, 0.0,
    ));
    let mut high_rpm_backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    high_rpm_backend.set_continuous_bed(ContinuousAudioBed::racing(
        0.95, 0.9, 0.0, 12, 0.0, 0.0, 0.0,
    ));
    let mut warmup: Vec<f32> = vec![0.0; 4_096 * 2];
    let _: usize = low_rpm_backend.pull_interleaved_f32(warmup.as_mut_slice());
    let _: usize = high_rpm_backend.pull_interleaved_f32(warmup.as_mut_slice());
    let mut low_pcm: Vec<f32> = vec![0.0; 4_096 * 2];
    let mut high_pcm: Vec<f32> = vec![0.0; 4_096 * 2];
    let _: usize = low_rpm_backend.pull_interleaved_f32(low_pcm.as_mut_slice());
    let _: usize = high_rpm_backend.pull_interleaved_f32(high_pcm.as_mut_slice());
    let (low_rms, _): (f32, f32) = measure_rms_and_peak(low_pcm.as_slice());
    let (high_rms, _): (f32, f32) = measure_rms_and_peak(high_pcm.as_slice());
    assert!(low_rms > 0.02 && high_rms > 0.04);
    let low_zc: usize = measure_left_zero_crossings(low_pcm.as_slice());
    let high_zc: usize = measure_left_zero_crossings(high_pcm.as_slice());
    assert!(
        high_zc > low_zc * 2,
        "high-RPM engine zero-crossings ({high_zc}) must significantly exceed idle RPM ({low_zc})"
    );
    let mut drift_wind_backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    drift_wind_backend.set_continuous_bed(ContinuousAudioBed::racing(
        0.75, 1.0, 0.9, 8, 0.85, 0.9, 0.4,
    ));
    let mut full_pcm: Vec<f32> = vec![0.0; 4_096 * 2];
    let _: usize = drift_wind_backend.pull_interleaved_f32(warmup.as_mut_slice());
    let _: usize = drift_wind_backend.pull_interleaved_f32(full_pcm.as_mut_slice());
    let (full_rms, full_peak): (f32, f32) = measure_rms_and_peak(full_pcm.as_slice());
    assert!(full_rms > 0.05 && full_peak <= 1.0);
    let sanitized_bed: ContinuousAudioBed = ContinuousAudioBed::racing(
        f32::NAN,
        f32::INFINITY,
        -2.0,
        2,
        f32::NAN,
        f32::INFINITY,
        -1.0,
    );
    assert_eq!(sanitized_bed.get_engine_rpm_norm(), 0.0);
    assert_eq!(sanitized_bed.get_engine_throttle(), 0.0);
    assert_eq!(sanitized_bed.get_engine_boost(), 0.0);
    assert_eq!(sanitized_bed.get_engine_cylinders(), 4);
    assert_eq!(sanitized_bed.get_tire_slip(), 0.0);
    assert_eq!(sanitized_bed.get_wind_intensity(), 0.0);
    assert_eq!(sanitized_bed.get_water_slosh(), 0.0);
}

#[test]
fn water_continuous_bed_and_session_mute_pause_resume_lifecycle_are_headless_safe() {
    let session: GameAudioSession = GameAudioSession::new();
    session.unlock_from_user_gesture();
    session.set_master_gain(0.9);
    assert!(!session.is_muted());
    session.set_continuous_bed(ContinuousAudioBed::water(0.45, 0.70));
    let mut bus: AudioBus = AudioBus::default();
    bus.play(SoundCue::WaterSplash, 0.8, 0.0, 1.0);
    bus.play(SoundCue::WaterDroplet, 0.6, -0.3, 1.2);
    let ingested: usize = session.ingest_bus(&mut bus);
    assert_eq!(ingested, 2);
    let mut pcm: Vec<f32> = vec![0.0; 4_096 * 2];
    let _: usize = session.pull_interleaved_f32(pcm.as_mut_slice());
    let (active_rms, _): (f32, f32) = measure_rms_and_peak(pcm.as_slice());
    assert!(
        active_rms > 0.015,
        "water continuous bed + splash must produce audible PCM (rms={active_rms:.4})"
    );
    assert_eq!(
        session.metrics().get_driver_kind(),
        AudioDriverKind::PullMixer
    );
    session.set_muted(true);
    assert!(session.is_muted());
    let mut muted_pcm: Vec<f32> = vec![1.0; 512 * 2];
    let _: usize = session.pull_interleaved_f32(muted_pcm.as_mut_slice());
    let (muted_rms, muted_peak): (f32, f32) = measure_rms_and_peak(muted_pcm.as_slice());
    assert_eq!(muted_rms, 0.0);
    assert_eq!(muted_peak, 0.0);
    session.set_muted(false);
    session.set_continuous_bed(ContinuousAudioBed::water(0.5, 0.5));
    session.silence_and_pause();
    let mut paused_pcm: Vec<f32> = vec![1.0; 512 * 2];
    let _: usize = session.pull_interleaved_f32(paused_pcm.as_mut_slice());
    let (paused_rms, _): (f32, f32) = measure_rms_and_peak(paused_pcm.as_slice());
    assert_eq!(paused_rms, 0.0);
    session.resume();
    bus.play(SoundCue::Victory, 0.85, 0.0, 1.0);
    let resumed_count: usize = session.ingest_bus(&mut bus);
    assert_eq!(resumed_count, 1);
    let mut resumed_pcm: Vec<f32> = vec![0.0; 2_048 * 2];
    let _: usize = session.pull_interleaved_f32(resumed_pcm.as_mut_slice());
    let (resumed_rms, _): (f32, f32) = measure_rms_and_peak(resumed_pcm.as_slice());
    assert!(resumed_rms > 0.02);
    let _: usize = session.pump_frame(1.0 / 60.0);
}

#[test]
fn web_audio_bridge_is_strictly_csp_zero_eval_without_function_constructors() {
    let audio_fn_src: &str = include_str!("../../src/game/audio_output/fn.rs");
    let audio_const_src: &str = include_str!("../../src/game/audio_output/const.rs");
    assert!(
        !audio_fn_src.contains("Function::new_no_args")
            && !audio_fn_src.contains("Function::new_with_args")
            && !audio_fn_src.contains("js_sys::eval"),
        "Web Audio bridge must use zero-eval Reflect calls (strict CSP forbids new Function / eval)"
    );
    assert!(
        !audio_const_src.contains("new Function") && !audio_const_src.contains("eval("),
        "Web Audio constants must not embed eval or Function constructor strings"
    );
}

#[cfg(not(target_arch = "wasm32"))]
const SINK_TEST_TIMEOUT: Duration = Duration::from_secs(3);

#[cfg(not(target_arch = "wasm32"))]
const SINK_BLOCK_FRAMES: usize = 240;

#[cfg(not(target_arch = "wasm32"))]
type SinkOpenResultChannel = (
    mpsc::Sender<Result<(), AudioOutputError>>,
    mpsc::Receiver<Result<(), AudioOutputError>>,
);

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpenMode {
    Manual,
    Auto,
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SinkWrite {
    Full,
    Partial(usize),
    Empty,
    Oversized,
    Failed,
    Panic,
}

#[cfg(not(target_arch = "wasm32"))]
struct OpenRequest {
    id: usize,
    rate: u32,
    result: Result<(), AudioOutputError>,
    release: mpsc::Sender<()>,
}

#[cfg(not(target_arch = "wasm32"))]
struct WriteRequest {
    id: usize,
    rate: u32,
    frames: usize,
    mixed_frames: u64,
    pcm: Vec<f32>,
    action: SinkWrite,
    release: mpsc::Sender<()>,
}

#[cfg(not(target_arch = "wasm32"))]
struct FakeSink {
    id: usize,
    rate: u32,
    core: Arc<RwLock<AudioMixerCore>>,
    writes: mpsc::Sender<WriteRequest>,
    dropped: mpsc::Sender<usize>,
    release: mpsc::Receiver<()>,
    release_tx: mpsc::Sender<()>,
    script: VecDeque<SinkWrite>,
}

#[cfg(not(target_arch = "wasm32"))]
impl FakeSink {
    fn write(&mut self, samples: &[f32]) -> Result<usize, AudioOutputError> {
        let action: SinkWrite = self.script.pop_front().unwrap_or(SinkWrite::Full);
        self.writes
            .send(WriteRequest {
                id: self.id,
                rate: self.rate,
                frames: samples.len() / 2,
                mixed_frames: self.core.try_read().unwrap().get_frames_mixed(),
                pcm: samples.to_vec(),
                action,
                release: self.release_tx.clone(),
            })
            .unwrap();
        self.release.recv_timeout(SINK_TEST_TIMEOUT).unwrap();
        match action {
            SinkWrite::Full => Ok(samples.len() / 2),
            SinkWrite::Partial(count) => Ok(count),
            SinkWrite::Empty => Ok(0),
            SinkWrite::Oversized => Ok(SINK_BLOCK_FRAMES + 1),
            SinkWrite::Failed => Err(AudioOutputError::StartFailed(-3)),
            SinkWrite::Panic => panic!("fake sink write panic"),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for FakeSink {
    fn drop(&mut self) {
        assert!(
            self.core.try_read().is_ok(),
            "device closed under the mixer lock"
        );
        let _: Option<()> = self.dropped.send(self.id).ok();
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct LateOpenSink {
    dropped: mpsc::Sender<()>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Drop for LateOpenSink {
    fn drop(&mut self) {
        let _: Option<()> = self.dropped.send(()).ok();
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct WorkerRig {
    worker: PcmOutputWorker,
    backend: AudioOutputBackend,
    opens: mpsc::Receiver<OpenRequest>,
    writes: mpsc::Receiver<WriteRequest>,
    drops: mpsc::Receiver<usize>,
    open_results: mpsc::Sender<Result<(), AudioOutputError>>,
    scripts: mpsc::Sender<Vec<SinkWrite>>,
    open_modes: mpsc::Sender<OpenMode>,
}

#[cfg(not(target_arch = "wasm32"))]
impl WorkerRig {
    fn new() -> Self {
        let backend: AudioOutputBackend =
            AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
        let core: Arc<RwLock<AudioMixerCore>> = Arc::clone(backend.get_core());
        let sink_core: Arc<RwLock<AudioMixerCore>> = Arc::clone(&core);
        let (opens_tx, opens): (mpsc::Sender<OpenRequest>, mpsc::Receiver<OpenRequest>) =
            mpsc::channel();
        let (writes_tx, writes): (mpsc::Sender<WriteRequest>, mpsc::Receiver<WriteRequest>) =
            mpsc::channel();
        let (drops_tx, drops): (mpsc::Sender<usize>, mpsc::Receiver<usize>) = mpsc::channel();
        let (open_results, open_results_tx): SinkOpenResultChannel = mpsc::channel();
        let (scripts, scripts_rx): (mpsc::Sender<Vec<SinkWrite>>, mpsc::Receiver<Vec<SinkWrite>>) =
            mpsc::channel();
        let (open_modes, open_modes_rx): (mpsc::Sender<OpenMode>, mpsc::Receiver<OpenMode>) =
            mpsc::channel();
        let mut next_id: usize = 0;
        let worker: PcmOutputWorker = PcmOutputWorker::start(
            core,
            48_000,
            false,
            move |rate: u32| {
                assert!(sink_core.try_read().is_ok());
                let id: usize = next_id;
                next_id += 1;
                let (open_tx, open_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
                let result: Result<(), AudioOutputError> =
                    open_results_tx.try_recv().unwrap_or(Ok(()));
                let mode: OpenMode = open_modes_rx.try_recv().unwrap_or(OpenMode::Manual);
                opens_tx
                    .send(OpenRequest {
                        id,
                        rate,
                        result,
                        release: open_tx,
                    })
                    .unwrap();
                result?;
                if mode == OpenMode::Manual {
                    open_rx.recv_timeout(SINK_TEST_TIMEOUT).unwrap();
                }
                let (write_tx, write_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
                let script: Vec<SinkWrite> = scripts_rx.try_recv().unwrap_or_default();
                Ok(FakeSink {
                    id,
                    rate,
                    core: sink_core.clone(),
                    writes: writes_tx.clone(),
                    dropped: drops_tx.clone(),
                    release: write_rx,
                    release_tx: write_tx,
                    script: script.into(),
                })
            },
            |sink: &mut FakeSink, samples: &[f32]| sink.write(samples),
        )
        .unwrap();
        Self {
            backend,
            worker,
            opens,
            writes,
            drops,
            open_results,
            scripts,
            open_modes,
        }
    }

    fn activate(&mut self) {
        self.backend
            .set_continuous_bed(ContinuousAudioBed::water(0.5, 0.5));
        self.worker.wake();
    }

    fn next_open(&self) -> OpenRequest {
        self.opens.recv_timeout(SINK_TEST_TIMEOUT).unwrap()
    }

    fn next_write(&self) -> WriteRequest {
        self.writes.recv_timeout(SINK_TEST_TIMEOUT).unwrap()
    }

    fn next_drop(&self) -> usize {
        self.drops.recv_timeout(SINK_TEST_TIMEOUT).unwrap()
    }

    fn release_open(&self, open: &OpenRequest) {
        assert_eq!(open.result, Ok(()));
        open.release.send(()).unwrap();
    }

    fn release_write(&self, write: &WriteRequest) {
        write.release.send(()).unwrap();
    }

    fn queue_open_result(&self, result: Result<(), AudioOutputError>) {
        self.open_results.send(result).unwrap();
    }

    fn queue_script(&self, script: Vec<SinkWrite>) {
        self.scripts.send(script).unwrap();
    }

    fn queue_auto_open(&self) {
        self.open_modes.send(OpenMode::Auto).unwrap();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn assert_audible_bounded_pcm(write: &WriteRequest) {
    assert_eq!(write.pcm.len(), write.frames * 2);
    assert!(
        write
            .pcm
            .iter()
            .all(|sample: &f32| sample.is_finite() && sample.abs() <= 1.0001)
    );
    assert!(write.pcm.iter().any(|sample: &f32| sample.abs() > 0.0));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn ordinary_pause_preserves_exact_partial_block_after_backpressure() {
    let mut rig: WorkerRig = WorkerRig::new();
    rig.queue_script(vec![
        SinkWrite::Empty,
        SinkWrite::Empty,
        SinkWrite::Partial(73),
    ]);
    rig.activate();
    let initial: OpenRequest = rig.next_open();
    rig.release_open(&initial);
    let original: WriteRequest = rig.next_write();
    assert_audible_bounded_pcm(&original);
    rig.release_write(&original);
    let full_queue: WriteRequest = rig.next_write();
    rig.release_write(&full_queue);
    let partial: WriteRequest = rig.next_write();
    rig.worker.set_paused(true);
    rig.release_write(&partial);
    assert_eq!(rig.next_drop(), initial.id);
    assert_eq!(full_queue.id, initial.id);
    assert_eq!(partial.id, initial.id);
    assert_eq!(full_queue.pcm, original.pcm);
    assert_eq!(partial.pcm, original.pcm);
    assert_eq!(partial.action, SinkWrite::Partial(73));
    rig.worker.set_paused(false);
    let reopened: OpenRequest = rig.next_open();
    rig.release_open(&reopened);
    let remainder: WriteRequest = rig.next_write();
    rig.worker.set_paused(true);
    rig.release_write(&remainder);
    assert_eq!(rig.next_drop(), reopened.id);
    assert_ne!(initial.id, reopened.id);
    assert_eq!(remainder.frames, SINK_BLOCK_FRAMES - 73);
    assert_eq!(remainder.mixed_frames, original.mixed_frames);
    let mut stream: Vec<f32> = partial.pcm[..73 * 2].to_vec();
    stream.extend_from_slice(&remainder.pcm);
    assert_eq!(stream, original.pcm);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn aaudio_write_backpressure_does_not_report_a_device_failure() {
    assert_eq!(aaudio_write_result(-884), Ok(0));
    assert_eq!(aaudio_write_result(0), Ok(0));
    assert_eq!(aaudio_write_result(73), Ok(73));
    assert_eq!(aaudio_write_result(240), Ok(240));
    assert_eq!(
        aaudio_write_result(-899),
        Err(AudioOutputError::StartFailed(-899))
    );
    assert_eq!(
        aaudio_write_result(-885),
        Err(AudioOutputError::StartFailed(-885))
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn lazy_worker_pause_releases_device_and_resume_reopens_it() {
    let mut rig: WorkerRig = WorkerRig::new();
    rig.activate();
    let first_open: OpenRequest = rig.next_open();
    assert_eq!(first_open.id, 0);
    assert_eq!(first_open.result, Ok(()));
    rig.release_open(&first_open);
    let first_write: WriteRequest = rig.next_write();
    assert_eq!(first_write.id, 0);
    assert_eq!(first_write.frames, SINK_BLOCK_FRAMES);
    assert_audible_bounded_pcm(&first_write);
    rig.worker.set_paused(true);
    rig.release_write(&first_write);
    assert_eq!(rig.next_drop(), 0);
    rig.worker.set_paused(false);
    let second_open: OpenRequest = rig.next_open();
    assert_eq!(second_open.id, 1);
    rig.release_open(&second_open);
    let second_write: WriteRequest = rig.next_write();
    assert_eq!(second_write.id, 1);
    assert_eq!(second_write.frames, SINK_BLOCK_FRAMES);
    assert_audible_bounded_pcm(&second_write);
    rig.worker.set_paused(true);
    rig.release_write(&second_write);
    assert_eq!(rig.next_drop(), 1);
    drop(rig.worker);
    assert!(rig.writes.recv_timeout(SINK_TEST_TIMEOUT).is_err());
    assert!(rig.opens.recv_timeout(SINK_TEST_TIMEOUT).is_err());
}

#[test]
fn backend_rate_change_updates_the_mixer_and_invalidates_old_pcm_immediately() {
    let mut backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let mut config: AudioOutputConfig = backend.get_config();
    assert_eq!(backend.get_config().get_sample_rate_hz(), 48_000);
    backend.enqueue_command(AudioCommand::new(SoundCue::UiClick, 0.8, 0.0, 1.0));
    assert_eq!(backend.mix_into_ring(64), 64);
    assert_eq!(backend.metrics().get_ring_buffered_frames(), 64);
    config.set_sample_rate_hz(44_100);
    let _: &mut AudioOutputBackend = backend.set_config(config);
    assert_eq!(backend.get_config().get_sample_rate_hz(), 44_100);
    assert_eq!(backend.get_core().try_read().unwrap().get_config(), config);
    assert_eq!(backend.metrics().get_ring_buffered_frames(), 0);
    backend.set_master_gain(backend.get_config().get_master_gain());
    assert_eq!(
        backend
            .get_core()
            .try_read()
            .unwrap()
            .get_config()
            .get_sample_rate_hz(),
        44_100
    );
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn worker_reopens_at_the_mixer_rate_and_discards_the_old_partial_block() {
    let mut reference: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    reference.set_continuous_bed(ContinuousAudioBed::water(0.5, 0.5));
    let mut old_reference: [f32; SINK_BLOCK_FRAMES * 2] = [0.0; SINK_BLOCK_FRAMES * 2];
    let _: usize = reference.pull_interleaved_f32(&mut old_reference);
    let mut reference_config: AudioOutputConfig = reference.get_config();
    reference_config.set_sample_rate_hz(44_100);
    reference
        .get_core()
        .try_write()
        .unwrap()
        .set_config(reference_config);
    let mut first_new_reference: [f32; SINK_BLOCK_FRAMES * 2] = [0.0; SINK_BLOCK_FRAMES * 2];
    let _: usize = reference.pull_interleaved_f32(&mut first_new_reference);
    let mut second_new_reference: [f32; SINK_BLOCK_FRAMES * 2] = [0.0; SINK_BLOCK_FRAMES * 2];
    let _: usize = reference.pull_interleaved_f32(&mut second_new_reference);
    let mut rig: WorkerRig = WorkerRig::new();
    rig.queue_script(vec![
        SinkWrite::Partial(60),
        SinkWrite::Full,
        SinkWrite::Full,
        SinkWrite::Full,
    ]);
    rig.activate();
    let first_open: OpenRequest = rig.next_open();
    assert_eq!(first_open.rate, 48_000);
    rig.release_open(&first_open);
    let first_write: WriteRequest = rig.next_write();
    assert_eq!(first_write.pcm.as_slice(), old_reference.as_slice());
    rig.release_write(&first_write);
    let partial_write: WriteRequest = rig.next_write();
    assert_eq!(partial_write.frames, SINK_BLOCK_FRAMES - 60);
    let mut config: AudioOutputConfig = rig.backend.get_config();
    config.set_sample_rate_hz(44_100);
    rig.backend.set_config(config);
    rig.backend
        .set_master_gain(rig.backend.get_config().get_master_gain());
    rig.queue_auto_open();
    rig.worker.wake();
    rig.release_write(&partial_write);
    let after_change_write: WriteRequest = rig.next_write();
    rig.release_write(&after_change_write);
    let next_write: WriteRequest = rig.next_write();
    rig.worker.set_paused(true);
    rig.release_write(&next_write);
    assert_eq!(rig.next_drop(), 0);
    assert_eq!(rig.next_drop(), 1);
    assert_eq!(next_write.rate, 44_100);
    assert_eq!(next_write.id, 1);
    assert_eq!(after_change_write.rate, 44_100);
    assert_eq!(after_change_write.frames, SINK_BLOCK_FRAMES);
    assert_eq!(next_write.pcm.as_slice(), second_new_reference.as_slice());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn flush_discards_partial_tail_and_reopens_with_fresh_pcm() {
    let mut reference: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    reference.set_continuous_bed(ContinuousAudioBed::water(0.5, 0.5));
    let mut first_reference: [f32; SINK_BLOCK_FRAMES * 2] = [0.0; SINK_BLOCK_FRAMES * 2];
    assert_eq!(
        reference.pull_interleaved_f32(&mut first_reference),
        SINK_BLOCK_FRAMES
    );
    let mut reopened_reference: [f32; SINK_BLOCK_FRAMES * 2] = [0.0; SINK_BLOCK_FRAMES * 2];
    assert_eq!(
        reference.pull_interleaved_f32(&mut reopened_reference),
        SINK_BLOCK_FRAMES
    );
    let mut rig: WorkerRig = WorkerRig::new();
    rig.queue_script(vec![SinkWrite::Partial(60), SinkWrite::Full]);
    rig.activate();
    let first_open: OpenRequest = rig.next_open();
    rig.release_open(&first_open);
    let first_write: WriteRequest = rig.next_write();
    assert_eq!(first_write.mixed_frames, 240);
    assert_eq!(first_write.pcm.as_slice(), first_reference.as_slice());
    rig.release_write(&first_write);
    let partial_write: WriteRequest = rig.next_write();
    assert_eq!(partial_write.mixed_frames, 240);
    assert_eq!(partial_write.frames, SINK_BLOCK_FRAMES - 60);
    assert_eq!(partial_write.pcm.as_slice(), &first_reference[120..]);
    rig.worker.flush();
    rig.release_write(&partial_write);
    assert_eq!(rig.next_drop(), 0);
    let reopened_open: OpenRequest = rig.next_open();
    assert_eq!(reopened_open.id, 1);
    rig.release_open(&reopened_open);
    let reopened_write: WriteRequest = rig.next_write();
    assert_eq!(reopened_write.id, 1);
    assert_eq!(reopened_write.mixed_frames, 480);
    assert_eq!(reopened_write.frames, SINK_BLOCK_FRAMES);
    assert_eq!(reopened_write.pcm.as_slice(), reopened_reference.as_slice());
    rig.worker.set_paused(true);
    rig.release_write(&reopened_write);
    assert_eq!(rig.next_drop(), 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn failed_open_zero_oversized_and_failed_writes_recover_deterministically() {
    let mut rig: WorkerRig = WorkerRig::new();
    rig.queue_open_result(Err(AudioOutputError::StartFailed(-2)));
    rig.queue_script(vec![SinkWrite::Empty, SinkWrite::Oversized]);
    rig.queue_script(vec![SinkWrite::Failed]);
    rig.activate();
    let failed_open: OpenRequest = rig.next_open();
    assert_eq!(failed_open.id, 0);
    assert_eq!(failed_open.result, Err(AudioOutputError::StartFailed(-2)));
    let retry_open: OpenRequest = rig.next_open();
    assert_eq!(retry_open.id, 1);
    assert_eq!(retry_open.result, Ok(()));
    rig.release_open(&retry_open);
    let empty_write: WriteRequest = rig.next_write();
    assert_eq!(empty_write.id, 1);
    assert_eq!(empty_write.action, SinkWrite::Empty);
    assert_eq!(empty_write.frames, SINK_BLOCK_FRAMES);
    assert_audible_bounded_pcm(&empty_write);
    rig.release_write(&empty_write);
    let oversized_write: WriteRequest = rig.next_write();
    assert_eq!(oversized_write.id, 1);
    assert_eq!(oversized_write.action, SinkWrite::Oversized);
    assert_eq!(oversized_write.frames, SINK_BLOCK_FRAMES);
    assert_eq!(oversized_write.pcm, empty_write.pcm);
    rig.release_write(&oversized_write);
    assert_eq!(rig.next_drop(), 1);
    let failed_write_open: OpenRequest = rig.next_open();
    assert_eq!(failed_write_open.id, 2);
    rig.release_open(&failed_write_open);
    let failed_write: WriteRequest = rig.next_write();
    assert_eq!(failed_write.id, 2);
    assert_eq!(failed_write.action, SinkWrite::Failed);
    rig.release_write(&failed_write);
    assert_eq!(rig.next_drop(), 2);
    let recovered_open: OpenRequest = rig.next_open();
    assert_eq!(recovered_open.id, 3);
    rig.release_open(&recovered_open);
    let recovered_write: WriteRequest = rig.next_write();
    assert_eq!(recovered_write.id, 3);
    assert_audible_bounded_pcm(&recovered_write);
    rig.worker.set_paused(true);
    rig.release_write(&recovered_write);
    assert_eq!(rig.next_drop(), 3);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn muted_and_idle_devices_close_after_grace_and_open_lazily_again() {
    let mut rig: WorkerRig = WorkerRig::new();
    rig.activate();
    let first_open: OpenRequest = rig.next_open();
    rig.release_open(&first_open);
    let muted_write: WriteRequest = rig.next_write();
    rig.backend.set_muted(true);
    rig.worker.wake();
    rig.release_write(&muted_write);
    assert_eq!(rig.next_drop(), 0);
    rig.backend.set_muted(false);
    rig.worker.wake();
    let second_open: OpenRequest = rig.next_open();
    assert_eq!(second_open.id, 1);
    rig.release_open(&second_open);
    let idle_write: WriteRequest = rig.next_write();
    rig.backend.clear_all_sound();
    rig.worker.wake();
    rig.release_write(&idle_write);
    assert_eq!(rig.next_drop(), 1);
    rig.activate();
    let third_open: OpenRequest = rig.next_open();
    assert_eq!(third_open.id, 2);
    rig.release_open(&third_open);
    let final_write: WriteRequest = rig.next_write();
    assert_eq!(final_write.id, 2);
    assert_audible_bounded_pcm(&final_write);
    rig.worker.set_paused(true);
    rig.release_write(&final_write);
    assert_eq!(rig.next_drop(), 2);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn worker_shutdown_joins_paused_owner() {
    let mut rig: WorkerRig = WorkerRig::new();
    rig.activate();
    let open: OpenRequest = rig.next_open();
    rig.release_open(&open);
    let write: WriteRequest = rig.next_write();
    rig.worker.set_paused(true);
    rig.release_write(&write);
    assert_eq!(rig.next_drop(), 0);
    drop(rig.worker);
    assert!(rig.writes.recv_timeout(SINK_TEST_TIMEOUT).is_err());
    assert!(rig.opens.recv_timeout(SINK_TEST_TIMEOUT).is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn worker_shutdown_propagates_sink_panics() {
    let mut rig: WorkerRig = WorkerRig::new();
    rig.queue_script(vec![SinkWrite::Panic]);
    rig.activate();
    let open: OpenRequest = rig.next_open();
    rig.release_open(&open);
    let write: WriteRequest = rig.next_write();
    assert_eq!(write.action, SinkWrite::Panic);
    let panic_result: Result<(), Box<dyn Any + Send>> = catch_unwind(AssertUnwindSafe(|| {
        rig.release_write(&write);
        drop(rig.worker);
    }));
    assert!(panic_result.is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn explicit_start_timeout_stops_a_late_open_handoff() {
    let backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let core: Arc<RwLock<AudioMixerCore>> = Arc::clone(backend.get_core());
    let (entered_tx, entered_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (release_tx, release_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (opened_tx, opened_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (dropped_tx, dropped_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let starter: JoinHandle<Result<PcmOutputWorker, AudioOutputError>> = thread::spawn(move || {
        PcmOutputWorker::start(
            core,
            48_000,
            true,
            move |_: u32| {
                entered_tx.send(()).unwrap();
                release_rx.recv_timeout(SINK_TEST_TIMEOUT).unwrap();
                opened_tx.send(()).unwrap();
                Ok(LateOpenSink {
                    dropped: dropped_tx.clone(),
                })
            },
            |_: &mut LateOpenSink, _: &[f32]| unreachable!(),
        )
    });
    entered_rx.recv_timeout(SINK_TEST_TIMEOUT).unwrap();
    let result: Result<PcmOutputWorker, AudioOutputError> = starter.join().unwrap();
    assert_eq!(result.err(), Some(AudioOutputError::DriverUnavailable));
    release_tx.send(()).unwrap();
    opened_rx.recv_timeout(SINK_TEST_TIMEOUT).unwrap();
    dropped_rx.recv_timeout(SINK_TEST_TIMEOUT).unwrap();
}

#[test]
fn muted_empty_bus_ingestion_wakes_without_consuming_commands() {
    let mut backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let mut bus: AudioBus = AudioBus::default();
    bus.set_muted(true);
    assert_eq!(backend.ingest_bus(&mut bus), 0);
    assert_eq!(backend.metrics().get_commands_ingested(), 0);
    assert_eq!(backend.metrics().get_frames_mixed(), 0);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn ingest_bus_mute_discards_the_partial_block_and_unmute_wakes_the_worker() {
    let mut rig: WorkerRig = WorkerRig::new();
    rig.queue_script(vec![SinkWrite::Partial(60), SinkWrite::Full]);
    rig.activate();
    let first_open: OpenRequest = rig.next_open();
    rig.release_open(&first_open);
    let first_write: WriteRequest = rig.next_write();
    let mut bus: AudioBus = AudioBus::default();
    bus.set_muted(true);
    assert_eq!(rig.backend.ingest_bus(&mut bus), 0);
    rig.release_write(&first_write);
    let late_write: Result<WriteRequest, mpsc::RecvTimeoutError> =
        rig.writes.recv_timeout(SINK_TEST_TIMEOUT);
    if let Ok(write) = late_write.as_ref() {
        rig.release_write(write);
    }
    assert!(late_write.is_err());
    assert_eq!(rig.next_drop(), 0);
    bus.set_muted(false);
    assert_eq!(rig.backend.ingest_bus(&mut bus), 0);
    let reopened_open: OpenRequest = rig.next_open();
    assert_eq!(reopened_open.id, 1);
    rig.release_open(&reopened_open);
    let resumed_write: WriteRequest = rig.next_write();
    assert_audible_bounded_pcm(&resumed_write);
    rig.worker.set_paused(true);
    rig.release_write(&resumed_write);
    assert_eq!(rig.next_drop(), 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn muted_worker_advances_voices_without_opening_the_device_and_resumes_with_fresh_pcm() {
    let mut rig: WorkerRig = WorkerRig::new();
    let (progress_tx, progress_rx): (SyncSender<u64>, Receiver<u64>) = sync_channel(4);
    rig.worker.set_muted_progress(progress_tx);
    rig.backend
        .enqueue_command(AudioCommand::new(SoundCue::UiClick, 0.8, 0.0, 1.0));
    assert_eq!(rig.backend.metrics().get_active_voices(), 1);
    rig.queue_script(vec![SinkWrite::Partial(60)]);
    rig.activate();
    let first_open: OpenRequest = rig.next_open();
    rig.release_open(&first_open);
    let first_write: WriteRequest = rig.next_write();
    rig.backend.set_muted(true);
    rig.worker.wake();
    rig.release_write(&first_write);
    assert_eq!(rig.next_drop(), 0);
    let progressed: Result<u64, mpsc::RecvTimeoutError> =
        progress_rx.recv_timeout(SINK_TEST_TIMEOUT);
    let mut muted_frames: u64 = match progressed {
        Ok(frames) => frames,
        Err(error) => {
            rig.worker.set_paused(true);
            panic!("muted worker must advance the mixer: {error}");
        }
    };
    for _ in 0..2 {
        let progressed: Result<u64, mpsc::RecvTimeoutError> =
            progress_rx.recv_timeout(SINK_TEST_TIMEOUT);
        muted_frames = match progressed {
            Ok(frames) => frames,
            Err(error) => {
                rig.worker.set_paused(true);
                panic!("muted worker must keep advancing the mixer: {error}");
            }
        };
    }
    assert!(muted_frames >= SINK_BLOCK_FRAMES as u64 * 4);
    assert_eq!(rig.backend.metrics().get_active_voices(), 0);
    assert!(rig.writes.try_recv().is_err());
    assert!(rig.opens.try_recv().is_err());
    let before_direct_pull: u64 = rig.backend.metrics().get_frames_mixed();
    let mut muted_pcm: [f32; SINK_BLOCK_FRAMES * 2] = [1.0; SINK_BLOCK_FRAMES * 2];
    assert_eq!(
        rig.backend.pull_interleaved_f32(&mut muted_pcm),
        SINK_BLOCK_FRAMES
    );
    assert!(muted_pcm.iter().all(|sample: &f32| *sample == 0.0));
    assert!(
        rig.backend.metrics().get_frames_mixed() >= before_direct_pull + SINK_BLOCK_FRAMES as u64
    );
    rig.backend.set_muted(false);
    rig.worker.wake();
    let resumed_open: OpenRequest = rig.next_open();
    assert_eq!(resumed_open.id, 1);
    rig.release_open(&resumed_open);
    let resumed_write: WriteRequest = rig.next_write();
    assert_eq!(resumed_write.frames, SINK_BLOCK_FRAMES);
    assert_audible_bounded_pcm(&resumed_write);
    rig.worker.set_paused(true);
    rig.release_write(&resumed_write);
    assert_eq!(rig.next_drop(), 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn mix_into_ring_returns_zero_while_current_thread_cannot_acquire_mixer() {
    let mut backend: AudioOutputBackend =
        AudioOutputBackend::new_pull_mixer(AudioOutputConfig::default());
    let core: Arc<RwLock<AudioMixerCore>> = Arc::clone(backend.get_core());
    let (held_tx, held_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let (release_tx, release_rx): (mpsc::Sender<()>, mpsc::Receiver<()>) = mpsc::channel();
    let holder: JoinHandle<()> = thread::spawn(move || {
        let guard: RwLockWriteGuard<'_, AudioMixerCore> = core.blocking_write();
        held_tx.send(()).unwrap();
        release_rx.recv().unwrap();
        drop(guard);
    });
    held_rx.recv_timeout(SINK_TEST_TIMEOUT).unwrap();
    let runtime: runtime::Runtime = runtime::Builder::new_current_thread().build().unwrap();
    let mixed: usize = runtime.block_on(async { backend.mix_into_ring(240) });
    assert_eq!(mixed, 0);
    release_tx.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(backend.mix_into_ring(240), 240);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn pcm_worker_sample_rate_round_trip_discards_stale_partial_block_and_reopens_device() {
    let mut rig: WorkerRig = WorkerRig::new();
    rig.queue_script(vec![SinkWrite::Partial(73), SinkWrite::Full]);
    rig.activate();
    let first_open: OpenRequest = rig.next_open();
    assert_eq!(first_open.id, 0);
    assert_eq!(first_open.rate, 48_000);
    rig.release_open(&first_open);
    let partial_write: WriteRequest = rig.next_write();
    assert_eq!(partial_write.id, 0);
    assert_eq!(partial_write.frames, SINK_BLOCK_FRAMES);
    let mut mid_config: AudioOutputConfig = rig.backend.get_config();
    mid_config.set_sample_rate_hz(44_100);
    let _: &mut AudioOutputBackend = rig.backend.set_config(mid_config);
    let mut roundtrip_config: AudioOutputConfig = rig.backend.get_config();
    roundtrip_config.set_sample_rate_hz(48_000);
    let _: &mut AudioOutputBackend = rig.backend.set_config(roundtrip_config);
    rig.release_write(&partial_write);
    assert_eq!(rig.next_drop(), 0);
    let reopened: OpenRequest = rig.next_open();
    assert_eq!(reopened.id, 1);
    assert_eq!(reopened.rate, 48_000);
    rig.release_open(&reopened);
    let fresh_write: WriteRequest = rig.next_write();
    assert_eq!(fresh_write.id, 1);
    assert_eq!(fresh_write.frames, SINK_BLOCK_FRAMES);
    assert_audible_bounded_pcm(&fresh_write);
    rig.worker.set_paused(true);
    rig.release_write(&fresh_write);
    assert_eq!(rig.next_drop(), 1);
}

#[test]
fn game_audio_session_pre_backend_gesture_unlock_produces_audio_without_mute_toggle() {
    assert!(GameAudioSession::unlock_web_audio_from_user_gesture());
    let session: GameAudioSession = GameAudioSession::with_headless(true);
    assert!(!session.is_muted());
    session.set_muted(false);
    session.unlock_from_user_gesture();
    session.resume();
    let mut bus: AudioBus = AudioBus::default();
    bus.play(SoundCue::Laser, 0.85, 0.0, 1.0);
    assert_eq!(session.ingest_bus(&mut bus), 1);
    session.set_continuous_bed(ContinuousAudioBed::water(0.65, 0.45));
    session.unlock_from_user_gesture();
    session.resume();
    let mut initial_pcm: [f32; 512] = [0.0; 512];
    let pulled: usize = session.pull_interleaved_f32(&mut initial_pcm);
    assert_eq!(pulled, 256);
    assert!(
        initial_pcm
            .iter()
            .all(|sample: &f32| sample.is_finite() && sample.abs() <= 1.0001)
    );
    assert!(initial_pcm.iter().any(|sample: &f32| sample.abs() > 0.001));
    session.set_muted(true);
    assert!(session.is_muted());
    session.set_muted(false);
    assert!(!session.is_muted());
    session.silence_and_pause();
    let mut paused_pcm: [f32; 256] = [1.0; 256];
    let _: usize = session.pull_interleaved_f32(&mut paused_pcm);
    assert!(paused_pcm.iter().all(|sample: &f32| *sample == 0.0));
    session.resume();
    session.set_continuous_bed(ContinuousAudioBed::water(0.65, 0.45));
    let mut resumed_pcm: [f32; 512] = [0.0; 512];
    let _: usize = session.pull_interleaved_f32(&mut resumed_pcm);
    assert!(resumed_pcm.iter().any(|sample: &f32| sample.abs() > 0.001));
}

#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
#[test]
fn linux_alsa_pcm_sink_covers_open_params_nonblock_write_errors_and_drop() {
    unsafe extern "C" fn fake_open_ok(
        pcm: *mut *mut c_void,
        _name: *const c_char,
        _stream: i32,
        _mode: i32,
    ) -> i32 {
        unsafe {
            *pcm = 0x1000_usize as *mut c_void;
        }
        0
    }
    unsafe extern "C" fn fake_open_null(
        pcm: *mut *mut c_void,
        _name: *const c_char,
        _stream: i32,
        _mode: i32,
    ) -> i32 {
        unsafe {
            *pcm = null_mut();
        }
        0
    }
    unsafe extern "C" fn fake_open_err(
        _pcm: *mut *mut c_void,
        _name: *const c_char,
        _stream: i32,
        _mode: i32,
    ) -> i32 {
        -16
    }
    unsafe extern "C" fn fake_set_params_ok(
        _pcm: *mut c_void,
        _fmt: i32,
        _access: i32,
        _ch: u32,
        _rate: u32,
        _resample: i32,
        _latency: u32,
    ) -> i32 {
        0
    }
    unsafe extern "C" fn fake_set_params_err(
        _pcm: *mut c_void,
        _fmt: i32,
        _access: i32,
        _ch: u32,
        _rate: u32,
        _resample: i32,
        _latency: u32,
    ) -> i32 {
        -22
    }
    unsafe extern "C" fn fake_nonblock_ok(_pcm: *mut c_void, _nb: i32) -> i32 {
        0
    }
    unsafe extern "C" fn fake_nonblock_err(_pcm: *mut c_void, _nb: i32) -> i32 {
        -19
    }
    unsafe extern "C" fn fake_writei_ok(
        _pcm: *mut c_void,
        _buf: *const c_void,
        frames: usize,
    ) -> isize {
        frames as isize
    }
    unsafe extern "C" fn fake_writei_eagain(
        _pcm: *mut c_void,
        _buf: *const c_void,
        _frames: usize,
    ) -> isize {
        ALSA_EAGAIN as isize
    }
    unsafe extern "C" fn fake_writei_err(
        _pcm: *mut c_void,
        _buf: *const c_void,
        _frames: usize,
    ) -> isize {
        -32
    }
    unsafe extern "C" fn fake_writei_over(
        _pcm: *mut c_void,
        _buf: *const c_void,
        frames: usize,
    ) -> isize {
        (frames + 1) as isize
    }
    unsafe extern "C" fn fake_simple_ok(_pcm: *mut c_void) -> i32 {
        0
    }
    assert_eq!(sanitize_sample(f32::NAN), 0);
    assert_eq!(sanitize_sample(2.0), i16::MAX);
    assert_eq!(sanitize_sample(-2.0), -i16::MAX);
    assert!(sanitize_sample(0.5) > 0);
    assert!(resolve_symbol(null_mut(), "bad\0sym").is_null());
    assert_eq!(
        AlsaPcmApi::load(null_mut()).unwrap_err(),
        AudioOutputError::DriverUnavailable
    );
    assert_eq!(
        NativePcmSink::open(0).unwrap_err(),
        AudioOutputError::InitializationFailed(ALSA_EINVAL)
    );
    let base_api: AlsaPcmApi = AlsaPcmApi {
        library: 0x2000_usize as *mut c_void,
        open: fake_open_ok,
        set_params: fake_set_params_ok,
        nonblock: fake_nonblock_ok,
        writei: fake_writei_ok,
        drop_pcm: fake_simple_ok,
        close: fake_simple_ok,
        close_library: fake_simple_ok,
    };
    let mut err_open_api: AlsaPcmApi = base_api;
    err_open_api.set_open(fake_open_err);
    assert_eq!(
        NativePcmSink::open_with_api(err_open_api, 48_000).unwrap_err(),
        AudioOutputError::InitializationFailed(-16)
    );
    let mut null_open_api: AlsaPcmApi = base_api;
    null_open_api.set_open(fake_open_null);
    assert_eq!(
        NativePcmSink::open_with_api(null_open_api, 48_000).unwrap_err(),
        AudioOutputError::InitializationFailed(ALSA_EIO)
    );
    let mut bad_params_api: AlsaPcmApi = base_api;
    bad_params_api.set_set_params(fake_set_params_err);
    assert_eq!(
        NativePcmSink::open_with_api(bad_params_api, 48_000).unwrap_err(),
        AudioOutputError::InitializationFailed(-22)
    );
    let mut bad_nb_api: AlsaPcmApi = base_api;
    bad_nb_api.set_nonblock(fake_nonblock_err);
    assert_eq!(
        NativePcmSink::open_with_api(bad_nb_api, 48_000).unwrap_err(),
        AudioOutputError::InitializationFailed(-19)
    );
    let mut sink: NativePcmSink = NativePcmSink::open_with_api(base_api, 48_000).unwrap();
    assert_eq!(sink.write(&[]).unwrap(), 0);
    let pcm_in: [f32; 6] = [0.5, -0.5, f32::NAN, 2.0, -2.0, 0.25];
    assert_eq!(sink.write(&pcm_in).unwrap(), 3);
    sink.get_mut_api().set_writei(fake_writei_eagain);
    assert_eq!(sink.write(&pcm_in).unwrap(), 0);
    sink.get_mut_api().set_writei(fake_writei_err);
    assert_eq!(
        sink.write(&pcm_in).unwrap_err(),
        AudioOutputError::StartFailed(-32)
    );
    sink.get_mut_api().set_writei(fake_writei_over);
    assert_eq!(
        sink.write(&pcm_in).unwrap_err(),
        AudioOutputError::StartFailed(ALSA_EIO)
    );
    drop(sink);
}

#[test]
fn audio_bus_play_tone_synthesis_and_waveforms() {
    assert_eq!(ToneWave::from_name("sine"), ToneWave::Sine);
    assert_eq!(ToneWave::from_name("SQUARE"), ToneWave::Square);
    assert_eq!(ToneWave::from_name(" triangle "), ToneWave::Triangle);
    assert_eq!(ToneWave::from_name("saw"), ToneWave::Saw);
    assert_eq!(ToneWave::from_name("sawtooth"), ToneWave::Saw);
    assert_eq!(ToneWave::from_name("custom"), ToneWave::Sine);
    let mut bus: AudioBus = AudioBus::default();
    assert!(bus.drain_tones().is_empty());
    bus.play_tone(440.0, 60, ToneWave::Sine, 0.0);
    assert!(bus.drain_tones().is_empty());
    bus.set_muted(true);
    bus.play_tone(440.0, 60, ToneWave::Square, 0.8);
    assert!(bus.drain_tones().is_empty());
    bus.set_muted(false);
    bus.play_tone(440.0, 40, ToneWave::Sine, 0.9);
    bus.play_tone(880.0, 40, ToneWave::Square, 0.7);
    bus.play_tone(220.0, 40, ToneWave::Triangle, 0.6);
    bus.play_tone(330.0, 40, ToneWave::Saw, 0.8);
    let drained: Vec<ToneCommand> = bus.drain_tones();
    assert_eq!(drained.len(), 4);
    assert_eq!(bus.get_total_played(), 4);
    for cmd in drained.iter() {
        let pcm: Vec<f32> = cmd.synthesize_pcm_f32(24_000);
        assert_eq!(pcm.len(), 960);
        assert!(pcm.iter().all(|s: &f32| s.is_finite() && s.abs() <= 1.0));
        assert!(pcm.iter().any(|s: &f32| s.abs() > 0.05));
        assert!(pcm[0].abs() <= 0.001);
    }
    bus.play_tone(520.0, 30, ToneWave::Sine, 0.5);
    bus.clear_queue();
    assert!(bus.drain_tones().is_empty());
}
