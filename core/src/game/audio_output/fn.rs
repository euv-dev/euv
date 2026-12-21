use super::*;

#[cfg(target_os = "ios")]
#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {
    /// Shared iOS `AVAudioSession` playback category constant (`AVAudioSessionCategoryPlayback`).
    static AVAudioSessionCategoryPlayback: *mut c_void;
}

#[cfg(target_os = "ios")]
#[link(name = "objc")]
unsafe extern "C" {
    /// Looks up an Objective-C class by NUL-terminated ASCII name.
    ///
    /// # Arguments
    ///
    /// - `*const i8` - NUL-terminated class name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Class object or a null pointer.
    fn objc_getClass(name: *const i8) -> *mut c_void;
    /// Registers or retrieves an Objective-C selector by NUL-terminated ASCII name.
    ///
    /// # Arguments
    ///
    /// - `*const i8` - NUL-terminated selector name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Registered selector.
    fn sel_registerName(name: *const i8) -> *mut c_void;
    /// Objective-C message dispatch entry point cast to typed function pointers per call.
    fn objc_msgSend();
}

/// Activates the shared iOS `AVAudioSession` in `Playback` category so RemoteIO outputs audible sound.
#[cfg(target_os = "ios")]
fn activate_ios_audio_session() {
    // SAFETY: Standard Objective-C runtime dispatch on `AVAudioSession.sharedInstance`.
    unsafe {
        let cls: *mut c_void = objc_getClass(c"AVAudioSession".as_ptr());
        if cls.is_null() {
            return;
        }
        let shared_sel: *mut c_void = sel_registerName(c"sharedInstance".as_ptr());
        let msg_shared: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const ());
        let session: *mut c_void = msg_shared(cls, shared_sel);
        if session.is_null() {
            return;
        }
        let cat_sel: *mut c_void = sel_registerName(c"setCategory:withOptions:error:".as_ptr());
        let msg_cat: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            usize,
            *mut *mut c_void,
        ) -> u8 = transmute(objc_msgSend as *const ());
        let mut err_ptr: *mut c_void = null_mut();
        // `0x1` = `AVAudioSessionCategoryOptionMixWithOthers`.
        let _: u8 = msg_cat(
            session,
            cat_sel,
            AVAudioSessionCategoryPlayback,
            0x1,
            &mut err_ptr,
        );
        let active_sel: *mut c_void = sel_registerName(c"setActive:error:".as_ptr());
        let msg_active: unsafe extern "C" fn(*mut c_void, *mut c_void, u8, *mut *mut c_void) -> u8 =
            transmute(objc_msgSend as *const ());
        err_ptr = null_mut();
        let _: u8 = msg_active(session, active_sel, 1u8, &mut err_ptr);
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[link(name = "AudioToolbox", kind = "framework")]
unsafe extern "C" {
    /// Locates the next registered CoreAudio component matching `desc`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Previous component handle or null to start searching.
    /// - `*const AudioComponentDescriptionC` - Desired AudioUnit component description.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Matching `AudioComponent` handle or null.
    fn AudioComponentFindNext(
        in_component: *mut c_void,
        in_desc: *const AudioComponentDescriptionC,
    ) -> *mut c_void;
    /// Instantiates a CoreAudio `AudioUnit` from `in_component`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Discovered `AudioComponent`.
    /// - `*mut *mut c_void` - Output pointer receiving the instantiated `AudioUnit`.
    ///
    /// # Returns
    ///
    /// - `i32` - `noErr` (`0`) on success.
    fn AudioComponentInstanceNew(in_component: *mut c_void, out_instance: *mut *mut c_void) -> i32;
    /// Disposes an instantiated CoreAudio `AudioUnit`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Active `AudioUnit` handle.
    ///
    /// # Returns
    ///
    /// - `i32` - `noErr` (`0`) on success.
    fn AudioComponentInstanceDispose(in_instance: *mut c_void) -> i32;
    /// Configures a property on a CoreAudio `AudioUnit`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Active `AudioUnit`.
    /// - `u32` - Property identifier.
    /// - `u32` - Property scope.
    /// - `u32` - Element/bus index.
    /// - `*const c_void` - Property payload pointer.
    /// - `u32` - Property payload byte size.
    ///
    /// # Returns
    ///
    /// - `i32` - `noErr` (`0`) on success.
    fn AudioUnitSetProperty(
        in_unit: *mut c_void,
        in_id: u32,
        in_scope: u32,
        in_element: u32,
        in_data: *const c_void,
        in_data_size: u32,
    ) -> i32;
    /// Initializes an `AudioUnit` for audio rendering.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Configured `AudioUnit`.
    ///
    /// # Returns
    ///
    /// - `i32` - `noErr` (`0`) on success.
    fn AudioUnitInitialize(in_unit: *mut c_void) -> i32;
    /// Uninitializes an `AudioUnit` prior to disposal.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Initialized `AudioUnit`.
    ///
    /// # Returns
    ///
    /// - `i32` - `noErr` (`0`) on success.
    fn AudioUnitUninitialize(in_unit: *mut c_void) -> i32;
    /// Starts hardware streaming on an output `AudioUnit`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Initialized output `AudioUnit`.
    ///
    /// # Returns
    ///
    /// - `i32` - `noErr` (`0`) on success.
    fn AudioOutputUnitStart(ci: *mut c_void) -> i32;
    /// Stops hardware streaming on an output `AudioUnit`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Running output `AudioUnit`.
    ///
    /// # Returns
    ///
    /// - `i32` - `noErr` (`0`) on success.
    fn AudioOutputUnitStop(ci: *mut c_void) -> i32;
}

/// Sanitizes a single PCM float sample by zeroing `NaN`, `±Inf`, and subnormal denormal tails.
///
/// # Arguments
///
/// - `f32` - Raw candidate PCM sample.
///
/// # Returns
///
/// - `f32` - Finite denormal-free sample.
#[must_use]
pub(crate) fn sanitize_pcm_sample(sample: f32) -> f32 {
    if !sample.is_finite() || sample.abs() < AUDIO_DENORMAL_EPSILON {
        0.0
    } else {
        sample
    }
}

/// Applies a smooth soft-knee anti-clipping limiter guaranteeing output strictly within `[-1.0, 1.0]`.
///
/// # Arguments
///
/// - `f32` - Unbounded summed stereo sample.
///
/// # Returns
///
/// - `(f32, bool)` - Limited sample in `[-1.0, 1.0]` and whether attenuation was applied.
#[must_use]
pub(crate) fn soft_limit_pcm_sample(sample: f32) -> (f32, bool) {
    let clean: f32 = sanitize_pcm_sample(sample);
    let magnitude: f32 = clean.abs();
    if magnitude <= AUDIO_SOFT_KNEE_THRESHOLD {
        return (clean, false);
    }
    let headroom: f32 = 1.0 - AUDIO_SOFT_KNEE_THRESHOLD;
    let excess: f32 = (magnitude - AUDIO_SOFT_KNEE_THRESHOLD) / headroom;
    let compressed: f32 = AUDIO_SOFT_KNEE_THRESHOLD + headroom * excess.tanh();
    let bounded: f32 = compressed.min(1.0).copysign(clean);
    (bounded, magnitude > 1.0)
}

