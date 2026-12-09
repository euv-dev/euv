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
