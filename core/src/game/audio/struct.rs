use super::*;

/// Individual spatialized audio playback command queued by game scenes.
#[derive(Clone, Copy, Data, Debug, New, PartialEq)]
pub struct AudioCommand {
    /// Sound cue identifier.
    #[get(type(copy))]
    pub(crate) cue: SoundCue,
    /// Linear gain in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) volume: f32,
    /// Stereo pan in `[-1.0, 1.0]` (`0.0` = center).
    #[get(type(copy))]
    pub(crate) pan: f32,
    /// Pitch multiplier (`1.0` = nominal playback speed).
    #[get(type(copy))]
    pub(crate) pitch: f32,
}

/// Procedural synthesized tone playback command queued by [`AudioBus::play_tone`].
#[derive(Clone, Copy, Data, Debug, New, PartialEq)]
pub struct ToneCommand {
    /// Oscillator fundamental frequency in Hertz (`40.0..=8000.0`).
    #[get(type(copy))]
    pub(crate) freq_hz: f32,
    /// Tone duration in milliseconds (`10..=2000`).
    #[get(type(copy))]
    pub(crate) duration_ms: u32,
    /// Oscillator waveform shape.
    #[get(type(copy))]
    pub(crate) wave: ToneWave,
    /// Linear output volume in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) volume: f32,
}

/// Cross-platform deterministic game audio mixer queue (bridged to WebAudio / CoreAudio / AAudio / WASAPI).
#[derive(Clone, Data, Debug)]
pub struct AudioBus {
    /// Master gain in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) master_volume: f32,
    /// Global mute toggle.
    #[get(type(copy))]
    pub(crate) muted: bool,
    /// Pending audio commands emitted during the current frame.
    pub(crate) queue: Vec<AudioCommand>,
    /// Pending procedural synthesized tone commands emitted during the current frame.
    pub(crate) tones: Vec<ToneCommand>,
    /// Cumulative sound commands triggered over the lifetime of the bus.
    #[get(type(copy))]
    pub(crate) total_played: u64,
}

/// 3D spatial audio listener pose derived from a `Camera3D` or player avatar.
#[derive(Clone, Copy, Data, Debug, New, PartialEq)]
pub struct AudioListener3D {
    /// Listener world position in meters.
    #[get(type(copy))]
    pub(crate) position: Vec3,
    /// Listener linear velocity in meters/sec for Doppler shift.
    #[get(type(copy))]
    pub(crate) velocity: Vec3,
    /// Unit listener right ear axis for stereo HRTF panning.
    #[get(type(copy))]
    pub(crate) right: Vec3,
}

/// 3D world-space sound emitter with distance rolloff and Doppler velocity.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct SpatialAudioSource3D {
    /// Sound cue identifier.
    #[get(type(copy))]
    pub(crate) cue: SoundCue,
    /// Emitter world position in meters.
    #[get(type(copy))]
    pub(crate) position: Vec3,
    /// Emitter linear velocity in meters/sec for Doppler shift.
    #[get(type(copy))]
    pub(crate) velocity: Vec3,
    /// Nominal unattenuated gain `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) volume: f32,
    /// Nominal playback pitch multiplier (`1.0` = unshifted).
    #[get(type(copy))]
    pub(crate) pitch: f32,
    /// Reference distance in meters inside which gain stays at maximum.
    #[get(type(copy))]
    pub(crate) min_distance: f32,
    /// Maximum audible radius in meters beyond which sound is culled.
    #[get(type(copy))]
    pub(crate) max_distance: f32,
}

/// Real-time continuous procedural soundscape parameters mixed smoothly without voice-trigger clicks.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct ContinuousAudioBed {
    /// Enables continuous harmonic combustion engine synthesis when `true`.
    #[get(type(copy))]
    pub(crate) engine_active: bool,
    /// Normalized engine RPM in `[0.0, 1.0]` (`0.0` idle, `1.0` redline).
    #[get(type(copy))]
    pub(crate) engine_rpm_norm: f32,
    /// Normalized throttle load in `[0.0, 1.0]` controlling harmonic saturation and exhaust bark.
    #[get(type(copy))]
    pub(crate) engine_throttle: f32,
    /// Normalized turbo/nitrous boost spool in `[0.0, 1.0]` driving turbine whine and jet roar.
    #[get(type(copy))]
    pub(crate) engine_boost: f32,
    /// Cylinder count (`8` for V8 rumble, `12` for V12 scream) shaping harmonic overtone spacing.
    #[get(type(copy))]
    pub(crate) engine_cylinders: u8,
    /// Normalized lateral tire drift slip in `[0.0, 1.0]` driving resonant screech bandpass noise.
    #[get(type(copy))]
    pub(crate) tire_slip: f32,
    /// Normalized aerodynamic wind rush intensity in `[0.0, 1.0]` proportional to vehicle speed.
    #[get(type(copy))]
    pub(crate) wind_intensity: f32,
    /// Normalized ambient coastal/vessel water bed level in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) water_ambient: f32,
    /// Normalized dynamic liquid slosh turbulence in `[0.0, 1.0]` driven by tilt or pointer agitation.
    #[get(type(copy))]
    pub(crate) water_slosh: f32,
}