/// Computes constant-power `(left_gain, right_gain)` multipliers for stereo `pan` in `[-1.0, 1.0]`.
///
/// # Arguments
///
/// - `f32` - Stereo pan position (`-1.0` full left, `0.0` center, `+1.0` full right).
///
/// # Returns
///
/// - `(f32, f32)` - Constant-power `(left, right)` linear gain factors.
#[must_use]
pub(crate) fn equal_power_stereo_gains(pan: f32) -> (f32, f32) {
    let clamped_pan: f32 = if pan.is_finite() {
        pan.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let angle: f32 = (clamped_pan + 1.0) * 0.25 * PI;
    (angle.cos().max(0.0), angle.sin().max(0.0))
}

/// Returns the default base frequency (Hz) and nominal duration (ms) for a `SoundCue` preset.
///
/// # Arguments
///
/// - `SoundCue` - Sound cue preset.
///
/// # Returns
///
/// - `(f32, u32)` - Tuple `(base_frequency_hz, duration_ms)`.
#[must_use]
pub(crate) fn cue_synth_params(cue: SoundCue) -> (f32, u32) {
    match cue {
        SoundCue::Laser => (880.0, 140),
        SoundCue::Explosion => (110.0, 320),
        SoundCue::Pickup => (587.33, 180),
        SoundCue::Bounce => (240.0, 95),
        SoundCue::Dash => (340.0, 130),
        SoundCue::UiClick => (1_320.0, 18),
        SoundCue::GearShift => (165.0, 115),
        SoundCue::ExhaustBackfire => (95.0, 155),
        SoundCue::TurboBoost => (420.0, 340),
        SoundCue::BrakeScreech => (1_480.0, 175),
        SoundCue::CarCollision => (78.0, 290),
        SoundCue::Checkpoint => (659.25, 260),
        SoundCue::WaterSplash => (310.0, 285),
        SoundCue::WaterDroplet => (480.0, 110),
        SoundCue::WaterSlosh => (260.0, 240),
        SoundCue::ComboChime => (523.25, 210),
        SoundCue::WaveClear => (523.25, 420),
        SoundCue::GameOver => (329.63, 520),
        SoundCue::Victory => (587.33, 480),
        SoundCue::Custom(id) => {
            let offset_hz: f32 = ((id % 24) as f32) * 32.0;
            (220.0 + offset_hz, 160)
        }
    }
}

/// Synthesizes one mono sample for `voice` and advances its phase, noise seed, and frame counter.
///
/// # Arguments
///
/// - `&mut AudioSynthVoice` - Mutable active voice state.
/// - `f32` - Output sample rate in Hertz.
///
/// # Returns
///
/// - `f32` - Finite mono waveform sample in `[-1.0, 1.0]`.
pub(crate) fn synthesize_voice_sample(voice: &mut AudioSynthVoice, sample_rate_hz: f32) -> f32 {
    let elapsed: u32 = voice.get_elapsed_frames();
    let total: u32 = voice.get_duration_frames().max(1);
    if elapsed >= total {
        return 0.0;
    }
    let progress: f32 = (elapsed as f32) / (total as f32);
    let attack_frames: f32 = (sample_rate_hz * 0.004).max(4.0);
    let attack_env: f32 = ((elapsed as f32) / attack_frames).min(1.0);
    let release_env: f32 = (1.0 - progress).powf(1.5);
    let envelope: f32 = attack_env * release_env;
    let (base_hz, _): (f32, u32) = cue_synth_params(voice.get_cue());
    let pitch: f32 = voice.get_pitch();
    let inst_hz: f32 = match voice.get_cue() {
        SoundCue::Laser => base_hz * pitch * (1.0 - 0.65 * progress).max(0.2),
        SoundCue::Pickup => {
            let step: f32 = if progress < 0.45 { 1.0 } else { 1.5 };
            base_hz * pitch * step
        }
        SoundCue::Bounce => base_hz * pitch * (1.0 - 0.35 * progress),
        SoundCue::Dash => base_hz * pitch * (0.7 + 0.8 * progress),
        SoundCue::GearShift => base_hz * pitch * (1.35 - 0.55 * progress).max(0.6),
        SoundCue::ExhaustBackfire => base_hz * pitch * (1.2 - 0.45 * progress).max(0.5),
        SoundCue::TurboBoost => base_hz * pitch * (0.75 + 1.45 * progress),
        SoundCue::BrakeScreech => base_hz * pitch * (1.08 - 0.28 * progress),
        SoundCue::CarCollision => base_hz * pitch * (1.0 - 0.58 * progress).max(0.32),
        SoundCue::Checkpoint => {
            let step: f32 = if progress < 0.42 { 1.0 } else { 1.5 };
            base_hz * pitch * step
        }
        SoundCue::WaterSplash => base_hz * pitch * (1.25 - 0.55 * progress).max(0.45),
        SoundCue::WaterDroplet => base_hz * pitch * (0.85 + 1.85 * progress * progress),
        SoundCue::WaterSlosh => base_hz * pitch * (0.75 + 0.55 * (progress * PI).sin()),
        SoundCue::ComboChime => {
            let step: f32 = if progress < 0.35 {
                1.0
            } else if progress < 0.70 {
                1.25
            } else {
                1.5
            };
            base_hz * pitch * step
        }
        SoundCue::WaveClear | SoundCue::Victory => {
            let step: f32 = if progress < 0.25 {
                1.0
            } else if progress < 0.50 {
                1.25
            } else if progress < 0.75 {
                1.5
            } else {
                2.0
            };
            base_hz * pitch * step
        }
        SoundCue::GameOver => {
            let step: f32 = if progress < 0.33 {
                1.0
            } else if progress < 0.66 {
                0.8409
            } else {
                0.6674
            };
            base_hz * pitch * step
        }
        SoundCue::Explosion | SoundCue::UiClick | SoundCue::Custom(_) => base_hz * pitch,
    };
    let next_phase: f32 = (voice.get_phase() + TAU * inst_hz / sample_rate_hz) % TAU;
    voice.set_phase(next_phase);
    let next_noise: u32 = voice
        .get_noise_state()
        .wrapping_mul(1_664_525)
        .wrapping_add(1_013_904_223);
    voice.set_noise_state(next_noise);
    let white_noise: f32 = ((next_noise >> 9) as f32 / ((1u32 << 23) as f32)) * 2.0 - 1.0;
    let raw_wave: f32 = match voice.get_cue() {
        SoundCue::Laser => next_phase.sin() * 0.65 + ((next_phase / PI) - 1.0) * 0.35,
        SoundCue::Explosion => white_noise * 0.75 + next_phase.sin() * 0.25,
        SoundCue::Pickup => next_phase.sin() * 0.85 + (next_phase * 2.0).sin() * 0.15,
        SoundCue::Bounce => next_phase.sin(),
        SoundCue::Dash => white_noise * 0.45 + next_phase.sin() * 0.55,
        SoundCue::UiClick => next_phase.sin() * 0.8 + (next_phase * 3.0).sin() * 0.2,
        SoundCue::GearShift => {
            let snap: f32 = if progress < 0.18 {
                white_noise * 0.65
            } else {
                0.0
            };
            let blip: f32 = (next_phase.sin() * 0.65 + (next_phase * 2.0).sin() * 0.35) * 0.75;
            (snap + blip).tanh()
        }
        SoundCue::ExhaustBackfire => {
            let burst_a: f32 = if progress < 0.28 { 1.0 } else { 0.0 };
            let burst_b: f32 = if (0.42..0.72).contains(&progress) {
                0.85
            } else {
                0.0
            };
            let pulse: f32 = (burst_a + burst_b).max(0.15);
            ((white_noise * 0.72 + next_phase.sin() * 0.48) * pulse * 1.4).tanh()
        }
        SoundCue::TurboBoost => {
            let whine: f32 = next_phase.sin() * 0.42 + (next_phase * 2.0).sin() * 0.18;
            let jet: f32 = white_noise * (0.28 + 0.35 * progress);
            (whine + jet).tanh()
        }
        SoundCue::BrakeScreech => {
            let squeal: f32 = next_phase.sin() * 0.45 + (next_phase * 1.49).sin() * 0.32;
            (squeal + white_noise * 0.28) * 0.85
        }
        SoundCue::CarCollision => {
            let thud: f32 = next_phase.sin() * 0.7 + (next_phase * 0.5).sin() * 0.35;
            let crunch: f32 = white_noise * (1.0 - progress).max(0.0) * 0.65;
            ((thud + crunch) * 1.35).tanh()
        }
        SoundCue::Checkpoint | SoundCue::ComboChime | SoundCue::WaveClear | SoundCue::Victory => {
            next_phase.sin() * 0.72
                + (next_phase * 2.0).sin() * 0.20
                + (next_phase * 3.0).sin() * 0.08
        }
        SoundCue::WaterSplash => {
            let bubble_mod: f32 = 0.55 + 0.45 * (next_phase * 0.5).sin();
            let spray: f32 = white_noise * bubble_mod * 0.68;
            let plop: f32 = next_phase.sin() * 0.32;
            spray + plop
        }
        SoundCue::WaterDroplet => next_phase.sin() * 0.92 + (next_phase * 2.0).sin() * 0.08,
        SoundCue::WaterSlosh => {
            let swell: f32 = (progress * PI).sin();
            (white_noise * 0.62 + next_phase.sin() * 0.28) * swell
        }
        SoundCue::GameOver => {
            next_phase.sin() * 0.68
                + ((next_phase / PI) - 1.0) * 0.22
                + (next_phase * 0.5).sin() * 0.10
        }
        SoundCue::Custom(_) => next_phase.sin(),
    };
    voice.set_elapsed_frames(elapsed.saturating_add(1));
    sanitize_pcm_sample(raw_wave * envelope)
}

/// Synthesizes one stereo `(left, right)` frame of the continuous procedural soundscape (engine, tire drift, wind, coastal/vessel water).
///
/// # Arguments
///
/// - `&mut AudioContinuousSynthState` - Mutable continuous oscillator and filter state.
/// - `f32` - Output sample rate in Hertz.
///
/// # Returns
///
/// - `(f32, f32)` - Finite stereo `(left, right)` soundscape sample pair.
pub(crate) fn synthesize_continuous_bed_sample(
    state: &mut AudioContinuousSynthState,
    sample_rate_hz: f32,
) -> (f32, f32) {
    let target: ContinuousAudioBed = state.get_target_bed();
    let alpha_ctrl: f32 = (22.0 / sample_rate_hz.max(8_000.0)).clamp(0.0001, 0.05);
    let target_eng_env: f32 = if target.get_engine_active() { 1.0 } else { 0.0 };
    let smooth_eng_env: f32 = state.get_smooth_engine_env()
        + (target_eng_env - state.get_smooth_engine_env()) * alpha_ctrl;
    let smooth_rpm: f32 = state.get_smooth_rpm()
        + (target.get_engine_rpm_norm() - state.get_smooth_rpm()) * alpha_ctrl;
    let smooth_thr: f32 = state.get_smooth_throttle()
        + (target.get_engine_throttle() - state.get_smooth_throttle()) * alpha_ctrl;
    let smooth_boost: f32 = state.get_smooth_boost()
        + (target.get_engine_boost() - state.get_smooth_boost()) * alpha_ctrl;
    let smooth_slip: f32 = state.get_smooth_tire_slip()
        + (target.get_tire_slip() - state.get_smooth_tire_slip()) * alpha_ctrl;
    let smooth_wind: f32 = state.get_smooth_wind()
        + (target.get_wind_intensity() - state.get_smooth_wind()) * alpha_ctrl;
    let smooth_water_amb: f32 = state.get_smooth_water_ambient()
        + (target.get_water_ambient() - state.get_smooth_water_ambient()) * alpha_ctrl;
    let smooth_water_slosh: f32 = state.get_smooth_water_slosh()
        + (target.get_water_slosh() - state.get_smooth_water_slosh()) * alpha_ctrl;
    state.set_smooth_engine_env(smooth_eng_env);
    state.set_smooth_rpm(smooth_rpm);
    state.set_smooth_throttle(smooth_thr);
    state.set_smooth_boost(smooth_boost);
    state.set_smooth_tire_slip(smooth_slip);
    state.set_smooth_wind(smooth_wind);
    state.set_smooth_water_ambient(smooth_water_amb);
    state.set_smooth_water_slosh(smooth_water_slosh);
    if smooth_eng_env < 0.0005
        && smooth_slip < 0.0005
        && smooth_wind < 0.0005
        && smooth_water_amb < 0.0005
        && smooth_water_slosh < 0.0005
    {
        return (0.0, 0.0);
    }
    let next_n1: u32 = state
        .get_noise_state()
        .wrapping_mul(1_664_525)
        .wrapping_add(1_013_904_223);
    let next_n2: u32 = next_n1.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    state.set_noise_state(next_n2);
    let noise_l: f32 = ((next_n1 >> 9) as f32 / ((1u32 << 23) as f32)) * 2.0 - 1.0;
    let noise_r: f32 = ((next_n2 >> 9) as f32 / ((1u32 << 23) as f32)) * 2.0 - 1.0;
    let mut left_acc: f32 = 0.0;
    let mut right_acc: f32 = 0.0;
    if smooth_eng_env > 0.0005 {
        let is_v8: bool = target.get_engine_cylinders() <= 8;
        let base_idle_hz: f32 = if is_v8 { 38.0 } else { 48.0 };
        let rpm_span_hz: f32 = if is_v8 { 165.0 } else { 225.0 };
        let fire_hz: f32 = base_idle_hz + smooth_rpm * rpm_span_hz;
        let eng_phase: f32 = (state.get_engine_phase() + TAU * fire_hz / sample_rate_hz) % TAU;
        state.set_engine_phase(eng_phase);
        let h1: f32 = eng_phase.sin();
        let h2: f32 = (eng_phase * 2.0).sin();
        let h3: f32 = (eng_phase * 3.0).sin();
        let h4: f32 = (eng_phase * 4.0).sin();
        let h_sub: f32 = (eng_phase * 0.5).sin();
        let raw_eng: f32 = if is_v8 {
            h_sub * 0.32 + h1 * 0.42 + h2 * 0.24 + h3 * 0.14 + h4 * 0.08
        } else {
            h1 * 0.36 + h2 * 0.30 + h3 * 0.24 + h4 * 0.16 + (eng_phase * 6.0).sin() * 0.09
        };
        let drive: f32 = 1.05 + smooth_thr * 1.15 + smooth_boost * 0.65;
        let exhaust: f32 =
            (raw_eng * drive).tanh() * (0.14 + 0.16 * smooth_thr + 0.06 * smooth_rpm);
        let turbo_hz: f32 = 920.0 + smooth_rpm * 1_100.0 + smooth_boost * 1_450.0;
        let turbo_phase: f32 = (state.get_turbo_phase() + TAU * turbo_hz / sample_rate_hz) % TAU;
        state.set_turbo_phase(turbo_phase);
        let turbo_sig: f32 =
            (turbo_phase.sin() * 0.65 + (turbo_phase * 1.5).sin() * 0.35) * smooth_boost * 0.095;
        let eng_total: f32 = (exhaust + turbo_sig) * smooth_eng_env;
        left_acc += eng_total * 0.98;
        right_acc += eng_total * 1.02;
    }
    if smooth_slip > 0.002 {
        let slip_hz: f32 = 1_150.0 + smooth_rpm * 520.0;
        let f_coeff: f32 = (2.0 * (PI * slip_hz / sample_rate_hz).sin()).clamp(0.02, 0.72);
        let q_damp: f32 = 0.26;
        let prev_low: f32 = state.get_tire_bp_low();
        let prev_band: f32 = state.get_tire_bp_band();
        let high: f32 = noise_l - prev_low - q_damp * prev_band;
        let next_band: f32 = sanitize_pcm_sample(prev_band + f_coeff * high);
        let next_low: f32 = sanitize_pcm_sample(prev_low + f_coeff * next_band);
        state.set_tire_bp_band(next_band);
        state.set_tire_bp_low(next_low);
        let screech: f32 = (next_band * 1.65).tanh() * smooth_slip * 0.17;
        left_acc += screech * 0.94;
        right_acc += screech * 1.06;
    }
    if smooth_wind > 0.002 {
        let wind_fc: f32 = 240.0 + smooth_wind * 1_150.0;
        let wind_a: f32 = (TAU * wind_fc / (TAU * wind_fc + sample_rate_hz)).clamp(0.002, 0.45);
        let wl: f32 = sanitize_pcm_sample(
            state.get_wind_lp_left() + (noise_l - state.get_wind_lp_left()) * wind_a,
        );
        let wr: f32 = sanitize_pcm_sample(
            state.get_wind_lp_right() + (noise_r - state.get_wind_lp_right()) * wind_a,
        );
        state.set_wind_lp_left(wl);
        state.set_wind_lp_right(wr);
        let wind_gain: f32 = smooth_wind * smooth_wind * 0.16;
        left_acc += wl * wind_gain;
        right_acc += wr * wind_gain;
    }
    if smooth_water_amb > 0.002 || smooth_water_slosh > 0.002 {
        let lfo_l: f32 = (state.get_wave_lfo_left() + TAU * 0.19 / sample_rate_hz) % TAU;
        let lfo_r: f32 = (state.get_wave_lfo_right() + TAU * 0.27 / sample_rate_hz) % TAU;
        state.set_wave_lfo_left(lfo_l);
        state.set_wave_lfo_right(lfo_r);
        let swell_l: f32 = 0.62 + 0.38 * lfo_l.sin();
        let swell_r: f32 = 0.62 + 0.38 * lfo_r.sin();
        let water_fc: f32 = 320.0 + smooth_water_amb * 360.0 + smooth_water_slosh * 580.0;
        let water_a: f32 = (TAU * water_fc / (TAU * water_fc + sample_rate_hz)).clamp(0.003, 0.42);
        let w_lp_l: f32 = sanitize_pcm_sample(
            state.get_water_lp_left() + (noise_l - state.get_water_lp_left()) * water_a,
        );
        let w_lp_r: f32 = sanitize_pcm_sample(
            state.get_water_lp_right() + (noise_r - state.get_water_lp_right()) * water_a,
        );
        state.set_water_lp_left(w_lp_l);
        state.set_water_lp_right(w_lp_r);
        left_acc += w_lp_l * smooth_water_amb * swell_l * 0.18;
        right_acc += w_lp_r * smooth_water_amb * swell_r * 0.18;
        if smooth_water_slosh > 0.002 {
            let slosh_hz: f32 = 420.0 + smooth_water_slosh * 620.0 + 110.0 * lfo_l.cos();
            let sf: f32 = (2.0 * (PI * slosh_hz / sample_rate_hz).sin()).clamp(0.02, 0.65);
            let s_low: f32 = state.get_slosh_bp_low();
            let s_band: f32 = state.get_slosh_bp_band();
            let s_high: f32 = (noise_l + noise_r) * 0.5 - s_low - 0.55 * s_band;
            let next_s_band: f32 = sanitize_pcm_sample(s_band + sf * s_high);
            let next_s_low: f32 = sanitize_pcm_sample(s_low + sf * next_s_band);
            state.set_slosh_bp_band(next_s_band);
            state.set_slosh_bp_low(next_s_low);
            let slosh_gain: f32 = smooth_water_slosh * 0.22;
            left_acc += next_s_band * slosh_gain * (0.85 + 0.15 * lfo_l.sin());
            right_acc += next_s_band * slosh_gain * (0.85 + 0.15 * lfo_r.cos());
        }
    }
    (
        sanitize_pcm_sample(left_acc),
        sanitize_pcm_sample(right_acc),
    )
}

/// Real-time CoreAudio AUHAL render callback filling interleaved stereo `f32` output buffers without blocking.
///
/// # Arguments
///
/// - `*mut c_void` - Opaque pointer to boxed `Arc<RwLock<AudioMixerCore>>`.
/// - `*mut u32` - CoreAudio render action flags pointer.
/// - `*const c_void` - CoreAudio audio timestamp pointer.
/// - `u32` - Output bus number.
/// - `u32` - Requested stereo frame count.
/// - `*mut AudioBufferListC` - Output `AudioBufferList` populated in place.
///
/// # Returns
///
/// - `i32` - `noErr` (`0`) on completion.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) unsafe extern "C" fn coreaudio_render_callback(
    in_ref_con: *mut c_void,
    _io_action_flags: *mut u32,
    _in_time_stamp: *const c_void,
    _in_bus_number: u32,
    in_number_frames: u32,
    io_data: *mut AudioBufferListC,
) -> i32 {
    if io_data.is_null() {
        return 0;
    }
    // SAFETY: CoreAudio guarantees `io_data` points to a valid `AudioBufferList` for the callback duration.
    let buffer_list: &mut AudioBufferListC = unsafe { &mut *io_data };
    if buffer_list.number_buffers == 0 {
        return 0;
    }
    let first_buf: &mut AudioBufferC = &mut buffer_list.buffers[0];
    if first_buf.data.is_null() || first_buf.data_byte_size == 0 {
        return 0;
    }
    let max_floats: usize = (first_buf.data_byte_size as usize) / size_of::<f32>();
    let target_floats: usize = ((in_number_frames as usize).saturating_mul(2)).min(max_floats);
    // SAFETY: `first_buf.data` is valid for `first_buf.data_byte_size` bytes as guaranteed by CoreAudio.
    let output_slice: &mut [f32] =
        unsafe { from_raw_parts_mut(first_buf.data.cast::<f32>(), target_floats) };
    if in_ref_con.is_null() {
        output_slice.fill(0.0);
        return 0;
    }
    // SAFETY: `in_ref_con` points to the boxed `Arc<RwLock<AudioMixerCore>>` alive until after `AudioComponentInstanceDispose`.
    let core_arc: &Arc<RwLock<AudioMixerCore>> =
        unsafe { &*in_ref_con.cast::<Arc<RwLock<AudioMixerCore>>>() };
    if let Ok(mut guard) = core_arc.try_write() {
        let _: usize = guard.pull_interleaved_stereo(output_slice);
    } else {
        output_slice.fill(0.0);
    }
    0
}

