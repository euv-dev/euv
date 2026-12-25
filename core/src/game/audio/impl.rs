use super::*;

/// Waveform name parser for [`ToneWave`].
impl ToneWave {
    /// Resolves a case-insensitive waveform name (`"sine"`, `"square"`, `"triangle"`, `"saw"`) into a [`ToneWave`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Waveform token string.
    ///
    /// # Returns
    ///
    /// - `Self` - Parsed waveform (`ToneWave::Sine` for unknown names).
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        match name.trim().to_ascii_lowercase().as_str() {
            TONE_WAVE_SQUARE => Self::Square,
            TONE_WAVE_TRIANGLE => Self::Triangle,
            TONE_WAVE_SAW | TONE_WAVE_SAWTOOTH => Self::Saw,
            _ => Self::Sine,
        }
    }
}

/// Click-free procedural PCM synthesizer for [`ToneCommand`].
impl ToneCommand {
    /// Synthesizes mono `f32` PCM samples in `[-1.0, 1.0]` with smooth attack/release anti-click fades.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tone parameters to synthesize.
    /// - `u32` - Target output sample rate in Hertz (`8_000..=96_000`).
    ///
    /// # Returns
    ///
    /// - `Vec<f32>` - Rendered mono PCM buffer.
    #[must_use]
    pub fn synthesize_pcm_f32(&self, sample_rate: u32) -> Vec<f32> {
        let sr: u32 = sample_rate.clamp(8_000, 96_000);
        let dur_ms: u32 = self.get_duration_ms().clamp(10, 2_000);
        let total_samples: usize = ((u64::from(sr) * u64::from(dur_ms)) / 1_000).max(1) as usize;
        let freq: f32 = safe_clamp_f32(self.get_freq_hz(), 40.0, 8_000.0);
        let gain: f32 = safe_clamp_f32(self.get_volume(), 0.0, 1.0);
        let wave: ToneWave = self.get_wave();
        let fade_samples: usize = (total_samples / 10).clamp(1, 256);
        let sr_f: f32 = sr as f32;
        let mut pcm: Vec<f32> = Vec::with_capacity(total_samples);
        for idx in 0..total_samples {
            let phase: f32 = ((idx as f32) * freq / sr_f).fract();
            let raw: f32 = match wave {
                ToneWave::Sine => (phase * TAU).sin(),
                ToneWave::Square => {
                    if phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                ToneWave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
                ToneWave::Saw => 2.0 * phase - 1.0,
            };
            let atk: f32 = if idx < fade_samples {
                (idx as f32) / (fade_samples as f32)
            } else {
                1.0
            };
            let rel_rem: usize = total_samples.saturating_sub(idx);
            let rel: f32 = if rel_rem < fade_samples {
                (rel_rem as f32) / (fade_samples as f32)
            } else {
                1.0
            };
            pcm.push((raw * gain * atk.min(rel)).clamp(-1.0, 1.0));
        }
        pcm
    }
}

/// Default unmuted audio bus at `0.85` master volume.
impl Default for AudioBus {
    /// Creates a default `AudioBus`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready audio bus.
    fn default() -> Self {
        Self {
            master_volume: 0.85,
            muted: false,
            queue: Vec::new(),
            tones: Vec::new(),
            total_played: 0,
        }
    }
}

/// Sound cue scheduling and frame draining for `AudioBus`.
impl AudioBus {
    /// Queues a sound cue with normalized volume, pan, and pitch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable audio bus.
    /// - `SoundCue` - Sound cue to play.
    /// - `f32` - Linear volume `[0.0, 1.0]`.
    /// - `f32` - Stereo pan `[-1.0, 1.0]`.
    /// - `f32` - Pitch multiplier `[0.25, 4.0]`.
    pub fn play(&mut self, cue: SoundCue, volume: f32, pan: f32, pitch: f32) {
        if self.get_muted() {
            return;
        }
        let eff_vol: f32 =
            (safe_clamp_f32(volume, 0.0, 1.0) * self.get_master_volume()).clamp(0.0, 1.0);
        if !eff_vol.is_finite() || eff_vol <= 0.001 {
            return;
        }
        let safe_pan: f32 = if pan.is_finite() {
            pan.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let safe_pitch: f32 = if pitch.is_finite() {
            pitch.clamp(0.25, 4.0)
        } else {
            1.0
        };
        self.get_mut_queue()
            .push(AudioCommand::new(cue, eff_vol, safe_pan, safe_pitch));
        let next_total: u64 = self.get_total_played().saturating_add(1);
        self.set_total_played(next_total);
    }

    /// Drains all queued audio commands for platform audio playback while preserving backing queue capacity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable audio bus.
    ///
    /// # Returns
    ///
    /// - `Vec<AudioCommand>` - Ordered commands emitted since the previous drain.
    pub fn drain(&mut self) -> Vec<AudioCommand> {
        let query_val: &mut Vec<AudioCommand> = self.get_mut_queue();
        if query_val.is_empty() {
            return Vec::new();
        }
        let out: Vec<AudioCommand> = query_val.clone();
        query_val.clear();
        out
    }

    /// Drains all queued audio commands into caller-provided `out` preserving capacity on both buffers (zero steady-state allocations).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable audio bus.
    /// - `&mut Vec<AudioCommand>` - Reusable destination buffer cleared and populated in place.
    pub fn drain_into(&mut self, out: &mut Vec<AudioCommand>) {
        out.clear();
        let query_val: &mut Vec<AudioCommand> = self.get_mut_queue();
        out.extend_from_slice(query_val.as_slice());
        query_val.clear();
    }

    /// Clears all queued audio commands in place while preserving allocated capacity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable audio bus.
    pub fn clear_queue(&mut self) {
        self.get_mut_queue().clear();
        self.get_mut_tones().clear();
    }

    /// Queues a procedural synthesized tone with normalized frequency, duration, waveform, and gain.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable audio bus.
    /// - `f32` - Frequency in Hertz (`40.0..=8000.0`).
    /// - `u32` - Duration in milliseconds (`10..=2000`).
    /// - `ToneWave` - Oscillator waveform shape.
    /// - `f32` - Linear volume `[0.0, 1.0]`.
    pub fn play_tone(&mut self, freq_hz: f32, duration_ms: u32, wave: ToneWave, volume: f32) {
        if self.get_muted() {
            return;
        }
        let eff_vol: f32 =
            (safe_clamp_f32(volume, 0.0, 1.0) * self.get_master_volume()).clamp(0.0, 1.0);
        if !eff_vol.is_finite() || eff_vol <= 0.001 {
            return;
        }
        let safe_freq: f32 = safe_clamp_f32(freq_hz, 40.0, 8_000.0);
        let safe_dur: u32 = duration_ms.clamp(10, 2_000);
        self.get_mut_tones()
            .push(ToneCommand::new(safe_freq, safe_dur, wave, eff_vol));
        let next_total: u64 = self.get_total_played().saturating_add(1);
        self.set_total_played(next_total);
    }

    /// Drains all queued procedural tone commands while preserving backing queue capacity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable audio bus.
    ///
    /// # Returns
    ///
    /// - `Vec<ToneCommand>` - Ordered procedural tone commands emitted since the previous drain.
    pub fn drain_tones(&mut self) -> Vec<ToneCommand> {
        let tones_vec: &mut Vec<ToneCommand> = self.get_mut_tones();
        if tones_vec.is_empty() {
            return Vec::new();
        }
        let out: Vec<ToneCommand> = tones_vec.clone();
        tones_vec.clear();
        out
    }

    /// Spatializes a 3D sound emitter relative to `listener` with inverse-distance attenuation, stereo ear panning, and Doppler shift.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable audio bus.
    /// - `&AudioListener3D` - Active 3D listener pose.
    /// - `&SpatialAudioSource3D` - World-space sound source parameters.
    pub fn play_spatial_3d(&mut self, listener: &AudioListener3D, source: &SpatialAudioSource3D) {
        let delta: Vec3 = source.get_position().sub(listener.get_position());
        let dist: f32 = delta.length();
        let max_d: f32 = source.get_max_distance().max(1.0);
        if !dist.is_finite() || dist >= max_d {
            return;
        }
        let min_d: f32 = source.get_min_distance().clamp(0.25, max_d);
        let atten: f32 = if dist <= min_d {
            1.0
        } else {
            let norm: f32 = ((dist - min_d) / (max_d - min_d).max(0.01)).clamp(0.0, 1.0);
            (1.0 - norm) * (1.0 - norm)
        };
        let to_src: Vec3 = if dist > 1e-4 {
            delta.scale(1.0 / dist)
        } else {
            Vec3::zero()
        };
        let pan: f32 = to_src.dot(listener.get_right()).clamp(-1.0, 1.0);
        let rel_vel: f32 = source
            .get_velocity()
            .sub(listener.get_velocity())
            .dot(to_src);
        let speed_of_sound: f32 = 343.0;
        let doppler: f32 =
            (speed_of_sound / (speed_of_sound + rel_vel).clamp(120.0, 680.0)).clamp(0.5, 2.0);
        self.play(
            source.get_cue(),
            source.get_volume() * atten,
            pan,
            source.get_pitch() * doppler,
        );
    }
}

/// Camera-based listener builder for `AudioListener3D`.
impl AudioListener3D {
    /// Builds an `AudioListener3D` from a `Camera3D` and optional linear velocity.
    ///
    /// # Arguments
    ///
    /// - `&Camera3D` - Active 3D perspective camera.
    /// - `Vec3` - Listener linear velocity in meters/sec.
    ///
    /// # Returns
    ///
    /// - `Self` - Positioned and oriented 3D audio listener.
    #[must_use]
    pub fn from_camera(camera: &Camera3D, velocity: Vec3) -> Self {
        Self::new(camera.get_position(), velocity, camera.right())
    }
}

/// Fluent constructor for `SpatialAudioSource3D`.
impl SpatialAudioSource3D {
    /// Creates a `SpatialAudioSource3D` at `position` with default `[2.0m, 80.0m]` attenuation radius.
    ///
    /// # Arguments
    ///
    /// - `SoundCue` - Sound cue identifier.
    /// - `Vec3` - World-space position in meters.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready 3D spatial audio emitter.
    #[must_use]
    pub fn new(cue: SoundCue, position: Vec3) -> Self {
        Self {
            cue,
            position,
            velocity: Vec3::zero(),
            volume: 1.0,
            pitch: 1.0,
            min_distance: 2.0,
            max_distance: 80.0,
        }
    }