/// Initializes and starts a real macOS CoreAudio AUHAL default output unit streaming from `core`.
///
/// # Arguments
///
/// - `AudioOutputConfig` - Sanitized stereo output configuration.
/// - `Arc<RwLock<AudioMixerCore>>` - Shared mixer core pulled by the real-time render callback.
///
/// # Returns
///
/// - `Result<CoreAudioAuhalHandle, AudioOutputError>` - Active AUHAL handle or OS failure status.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn open_coreaudio_auhal(
    config: AudioOutputConfig,
    core: Arc<RwLock<AudioMixerCore>>,
) -> Result<CoreAudioAuhalHandle, AudioOutputError> {
    #[cfg(target_os = "ios")]
    activate_ios_audio_session();
    let desc: AudioComponentDescriptionC = AudioComponentDescriptionC {
        component_type: COREAUDIO_UNIT_TYPE_OUTPUT,
        component_sub_type: COREAUDIO_SUBTYPE_OUTPUT,
        component_manufacturer: COREAUDIO_MANUFACTURER_APPLE,
        component_flags: 0,
        component_flags_mask: 0,
    };
    // SAFETY: `desc` is a valid `AudioComponentDescription` passed by pointer to CoreAudio.
    let component: *mut c_void = unsafe { AudioComponentFindNext(null_mut(), &desc) };
    if component.is_null() {
        return Err(AudioOutputError::DriverUnavailable);
    }
    let mut unit: *mut c_void = null_mut();
    // SAFETY: `component` is non-null and `unit` receives the newly instantiated `AudioUnit`.
    let new_status: i32 = unsafe { AudioComponentInstanceNew(component, &mut unit) };
    if new_status != 0 || unit.is_null() {
        return Err(AudioOutputError::InitializationFailed(new_status));
    }
    #[cfg(target_os = "ios")]
    {
        let enable_io: u32 = 1;
        // SAFETY: `unit` is a valid RemoteIO `AudioUnit`; enable speaker output on bus 0.
        let io_status: i32 = unsafe {
            AudioUnitSetProperty(
                unit,
                COREAUDIO_PROP_ENABLE_IO,
                COREAUDIO_SCOPE_OUTPUT,
                COREAUDIO_BUS_OUTPUT,
                (&enable_io as *const u32).cast::<c_void>(),
                size_of::<u32>() as u32,
            )
        };
        if io_status != 0 {
            // SAFETY: `unit` was created by `AudioComponentInstanceNew`.
            let _: i32 = unsafe { AudioComponentInstanceDispose(unit) };
            return Err(AudioOutputError::InitializationFailed(io_status));
        }
    }
    let asbd: AudioStreamBasicDescriptionC = AudioStreamBasicDescriptionC {
        sample_rate: config.get_sample_rate_hz() as f64,
        format_id: COREAUDIO_FORMAT_LINEAR_PCM,
        format_flags: COREAUDIO_FLAG_IS_FLOAT | COREAUDIO_FLAG_IS_PACKED,
        bytes_per_packet: 8,
        frames_per_packet: 1,
        bytes_per_frame: 8,
        channels_per_frame: 2,
        bits_per_channel: 32,
        reserved: 0,
    };
    // SAFETY: `unit` is a valid `AudioUnit` and `asbd` matches `AudioStreamBasicDescription`.
    let fmt_status: i32 = unsafe {
        AudioUnitSetProperty(
            unit,
            COREAUDIO_PROP_STREAM_FORMAT,
            COREAUDIO_SCOPE_INPUT,
            COREAUDIO_BUS_OUTPUT,
            (&asbd as *const AudioStreamBasicDescriptionC).cast::<c_void>(),
            size_of::<AudioStreamBasicDescriptionC>() as u32,
        )
    };
    if fmt_status != 0 {
        // SAFETY: `unit` was created by `AudioComponentInstanceNew`.
        let _: i32 = unsafe { AudioComponentInstanceDispose(unit) };
        return Err(AudioOutputError::InitializationFailed(fmt_status));
    }
    let ctx_ptr: *mut c_void = Box::into_raw(Box::new(core)).cast::<c_void>();
    let callback_spec: AuRenderCallbackStructC = AuRenderCallbackStructC {
        input_proc: coreaudio_render_callback,
        input_proc_ref_con: ctx_ptr,
    };
    // SAFETY: `callback_spec` installs our render callback with `ctx_ptr` kept alive until disposal.
    let cb_status: i32 = unsafe {
        AudioUnitSetProperty(
            unit,
            COREAUDIO_PROP_SET_RENDER_CALLBACK,
            COREAUDIO_SCOPE_INPUT,
            COREAUDIO_BUS_OUTPUT,
            (&callback_spec as *const AuRenderCallbackStructC).cast::<c_void>(),
            size_of::<AuRenderCallbackStructC>() as u32,
        )
    };
    if cb_status != 0 {
        // SAFETY: Disposing `unit` before reclaiming `ctx_ptr` guarantees callback is inactive.
        let _: i32 = unsafe { AudioComponentInstanceDispose(unit) };
        // SAFETY: `ctx_ptr` was allocated by `Box::into_raw` above and never started.
        let _: Box<Arc<RwLock<AudioMixerCore>>> =
            unsafe { Box::from_raw(ctx_ptr.cast::<Arc<RwLock<AudioMixerCore>>>()) };
        return Err(AudioOutputError::InitializationFailed(cb_status));
    }
    // SAFETY: `unit` has valid stream format and render callback installed.
    let init_status: i32 = unsafe { AudioUnitInitialize(unit) };
    if init_status != 0 {
        // SAFETY: `unit` failed initialization and is safely disposed before reclaiming `ctx_ptr`.
        let _: i32 = unsafe { AudioComponentInstanceDispose(unit) };
        // SAFETY: `ctx_ptr` is uniquely owned after `unit` disposal.
        let _: Box<Arc<RwLock<AudioMixerCore>>> =
            unsafe { Box::from_raw(ctx_ptr.cast::<Arc<RwLock<AudioMixerCore>>>()) };
        return Err(AudioOutputError::InitializationFailed(init_status));
    }
    // SAFETY: `unit` is initialized and ready for real-time audio streaming.
    let start_status: i32 = unsafe { AudioOutputUnitStart(unit) };
    if start_status != 0 {
        // SAFETY: Uninitialize and dispose `unit` cleanly before freeing `ctx_ptr`.
        let _: i32 = unsafe { AudioUnitUninitialize(unit) };
        let _: i32 = unsafe { AudioComponentInstanceDispose(unit) };
        // SAFETY: `ctx_ptr` is uniquely owned after `unit` disposal.
        let _: Box<Arc<RwLock<AudioMixerCore>>> =
            unsafe { Box::from_raw(ctx_ptr.cast::<Arc<RwLock<AudioMixerCore>>>()) };
        return Err(AudioOutputError::StartFailed(start_status));
    }
    Ok(CoreAudioAuhalHandle {
        audio_unit: unit,
        callback_context: ctx_ptr,
        running: true,
    })
}

/// Stops, uninitializes, and disposes an active macOS CoreAudio AUHAL handle without leaking resources.
///
/// # Arguments
///
/// - `&mut CoreAudioAuhalHandle` - Active CoreAudio handle to tear down.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn dispose_coreaudio_auhal(handle: &mut CoreAudioAuhalHandle) {
    let unit: *mut c_void = handle.get_audio_unit();
    if !unit.is_null() {
        if handle.get_running() {
            // SAFETY: `unit` is a running CoreAudio `AudioUnit`.
            let _: i32 = unsafe { AudioOutputUnitStop(unit) };
            handle.set_running(false);
        }
        // SAFETY: `unit` is stopped and safe to uninitialize and dispose.
        let _: i32 = unsafe { AudioUnitUninitialize(unit) };
        let _: i32 = unsafe { AudioComponentInstanceDispose(unit) };
        handle.set_audio_unit(null_mut());
    }
    let ctx_ptr: *mut c_void = handle.get_callback_context();
    if !ctx_ptr.is_null() {
        // SAFETY: `AudioComponentInstanceDispose` has finished so the callback can no longer dereference `ctx_ptr`.
        let _: Box<Arc<RwLock<AudioMixerCore>>> =
            unsafe { Box::from_raw(ctx_ptr.cast::<Arc<RwLock<AudioMixerCore>>>()) };
        handle.set_callback_context(null_mut());
    }
}