    /// Sets nominal volume and audible `[min_distance, max_distance]` range.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source emitter.
    /// - `f32` - Nominal volume `[0.0, 1.0]`.
    /// - `f32` - Reference full-volume distance in meters.
    /// - `f32` - Maximum audible radius in meters.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated spatial audio source.
    #[must_use]
    pub fn with_range(mut self, volume: f32, min_distance: f32, max_distance: f32) -> Self {
        self.set_volume(volume.clamp(0.0, 1.0));
        self.set_min_distance(min_distance.max(0.25));
        self.set_max_distance(max_distance.max(min_distance + 0.5));
        self
    }
}

/// Sanitized preset builders and audibility helpers for `ContinuousAudioBed`.
impl ContinuousAudioBed {
    /// Returns a completely silent continuous soundscape bed.
    ///
    /// # Returns
    ///
    /// - `Self` - All-zero silent soundscape bed.
    #[must_use]
    pub const fn silent() -> Self {
        Self {
            engine_active: false,
            engine_rpm_norm: 0.0,
            engine_throttle: 0.0,
            engine_boost: 0.0,
            engine_cylinders: 12,
            tire_slip: 0.0,
            wind_intensity: 0.0,
            water_ambient: 0.0,
            water_slosh: 0.0,
        }
    }