/// Invokes a named JS method on `target` with `args` purely via `Reflect::apply` (zero `eval`, strict-CSP safe).
///
/// # Arguments
///
/// - `&JsValue` - Receiver JS object.
/// - `&str` - Method property name on `target`.
/// - `&[JsValue]` - Ordered argument list.
///
/// # Returns
///
/// - `Option<JsValue>` - Method return value when present and invocation succeeds.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_audio_call_method(target: &JsValue, method_name: &str, args: &[JsValue]) -> Option<JsValue> {
    let method_val: JsValue = Reflect::get(target, &JsValue::from_str(method_name)).ok()?;
    let method_fn: Function = method_val.dyn_into::<Function>().ok()?;
    let js_args: Array = Array::new();
    for arg in args.iter() {
        let _: u32 = js_args.push(arg);
    }
    Reflect::apply(&method_fn, target, &js_args).ok()
}

/// Copies a planar `&[f32]` slice into a JS `AudioBuffer` channel `Float32Array` via `Reflect::construct` + `TypedArray.set` (zero `eval`).
///
/// # Arguments
///
/// - `&JsValue` - Global JS object hosting `Float32Array`.
/// - `&JsValue` - Destination `Float32Array` returned by `AudioBuffer.getChannelData`.
/// - `&[f32]` - Planar mono PCM slice for one channel.
///
/// # Returns
///
/// - `bool` - `true` when the typed-array copy succeeded.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_audio_copy_channel(global_obj: &JsValue, dst_channel: &JsValue, samples: &[f32]) -> bool {
    let Ok(f32_ctor_val) = Reflect::get(global_obj, &JsValue::from_str(WEB_AUDIO_CTOR_F32_ARRAY))
    else {
        return false;
    };
    let Ok(f32_ctor) = f32_ctor_val.dyn_into::<Function>() else {
        return false;
    };
    let byte_len: usize = samples.len().saturating_mul(size_of::<f32>());
    // SAFETY: `samples` is a valid aligned `&[f32]` whose byte view is copied synchronously by `Float32Array.set`.
    let raw_bytes: &[u8] = unsafe { from_raw_parts(samples.as_ptr().cast::<u8>(), byte_len) };
    // SAFETY: `Uint8Array::view` does not outlive this synchronous function scope.
    let js_bytes: Uint8Array = unsafe { Uint8Array::view(raw_bytes) };
    let bytes_val: JsValue = JsValue::from(js_bytes);
    let Ok(buf_val) = Reflect::get(&bytes_val, &JsValue::from_str(WEB_AUDIO_PROP_BUFFER)) else {
        return false;
    };
    let Ok(off_val) = Reflect::get(&bytes_val, &JsValue::from_str(WEB_AUDIO_PROP_BYTE_OFFSET))
    else {
        return false;
    };
    let ctor_args: Array = Array::new();
    let _: u32 = ctor_args.push(&buf_val);
    let _: u32 = ctor_args.push(&off_val);
    let _: u32 = ctor_args.push(&JsValue::from_f64(samples.len() as f64));
    let Ok(src_view) = Reflect::construct(&f32_ctor, &ctor_args) else {
        return false;
    };
    web_audio_call_method(dst_channel, WEB_AUDIO_METHOD_SET, &[src_view]).is_some()
}

/// Returns the shared scheduled-source array, creating it when an older holder lacks the property.
///
/// # Arguments
///
/// - `&JsValue` - Shared Web Audio state object.
///
/// # Returns
///
/// - `Array` - JS array of `[source, end_time]` records.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_audio_sources(holder: &JsValue) -> Array {
    if let Ok(value) = Reflect::get(holder, &JsValue::from_str(WEB_AUDIO_PROP_SOURCES))
        && let Ok(sources) = value.dyn_into::<Array>()
    {
        return sources;
    }
    let sources: Array = Array::new();
    let _: Result<bool, JsValue> = Reflect::set(
        holder,
        &JsValue::from_str(WEB_AUDIO_PROP_SOURCES),
        &JsValue::from(sources.clone()),
    );
    sources
}

/// Tracks one started buffer source and prunes records whose scheduled audio has ended.
///
/// # Arguments
///
/// - `&JsValue` - Shared Web Audio state object.
/// - `&JsValue` - Started `AudioBufferSourceNode`.
/// - `f64` - Scheduled source end timestamp in context seconds.
/// - `f64` - Current context timestamp in seconds.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_audio_track_source(holder: &JsValue, source: &JsValue, end_time: f64, now: f64) {
    let sources: Array = web_audio_sources(holder);
    let mut index: usize = sources.length() as usize;
    while index > 0 {
        index -= 1;
        let record_value: JsValue = sources.get(index as u32);
        let remove: bool = match record_value.dyn_into::<Array>() {
            Ok(record) => record.get(1).as_f64().is_none_or(|end: f64| end <= now),
            Err(_) => true,
        };
        if remove {
            let _: Option<JsValue> = web_audio_call_method(
                &JsValue::from(sources.clone()),
                WEB_AUDIO_METHOD_SPLICE,
                &[JsValue::from_f64(index as f64), JsValue::from_f64(1.0)],
            );
        }
    }
    let record: Array = Array::new();
    let _: u32 = record.push(source);
    let _: u32 = record.push(&JsValue::from_f64(end_time));
    let _: u32 = sources.push(&record);
}

/// Stops every scheduled or active source that has not naturally ended and clears the tracking array.
///
/// # Arguments
///
/// - `&JsValue` - Shared Web Audio state object.
/// - `&JsValue` - Web Audio context owning the scheduled sources.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_audio_stop_scheduled_sources(holder: &JsValue, ctx_obj: &JsValue) {
    let now: f64 = Reflect::get(ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_CURRENT_TIME))
        .ok()
        .and_then(|value: JsValue| value.as_f64())
        .unwrap_or(0.0);
    let sources: Array = web_audio_sources(holder);
    let mut index: usize = 0;
    while index < sources.length() as usize {
        if let Ok(record) = sources.get(index as u32).dyn_into::<Array>()
            && record.get(1).as_f64().is_some_and(|end: f64| end > now)
        {
            let source: JsValue = record.get(0);
            let _: Option<JsValue> = web_audio_call_method(&source, WEB_AUDIO_METHOD_STOP, &[]);
        }
        index += 1;
    }
    let _: Result<bool, JsValue> = Reflect::set(
        holder,
        &JsValue::from_str(WEB_AUDIO_PROP_SOURCES),
        &JsValue::from(Array::new()),
    );
}

/// Returns whether the shared browser Web Audio `AudioContext` is currently in the `"running"` state.
///
/// # Returns
///
/// - `bool` - `true` when `AudioContext.state == "running"`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_audio_is_running() -> bool {
    let global_obj: JsValue = JsValue::from(global());
    let Ok(holder) = Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_GLOBAL_KEY)) else {
        return false;
    };
    if !holder.is_object() {
        return false;
    }
    let Ok(ctx_obj) = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_CTX)) else {
        return false;
    };
    Reflect::get(&ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_STATE))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .is_some_and(|state_str: String| state_str == WEB_AUDIO_STATE_RUNNING)
}

/// Returns whether the shared browser Web Audio `AudioContext` is both `"running"` and silent-buffer primed (O(1) fast-path for DOM gesture listeners).
///
/// # Returns
///
/// - `bool` - `true` when no further gesture unlock work is needed.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_audio_is_unlocked_and_running() -> bool {
    let global_obj: JsValue = JsValue::from(global());
    let Ok(holder) = Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_GLOBAL_KEY)) else {
        return false;
    };
    if !holder.is_object() {
        return false;
    }
    let primed: bool = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_PRIMED))
        .ok()
        .and_then(|val: JsValue| val.as_bool())
        .unwrap_or(false);
    if !primed {
        return false;
    }
    let Ok(ctx_obj) = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_CTX)) else {
        return false;
    };
    Reflect::get(&ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_STATE))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .is_some_and(|state_str: String| state_str == WEB_AUDIO_STATE_RUNNING)
}