    /// Constructs a sanitized 3D racing continuous soundscape bed from vehicle telemetry.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized engine RPM in `[0.0, 1.0]`.
    /// - `f32` - Normalized throttle load in `[0.0, 1.0]`.
    /// - `f32` - Normalized turbo/nitrous boost spool in `[0.0, 1.0]`.
    /// - `u8` - Cylinder count (`8` for V8 or `12` for V12).
    /// - `f32` - Normalized tire slip screech intensity in `[0.0, 1.0]`.
    /// - `f32` - Normalized aerodynamic wind rush intensity in `[0.0, 1.0]`.
    /// - `f32` - Optional water hydroplane slosh level in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized continuous racing audio bed.
    #[must_use]
    pub fn racing(
        rpm_norm: f32,
        throttle: f32,
        boost: f32,
        cylinders: u8,
        tire_slip: f32,
        wind: f32,
        water_slosh: f32,
    ) -> Self {
        Self {
            engine_active: true,
            engine_rpm_norm: if rpm_norm.is_finite() {
                rpm_norm.clamp(0.0, 1.0)
            } else {
                0.0
            },
            engine_throttle: if throttle.is_finite() {
                throttle.clamp(0.0, 1.0)
            } else {
                0.0
            },
            engine_boost: if boost.is_finite() {
                boost.clamp(0.0, 1.0)
            } else {
                0.0
            },
            engine_cylinders: cylinders.clamp(4, 16),
            tire_slip: if tire_slip.is_finite() {
                tire_slip.clamp(0.0, 1.0)
            } else {
                0.0
            },
            wind_intensity: if wind.is_finite() {
                wind.clamp(0.0, 1.0)
            } else {
                0.0
            },
            water_ambient: 0.0,
            water_slosh: if water_slosh.is_finite() {
                water_slosh.clamp(0.0, 1.0)
            } else {
                0.0
            },
        }
    }

    /// Constructs a sanitized coastal/vessel liquid water continuous soundscape bed.
    ///
    /// # Arguments
    ///
    /// - `f32` - Ambient coastal/vessel wave level in `[0.0, 1.0]`.
    /// - `f32` - Dynamic tilt/stir slosh turbulence level in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized continuous liquid audio bed.
    #[must_use]
    pub fn water(ambient: f32, slosh: f32) -> Self {
        Self {
            engine_active: false,
            engine_rpm_norm: 0.0,
            engine_throttle: 0.0,
            engine_boost: 0.0,
            engine_cylinders: 12,
            tire_slip: 0.0,
            wind_intensity: 0.0,
            water_ambient: if ambient.is_finite() {
                ambient.clamp(0.0, 1.0)
            } else {
                0.0
            },
            water_slosh: if slosh.is_finite() {
                slosh.clamp(0.0, 1.0)
            } else {
                0.0
            },
        }
    }

    /// Returns `true` when any continuous generator layer in this bed has audible energy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Continuous audio bed reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether mixing this bed produces non-zero audio energy.
    #[must_use]
    pub fn is_audible(&self) -> bool {
        self.get_engine_active()
            || self.get_tire_slip() > 0.005
            || self.get_wind_intensity() > 0.005
            || self.get_water_ambient() > 0.005
            || self.get_water_slosh() > 0.005
    }
}