/// Plays a 1-frame silent `AudioBufferSourceNode` directly into `AudioContext.destination` synchronously inside a user gesture to unlock iOS WebKit audio hardware.
///
/// # Arguments
///
/// - `&JsValue` - Live `AudioContext` JS object.
/// - `&JsValue` - Shared `__euvGameAudio` holder JS object.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_audio_prime_silent_buffer(ctx_obj: &JsValue, holder: &JsValue) {
    let Some(silent_buf) = web_audio_call_method(
        ctx_obj,
        WEB_AUDIO_METHOD_CREATE_BUFFER,
        &[
            JsValue::from_f64(1.0),
            JsValue::from_f64(1.0),
            JsValue::from_f64(WEB_AUDIO_PRIME_RATE_HZ),
        ],
    ) else {
        return;
    };
    let Some(src_node) = web_audio_call_method(ctx_obj, WEB_AUDIO_METHOD_CREATE_BUFFER_SOURCE, &[])
    else {
        return;
    };
    let _: Result<bool, JsValue> = Reflect::set(
        &src_node,
        &JsValue::from_str(WEB_AUDIO_PROP_BUFFER),
        &silent_buf,
    );
    let Ok(dest) = Reflect::get(ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_DESTINATION)) else {
        return;
    };
    let _: Option<JsValue> = web_audio_call_method(&src_node, WEB_AUDIO_METHOD_CONNECT, &[dest]);
    if web_audio_call_method(&src_node, WEB_AUDIO_METHOD_START, &[JsValue::from_f64(0.0)]).is_some()
    {
        let _: Result<bool, JsValue> = Reflect::set(
            holder,
            &JsValue::from_str(WEB_AUDIO_PROP_PRIMED),
            &JsValue::from_bool(true),
        );
    }
}

/// Unlocks and resumes the browser Web Audio `AudioContext` strictly on a user gesture with zero `eval` and zero autoplay console errors.
///
/// # Returns
///
/// - `bool` - `true` when Web Audio is available and unlocked or scheduled to resume.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_audio_unlock_gesture() -> bool {
    if web_audio_is_unlocked_and_running() {
        return true;
    }
    let global_obj: JsValue = JsValue::from(global());
    let ctor_val: Option<JsValue> =
        Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_CTOR_STANDARD))
            .ok()
            .filter(|val: &JsValue| val.is_function())
            .or_else(|| {
                Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_CTOR_WEBKIT))
                    .ok()
                    .filter(|val: &JsValue| val.is_function())
            });
    let Some(ctor_js) = ctor_val else {
        return false;
    };
    let Ok(ctx_ctor) = ctor_js.dyn_into::<Function>() else {
        return false;
    };
    let existing_state: Option<JsValue> =
        Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_GLOBAL_KEY))
            .ok()
            .filter(|val: &JsValue| val.is_object());
    let existing_open: Option<(JsValue, JsValue)> = existing_state.and_then(|st: JsValue| {
        let ctx: JsValue = Reflect::get(&st, &JsValue::from_str(WEB_AUDIO_PROP_CTX)).ok()?;
        let state_str: String = Reflect::get(&ctx, &JsValue::from_str(WEB_AUDIO_PROP_STATE))
            .ok()
            .and_then(|val: JsValue| val.as_string())
            .unwrap_or_default();
        if state_str == WEB_AUDIO_STATE_CLOSED {
            None
        } else {
            Some((st, ctx))
        }
    });
    let (holder, ctx_obj): (JsValue, JsValue) = if let Some(pair) = existing_open {
        pair
    } else {
        let Ok(new_ctx) = Reflect::construct(&ctx_ctor, &Array::new()) else {
            return false;
        };
        let Some(gain_node) = web_audio_call_method(&new_ctx, WEB_AUDIO_METHOD_CREATE_GAIN, &[])
        else {
            return false;
        };
        if let Ok(gain_param) = Reflect::get(&gain_node, &JsValue::from_str(WEB_AUDIO_PROP_GAIN)) {
            let _: Result<bool, JsValue> = Reflect::set(
                &gain_param,
                &JsValue::from_str(WEB_AUDIO_PROP_VALUE),
                &JsValue::from_f64(0.0),
            );
        }
        let Ok(dest) = Reflect::get(&new_ctx, &JsValue::from_str(WEB_AUDIO_PROP_DESTINATION))
        else {
            return false;
        };
        let _: Option<JsValue> =
            web_audio_call_method(&gain_node, WEB_AUDIO_METHOD_CONNECT, &[dest]);
        let new_holder: JsValue = JsValue::from(Object::new());
        let _: Result<bool, JsValue> = Reflect::set(
            &new_holder,
            &JsValue::from_str(WEB_AUDIO_PROP_CTX),
            &new_ctx,
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &new_holder,
            &JsValue::from_str(WEB_AUDIO_PROP_GAIN),
            &gain_node,
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &new_holder,
            &JsValue::from_str(WEB_AUDIO_PROP_NEXT),
            &JsValue::from_f64(0.0),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &new_holder,
            &JsValue::from_str(WEB_AUDIO_PROP_SOURCES),
            &JsValue::from(Array::new()),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &new_holder,
            &JsValue::from_str(WEB_AUDIO_PROP_PRIMED),
            &JsValue::from_bool(false),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &new_holder,
            &JsValue::from_str(WEB_AUDIO_PROP_ENABLED),
            &JsValue::from_bool(false),
        );
        let _: Result<bool, JsValue> = Reflect::set(
            &global_obj,
            &JsValue::from_str(WEB_AUDIO_GLOBAL_KEY),
            &new_holder,
        );
        (new_holder, new_ctx)
    };
    let state_str: String = Reflect::get(&ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_STATE))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .unwrap_or_default();
    let is_running: bool = state_str == WEB_AUDIO_STATE_RUNNING;
    if !is_running
        && state_str != WEB_AUDIO_STATE_CLOSED
        && let Some(resume_prom) = web_audio_call_method(&ctx_obj, WEB_AUDIO_METHOD_RESUME, &[])
        && let Ok(noop_fn) = Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_NOOP_HANDLER))
    {
        let _: Option<JsValue> =
            web_audio_call_method(&resume_prom, WEB_AUDIO_METHOD_CATCH, &[noop_fn]);
    }
    let already_primed: bool = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_PRIMED))
        .ok()
        .and_then(|val: JsValue| val.as_bool())
        .unwrap_or(false);
    if !already_primed || !is_running {
        web_audio_prime_silent_buffer(&ctx_obj, &holder);
    }
    true
}

/// Synchronously unlocks and resumes browser Web Audio inside a native DOM user gesture (`pointerdown`, `mousedown`, `touchstart`, `keydown`); harmless `true` no-op on native platforms.
///
/// # Returns
///
/// - `bool` - `true` when audio is unlocked/running or running on a native platform.
pub(crate) fn unlock_web_audio_from_user_gesture() -> bool {
    #[cfg(target_arch = "wasm32")]
    #[cfg(not(feature = "guest-wasm"))]
    {
        web_audio_unlock_gesture()
    }
    #[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
    {
        true
    }
}

/// Schedules an interleaved stereo `f32` PCM slice onto the unlocked Web Audio context purely via `Reflect` (zero `eval`, strict-CSP safe).
///
/// # Arguments
///
/// - `&[f32]` - Interleaved stereo PCM samples (`[L0, R0, ...]`).
/// - `u32` - Output sample rate in Hertz.
///
/// # Returns
///
/// - `bool` - `true` when the chunk was accepted by a running Web Audio context.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_audio_push_pcm(samples: &[f32], sample_rate_hz: u32) -> bool {
    let frames: usize = samples.len() / 2;
    if frames == 0 {
        return false;
    }
    let global_obj: JsValue = JsValue::from(global());
    let Ok(holder) = Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_GLOBAL_KEY)) else {
        return false;
    };
    if !holder.is_object() {
        return false;
    }
    let Ok(ctx_obj) = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_CTX)) else {
        return false;
    };
    let state_str: String = Reflect::get(&ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_STATE))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .unwrap_or_default();
    if state_str != WEB_AUDIO_STATE_RUNNING {
        return false;
    }
    let Ok(gain_node) = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_GAIN)) else {
        return false;
    };
    let Some(audio_buf) = web_audio_call_method(
        &ctx_obj,
        WEB_AUDIO_METHOD_CREATE_BUFFER,
        &[
            JsValue::from_f64(2.0),
            JsValue::from_f64(frames as f64),
            JsValue::from_f64(sample_rate_hz as f64),
        ],
    ) else {
        return false;
    };
    let Some(ch_left) = web_audio_call_method(
        &audio_buf,
        WEB_AUDIO_METHOD_GET_CHANNEL_DATA,
        &[JsValue::from_f64(0.0)],
    ) else {
        return false;
    };
    let Some(ch_right) = web_audio_call_method(
        &audio_buf,
        WEB_AUDIO_METHOD_GET_CHANNEL_DATA,
        &[JsValue::from_f64(1.0)],
    ) else {
        return false;
    };
    let mut left_planar: Vec<f32> = Vec::with_capacity(frames);
    let mut right_planar: Vec<f32> = Vec::with_capacity(frames);
    for frame_idx in 0..frames {
        let base: usize = frame_idx.saturating_mul(2);
        left_planar.push(samples[base]);
        right_planar.push(samples[base + 1]);
    }
    if !web_audio_copy_channel(&global_obj, &ch_left, left_planar.as_slice())
        || !web_audio_copy_channel(&global_obj, &ch_right, right_planar.as_slice())
    {
        return false;
    }
    let Some(src_node) =
        web_audio_call_method(&ctx_obj, WEB_AUDIO_METHOD_CREATE_BUFFER_SOURCE, &[])
    else {
        return false;
    };
    let _: Result<bool, JsValue> = Reflect::set(
        &src_node,
        &JsValue::from_str(WEB_AUDIO_PROP_BUFFER),
        &audio_buf,
    );
    let _: Option<JsValue> =
        web_audio_call_method(&src_node, WEB_AUDIO_METHOD_CONNECT, &[gain_node]);
    let now: f64 = Reflect::get(&ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_CURRENT_TIME))
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .unwrap_or(0.0);
    let prev_next: f64 = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_NEXT))
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .unwrap_or(0.0);
    let start_at: f64 = if prev_next < now + 0.008 || prev_next > now + 0.25 {
        now + 0.015
    } else {
        prev_next
    };
    let duration: f64 = Reflect::get(&audio_buf, &JsValue::from_str(WEB_AUDIO_PROP_DURATION))
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .unwrap_or((frames as f64) / (sample_rate_hz.max(1) as f64));
    let started: bool = web_audio_call_method(
        &src_node,
        WEB_AUDIO_METHOD_START,
        &[JsValue::from_f64(start_at)],
    )
    .is_some();
    if started {
        let output_enabled: bool =
            Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_ENABLED))
                .ok()
                .and_then(|val: JsValue| val.as_bool())
                .unwrap_or(false);
        if prev_next == 0.0 || !output_enabled {
            web_audio_set_output_enabled(true);
        }
        let _: Result<bool, JsValue> = Reflect::set(
            &holder,
            &JsValue::from_str(WEB_AUDIO_PROP_NEXT),
            &JsValue::from_f64(start_at + duration),
        );
        web_audio_track_source(&holder, &src_node, start_at + duration, now);
    }
    started
}

/// Immediately stops scheduled browser Web Audio sources, silences output, and resets the lookahead schedule cursor purely via `Reflect` (zero `eval`).
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn web_audio_silence() {
    let global_obj: JsValue = JsValue::from(global());
    let Ok(holder) = Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_GLOBAL_KEY)) else {
        return;
    };
    if !holder.is_object() {
        return;
    }
    if let Ok(ctx_obj) = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_CTX)) {
        web_audio_stop_scheduled_sources(&holder, &ctx_obj);
    }
    let _: Result<bool, JsValue> = Reflect::set(
        &holder,
        &JsValue::from_str(WEB_AUDIO_PROP_NEXT),
        &JsValue::from_f64(0.0),
    );
    web_audio_set_output_enabled(false);
}

/// Updates the browser Web Audio output gate cleanly without clicks purely via `Reflect` (zero `eval`, strict-CSP safe).
/// `AudioMixerCore` applies master volume once. Only a fresh scheduled source can reopen the gate.
///
/// # Arguments
///
/// - `bool` - Whether the browser may play the current queue.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn web_audio_set_output_enabled(enabled: bool) {
    let gate: f64 = if enabled { 1.0 } else { 0.0 };
    let global_obj: JsValue = JsValue::from(global());
    let Ok(holder) = Reflect::get(&global_obj, &JsValue::from_str(WEB_AUDIO_GLOBAL_KEY)) else {
        return;
    };
    if !holder.is_object() {
        return;
    }
    let Ok(ctx_obj) = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_CTX)) else {
        return;
    };
    let state_str: String = Reflect::get(&ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_STATE))
        .ok()
        .and_then(|val: JsValue| val.as_string())
        .unwrap_or_default();
    if state_str == WEB_AUDIO_STATE_CLOSED {
        return;
    }
    let Ok(gain_node) = Reflect::get(&holder, &JsValue::from_str(WEB_AUDIO_PROP_GAIN)) else {
        return;
    };
    let Ok(gain_param) = Reflect::get(&gain_node, &JsValue::from_str(WEB_AUDIO_PROP_GAIN)) else {
        return;
    };
    let now: f64 = Reflect::get(&ctx_obj, &JsValue::from_str(WEB_AUDIO_PROP_CURRENT_TIME))
        .ok()
        .and_then(|val: JsValue| val.as_f64())
        .unwrap_or(0.0);
    let _: Option<JsValue> = web_audio_call_method(
        &gain_param,
        WEB_AUDIO_METHOD_CANCEL_SCHEDULED,
        &[JsValue::from_f64(now)],
    );
    let _: Result<bool, JsValue> = Reflect::set(
        &gain_param,
        &JsValue::from_str(WEB_AUDIO_PROP_VALUE),
        &JsValue::from_f64(gate),
    );
    let _: Result<bool, JsValue> = Reflect::set(
        &holder,
        &JsValue::from_str(WEB_AUDIO_PROP_ENABLED),
        &JsValue::from_bool(enabled),
    );
}

/// Returns `true` when native audio hardware output should be suppressed (tests or headless CI env).
///
/// # Returns
///
/// - `bool` - Whether native speaker startup should be skipped in favor of silent `PullMixer`.
#[must_use]
pub(crate) fn should_use_headless_audio() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        cfg!(test)
            || env::var(AUDIO_ENV_HEADLESS).is_ok_and(|val: String| !val.is_empty() && val != "0")
    }
    #[cfg(target_arch = "wasm32")]
    {
        cfg!(test)
    }
}
