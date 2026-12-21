use super::*;

/// Human-readable formatting for `AudioOutputError`.
impl fmt::Display for AudioOutputError {
    /// Formats an `AudioOutputError` diagnostic message.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::DriverUnavailable => formatter.write_str(AUDIO_ERR_DRIVER_UNAVAILABLE),
            Self::InitializationFailed(code) => {
                write!(formatter, "{AUDIO_ERR_COREAUDIO_INIT} (OSStatus={code})")
            }
            Self::StartFailed(code) => {
                write!(formatter, "{AUDIO_ERR_COREAUDIO_START} (OSStatus={code})")
            }
        }
    }
}

/// Standard `Error` implementation for `AudioOutputError`.
impl Error for AudioOutputError {}

/// Default stereo `48 kHz` audio mixer configuration.
impl Default for AudioOutputConfig {
    /// Creates a default stereo `48 kHz` `AudioOutputConfig`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready stereo audio configuration.
    fn default() -> Self {
        Self::new(
            DEFAULT_AUDIO_SAMPLE_RATE_HZ,
            DEFAULT_AUDIO_CHANNELS,
            DEFAULT_AUDIO_RING_FRAMES,
            DEFAULT_AUDIO_MAX_VOICES,
            0.85,
        )
    }
}

/// Sanitization helpers for `AudioOutputConfig`.
impl AudioOutputConfig {
    /// Returns a clamped copy with valid sample rate, stereo channels, ring capacity, voice cap, and finite gain.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized configuration safe for DSP and hardware drivers.
    #[must_use]
    pub fn sanitized(&self) -> Self {
        let rate: u32 = self
            .get_sample_rate_hz()
            .clamp(MIN_AUDIO_SAMPLE_RATE_HZ, MAX_AUDIO_SAMPLE_RATE_HZ);
        let ring: usize = self.get_ring_frames().max(64);
        let voices: usize = self.get_max_voices().clamp(1, 256);
        let gain: f32 = if self.get_master_gain().is_finite() {
            self.get_master_gain().clamp(0.0, 2.0)
        } else {
            0.85
        };
        Self::new(rate, DEFAULT_AUDIO_CHANNELS, ring, voices, gain)
    }
}

/// Stereo interleaved `f32` ring-buffer producer and consumer operations.
impl StereoPcmRingBuffer {
    /// Allocates a zero-filled stereo ring buffer with `capacity_frames` stereo frames.
    ///
    /// # Arguments
    ///
    /// - `usize` - Stereo frame capacity (clamped to `>= 64`).
    ///
    /// # Returns
    ///
    /// - `Self` - Empty stereo PCM ring buffer.
    #[must_use]
    pub(crate) fn with_capacity(capacity_frames: usize) -> Self {
        let frames: usize = capacity_frames.max(64);
        Self {
            samples: vec![0.0; frames.saturating_mul(2)],
            capacity_frames: frames,
            read_frame: 0,
            write_frame: 0,
            buffered_frames: 0,
            overruns: 0,
            underruns: 0,
        }
    }

    /// Pushes one stereo `(left, right)` frame into the ring buffer, overwriting the oldest frame on overrun.
    ///
    /// # Arguments
    ///
    /// - `f32` - Left channel sample.
    /// - `f32` - Right channel sample.
    pub(crate) fn push_stereo_frame(&mut self, left: f32, right: f32) {
        let capacity: usize = self.get_capacity_frames();
        let write_idx: usize = self.get_write_frame();
        let sample_offset: usize = write_idx.saturating_mul(2);
        let samples_mut: &mut Vec<f32> = self.get_mut_samples();
        if sample_offset + 1 < samples_mut.len() {
            samples_mut[sample_offset] = left;
            samples_mut[sample_offset + 1] = right;
        }
        let next_write: usize = (write_idx + 1) % capacity;
        self.set_write_frame(next_write);
        let buffered: usize = self.get_buffered_frames();
        if buffered >= capacity {
            let next_read: usize = (self.get_read_frame() + 1) % capacity;
            self.set_read_frame(next_read);
            let next_overruns: u64 = self.get_overruns().saturating_add(1);
            self.set_overruns(next_overruns);
        } else {
            self.set_buffered_frames(buffered.saturating_add(1));
        }
    }

    /// Pops one stereo `(left, right)` frame from the ring buffer, or returns `None` when empty.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32)>` - Next buffered stereo frame, or `None` on empty ring.
    pub(crate) fn pop_stereo_frame(&mut self) -> Option<(f32, f32)> {
        let buffered: usize = self.get_buffered_frames();
        if buffered == 0 {
            return None;
        }
        let capacity: usize = self.get_capacity_frames();
        let read_idx: usize = self.get_read_frame();
        let sample_offset: usize = read_idx.saturating_mul(2);
        let left: f32 = self
            .get_samples()
            .get(sample_offset)
            .copied()
            .unwrap_or(0.0);
        let right: f32 = self
            .get_samples()
            .get(sample_offset + 1)
            .copied()
            .unwrap_or(0.0);
        self.set_read_frame((read_idx + 1) % capacity);
        self.set_buffered_frames(buffered.saturating_sub(1));
        Some((left, right))
    }

    /// Clears all buffered stereo frames without reallocating backing storage.
    pub(crate) fn clear(&mut self) {
        self.set_read_frame(0);
        self.set_write_frame(0);
        self.set_buffered_frames(0);
        self.get_mut_samples().fill(0.0);
    }
}

/// Default zeroed continuous DSP synthesizer state with deterministic noise seed.
impl Default for AudioContinuousSynthState {
    /// Creates an initialized silent `AudioContinuousSynthState`.
    ///
    /// # Returns
    ///
    /// - `Self` - Silent continuous soundscape synthesizer state.
    fn default() -> Self {
        Self {
            target_bed: ContinuousAudioBed::silent(),
            smooth_rpm: 0.0,
            smooth_throttle: 0.0,
            smooth_engine_env: 0.0,
            smooth_boost: 0.0,
            smooth_tire_slip: 0.0,
            smooth_wind: 0.0,
            smooth_water_ambient: 0.0,
            smooth_water_slosh: 0.0,
            engine_phase: 0.0,
            turbo_phase: 0.0,
            wave_lfo_left: 0.0,
            wave_lfo_right: 1.4,
            tire_bp_low: 0.0,
            tire_bp_band: 0.0,
            wind_lp_left: 0.0,
            wind_lp_right: 0.0,
            water_lp_left: 0.0,
            water_lp_right: 0.0,
            slosh_bp_low: 0.0,
            slosh_bp_band: 0.0,
            noise_state: 0x51A7_9E3D,
        }
    }
}

/// Resets continuous soundscape targets and filter tails cleanly on pause/stop.
impl AudioContinuousSynthState {
    /// Returns `true` when either the target bed or smoothed filter tails still carry audible energy.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether continuous DSP synthesis should keep running.
    #[must_use]
    pub(crate) fn is_active(&self) -> bool {
        self.get_target_bed().is_audible()
            || self.get_smooth_engine_env() > 0.0005
            || self.get_smooth_tire_slip() > 0.0005
            || self.get_smooth_wind() > 0.0005
            || self.get_smooth_water_ambient() > 0.0005
            || self.get_smooth_water_slosh() > 0.0005
    }

    /// Silences all continuous beds and clears filter memories immediately.
    pub(crate) fn reset_silent(&mut self) {
        let seed: u32 = self.get_noise_state().max(1);
        *self = Self::default();
        self.set_noise_state(seed);
    }
}

/// Polyphonic voice synthesis, gain/pan mixing, and ring-buffer management for `AudioMixerCore`.
impl AudioMixerCore {
    /// Creates an initialized `AudioMixerCore` from `config`.
    ///
    /// # Arguments
    ///
    /// - `AudioOutputConfig` - Sanitized stereo mixer configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready polyphonic mixer core.
    #[must_use]
    pub(crate) fn from_config(config: AudioOutputConfig) -> Self {
        let clean_config: AudioOutputConfig = config.sanitized();
        Self {
            config: clean_config,
            voices: Vec::with_capacity(clean_config.get_max_voices()),
            continuous: AudioContinuousSynthState::default(),
            ring: StereoPcmRingBuffer::with_capacity(clean_config.get_ring_frames()),
            muted: false,
            next_birth_order: 1,
            frames_mixed: 0,
            commands_ingested: 0,
            clipped_samples: 0,
            peak_amplitude: 0.0,
            rate_epoch: 0,
        }
    }

    /// Spawns a synthesized voice for `command`, stealing the oldest voice when polyphony is saturated.
    ///
    /// # Arguments
    ///
    /// - `AudioCommand` - Spatialized cue command drained from `AudioBus`.
    pub(crate) fn enqueue_command(&mut self, command: AudioCommand) {
        let next_ingested: u64 = self.get_commands_ingested().saturating_add(1);
        self.set_commands_ingested(next_ingested);
        let raw_volume: f32 = if command.get_volume().is_finite() {
            command.get_volume().clamp(0.0, 2.0)
        } else {
            0.0
        };
        if raw_volume <= 0.0001 {
            return;
        }
        let pitch: f32 = if command.get_pitch().is_finite() {
            command.get_pitch().clamp(0.25, 4.0)
        } else {
            1.0
        };
        let (pan_left, pan_right): (f32, f32) = equal_power_stereo_gains(command.get_pan());
        let (_, duration_ms): (f32, u32) = cue_synth_params(command.get_cue());
        let sample_rate: u32 = self.get_config().get_sample_rate_hz();
        let duration_frames: u32 =
            ((sample_rate as u64).saturating_mul(duration_ms as u64) / 1_000).max(16) as u32;
        let birth_order: u64 = self.get_next_birth_order();
        self.set_next_birth_order(birth_order.saturating_add(1));
        let seed: u32 = ((birth_order as u32).wrapping_mul(747_796_405)) ^ 0xA5A5_5A5A;
        let voice: AudioSynthVoice = AudioSynthVoice {
            cue: command.get_cue(),
            left_gain: raw_volume * pan_left,
            right_gain: raw_volume * pan_right,
            pitch,
            phase: 0.0,
            elapsed_frames: 0,
            duration_frames,
            noise_state: seed.max(1),
            birth_order,
        };
        let max_voices: usize = self.get_config().get_max_voices();
        let voices: &mut Vec<AudioSynthVoice> = self.get_mut_voices();
        if voices.len() >= max_voices {
            if let Some((oldest_idx, _)) = voices.iter().enumerate().min_by_key(
                |(_, candidate): &(usize, &AudioSynthVoice)| candidate.get_birth_order(),
            ) {
                voices[oldest_idx] = voice;
            }
        } else {
            voices.push(voice);
        }
    }

    /// Synthesizes one stereo `(left, right)` frame across all active voices with soft-knee limiting.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Bounded finite stereo PCM sample pair in `[-1.0, 1.0]`.
    pub(crate) fn render_next_stereo_frame(&mut self) -> (f32, f32) {
        let sample_rate_hz: f32 = self.get_config().get_sample_rate_hz() as f32;
        let master_gain: f32 = if self.get_muted() {
            0.0
        } else {
            self.get_config().get_master_gain()
        };
        let mut left_sum: f32 = 0.0;
        let mut right_sum: f32 = 0.0;
        let mut any_expired: bool = false;
        if master_gain <= 0.0 {
            for voice in self.get_mut_voices().iter_mut() {
                let next_elapsed: u32 = voice.get_elapsed_frames().saturating_add(1);
                voice.set_elapsed_frames(next_elapsed);
                if next_elapsed >= voice.get_duration_frames() {
                    any_expired = true;
                }
            }
        } else {
            if self.get_continuous().is_active() {
                let (bed_l, bed_r): (f32, f32) =
                    synthesize_continuous_bed_sample(self.get_mut_continuous(), sample_rate_hz);
                left_sum += bed_l;
                right_sum += bed_r;
            }
            for voice in self.get_mut_voices().iter_mut() {
                let mono: f32 = synthesize_voice_sample(voice, sample_rate_hz);
                left_sum += mono * voice.get_left_gain();
                right_sum += mono * voice.get_right_gain();
                if voice.get_elapsed_frames() >= voice.get_duration_frames() {
                    any_expired = true;
                }
            }
        }
        if any_expired {
            self.get_mut_voices().retain(|voice: &AudioSynthVoice| {
                voice.get_elapsed_frames() < voice.get_duration_frames()
            });
        }
        let (left_out, left_clipped): (f32, bool) = soft_limit_pcm_sample(left_sum * master_gain);
        let (right_out, right_clipped): (f32, bool) =
            soft_limit_pcm_sample(right_sum * master_gain);
        let clip_inc: u64 = (left_clipped as u64) + (right_clipped as u64);
        if clip_inc > 0 {
            let next_clipped: u64 = self.get_clipped_samples().saturating_add(clip_inc);
            self.set_clipped_samples(next_clipped);
        }
        let frame_peak: f32 = left_out.abs().max(right_out.abs());
        if frame_peak > self.get_peak_amplitude() {
            self.set_peak_amplitude(frame_peak);
        }
        let next_frames: u64 = self.get_frames_mixed().saturating_add(1);
        self.set_frames_mixed(next_frames);
        (left_out, right_out)
    }

    /// Synthesizes `frames` stereo frames from active voices and appends them to the internal ring buffer.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of stereo frames to render into the ring buffer.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of stereo frames mixed.
    pub(crate) fn mix_into_ring(&mut self, frames: usize) -> usize {
        for _ in 0..frames {
            let (left, right): (f32, f32) = self.render_next_stereo_frame();
            self.get_mut_ring().push_stereo_frame(left, right);
        }
        frames
    }

    /// Fills `interleaved_output` (`[L0, R0, L1, R1, ...]`) by draining buffered ring frames first and mixing live voices for any remainder.
    ///
    /// # Arguments
    ///
    /// - `&mut [f32]` - Interleaved stereo destination slice.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of complete stereo frames written.
    pub(crate) fn pull_interleaved_stereo(&mut self, interleaved_output: &mut [f32]) -> usize {
        let total_frames: usize = interleaved_output.len() / 2;
        for frame_index in 0..total_frames {
            let (left, right): (f32, f32) =
                if let Some(buffered) = self.get_mut_ring().pop_stereo_frame() {
                    buffered
                } else if !self.get_voices().is_empty() || self.get_continuous().is_active() {
                    self.render_next_stereo_frame()
                } else {
                    let next_underruns: u64 = self.get_ring().get_underruns().saturating_add(1);
                    self.get_mut_ring().set_underruns(next_underruns);
                    (0.0, 0.0)
                };
            let base: usize = frame_index.saturating_mul(2);
            interleaved_output[base] = left;
            interleaved_output[base + 1] = right;
        }
        if interleaved_output.len() % 2 == 1
            && let Some(trailing) = interleaved_output.last_mut()
        {
            *trailing = 0.0;
        }
        total_frames
    }
}

/// Safe RAII CoreAudio AUHAL/RemoteIO teardown on drop.
#[cfg(any(target_os = "macos", target_os = "ios"))]
/// Implements [`Drop`] for [`CoreAudioAuhalHandle`].
impl Drop for CoreAudioAuhalHandle {
    /// Stops and disposes the native CoreAudio `AudioUnit` and frees its callback context.
    fn drop(&mut self) {
        dispose_coreaudio_auhal(self);
    }
}

/// Cross-platform native driver lifecycle management on `NativeAudioDriverSlot`.
impl NativeAudioDriverSlot {
    /// Stops and releases any active native OS audio output driver handle.
    pub(crate) fn stop_native(&mut self) {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            self.set_coreaudio(None);
        }
        #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
        drop(self.get_mut_output().take());
        #[cfg(not(any(target_os = "macos", target_os = "ios")))]
        #[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
        {
            #[cfg(target_arch = "wasm32")]
            #[cfg(not(feature = "guest-wasm"))]
            web_audio_silence();
            self.set_active(false);
        }
    }
}

/// Structured `Debug` formatting for `AudioOutputBackend`.
impl fmt::Debug for AudioOutputBackend {
    /// Formats `AudioOutputBackend` driver, state, and live mixer telemetry.
    ///
    /// # Arguments
    ///
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let metrics: AudioOutputMetrics = self.metrics();
        write!(
            formatter,
            "AudioOutputBackend(driver={:?}, state={:?}, voices={}, frames={})",
            metrics.get_driver_kind(),
            metrics.get_state(),
            metrics.get_active_voices(),
            metrics.get_frames_mixed(),
        )
    }
}

/// Default pull-mode `AudioOutputBackend` ready for cross-platform deterministic mixing.
impl Default for AudioOutputBackend {
    /// Creates a default pull-mode `AudioOutputBackend`.
    ///
    /// # Returns
    ///
    /// - `Self` - Running stereo `48 kHz` pull mixer.
    fn default() -> Self {
        Self::new_pull_mixer(AudioOutputConfig::default())
    }
}

/// Safe teardown stopping any active hardware driver on `AudioOutputBackend` drop.
impl Drop for AudioOutputBackend {
    /// Ensures native OS audio handles are cleanly stopped and disposed on drop.
    fn drop(&mut self) {
        self.stop();
    }
}

/// Production `AudioBus` ingestion, stereo PCM ring-buffer mixing, and native CoreAudio AUHAL startup for `AudioOutputBackend`.
impl AudioOutputBackend {
    /// Creates a deterministic cross-platform pull-mode stereo PCM mixer backend.
    ///
    /// # Arguments
    ///
    /// - `AudioOutputConfig` - Requested audio sample rate, ring size, polyphony, and master gain.
    ///
    /// # Returns
    ///
    /// - `Self` - Running pull-mode stereo PCM mixer.
    #[must_use]
    pub fn new_pull_mixer(config: AudioOutputConfig) -> Self {
        let clean: AudioOutputConfig = config.sanitized();
        let core: Arc<RwLock<AudioMixerCore>> =
            Arc::new(RwLock::new(AudioMixerCore::from_config(clean)));
        Self {
            config: clean,
            core,
            driver_kind: AudioDriverKind::PullMixer,
            state: AudioOutputState::Running,
            native_slot: NativeAudioDriverSlot::default(),
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            pump_scratch: Vec::new(),
        }
    }

    /// Starts one native PCM owner for this mixer. Best-effort sessions open on the worker.
    ///
    /// # Arguments
    ///
    /// - `AudioOutputConfig` - Sanitized mixer configuration.
    /// - `bool` - Whether to wait for an initial device-open result.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Native driver or startup error.
    #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
    fn start_stream(config: AudioOutputConfig, explicit: bool) -> Result<Self, AudioOutputError> {
        let mut backend: Self = Self::new_pull_mixer(config);
        let worker: PcmOutputWorker = PcmOutputWorker::start(
            Arc::clone(backend.get_core()),
            config.get_sample_rate_hz(),
            explicit,
            NativePcmSink::open,
            NativePcmSink::write,
        )?;
        *backend.get_mut_native_slot().get_mut_output() = Some(worker);
        #[cfg(target_os = "android")]
        backend.set_driver_kind(AudioDriverKind::AndroidAAudio);
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        backend.set_driver_kind(AudioDriverKind::LinuxAlsa);
        #[cfg(target_env = "ohos")]
        backend.set_driver_kind(AudioDriverKind::OpenHarmonyAudio);
        #[cfg(target_os = "windows")]
        backend.set_driver_kind(AudioDriverKind::WindowsWaveOut);
        Ok(backend)
    }

    /// Wakes a sleeping stream after the mixer lock has been released.
    fn wake_stream(&mut self) {
        #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
        if let Some(worker) = self.get_mut_native_slot().get_mut_output() {
            worker.wake();
        }
    }

    /// Initializes native platform audio or the browser's gesture-gated Web Audio output.
    ///
    /// # Arguments
    ///
    /// - `AudioOutputConfig` - Requested stereo audio stream configuration.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Running native hardware audio backend or explicit error.
    pub fn start_native(config: AudioOutputConfig) -> Result<Self, AudioOutputError> {
        let clean: AudioOutputConfig = config.sanitized();
        let active_route: AudioRouteKind = PlatformAudioBridge::audio_route_current();
        if !active_route.is_external_headset() && active_route != AudioRouteKind::SystemDefault {
            let _: AudioRouteKind =
                PlatformAudioBridge::audio_route_set(AudioRouteKind::SystemDefault);
        }
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            let core: Arc<RwLock<AudioMixerCore>> =
                Arc::new(RwLock::new(AudioMixerCore::from_config(clean)));
            let handle: CoreAudioAuhalHandle = open_coreaudio_auhal(clean, Arc::clone(&core))?;
            let mut slot: NativeAudioDriverSlot = NativeAudioDriverSlot::default();
            slot.set_coreaudio(Some(handle));
            let driver_kind: AudioDriverKind = if cfg!(target_os = "ios") {
                AudioDriverKind::CoreAudioRemoteIo
            } else {
                AudioDriverKind::CoreAudioAuhal
            };
            Ok(Self {
                config: clean,
                core,
                driver_kind,
                state: AudioOutputState::Running,
                native_slot: slot,
            })
        }
        #[cfg(target_arch = "wasm32")]
        #[cfg(not(feature = "guest-wasm"))]
        {
            let core: Arc<RwLock<AudioMixerCore>> =
                Arc::new(RwLock::new(AudioMixerCore::from_config(clean)));
            let mut slot: NativeAudioDriverSlot = NativeAudioDriverSlot::default();
            slot.set_active(true);
            Ok(Self {
                config: clean,
                core,
                driver_kind: AudioDriverKind::WebAudio,
                state: AudioOutputState::Running,
                native_slot: slot,
                pump_scratch: Vec::with_capacity(WEB_AUDIO_MAX_CHUNK_FRAMES * 2),
            })
        }
        #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
        {
            Self::start_stream(clean, true)
        }
        #[cfg(not(any(target_os = "macos", target_os = "ios")))]
        #[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
        #[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
        {
            let _: AudioOutputConfig = clean;
            Err(AudioOutputError::DriverUnavailable)
        }
    }

    /// Starts the best available cross-platform audio driver, falling back gracefully to silent `PullMixer` in headless/CI environments.
    ///
    /// # Arguments
    ///
    /// - `AudioOutputConfig` - Requested stereo audio stream configuration.
    /// - `bool` - Force silent `PullMixer` mode (for headless tests or CI).
    ///
    /// # Returns
    ///
    /// - `Self` - Ready `AudioOutputBackend` guaranteed never to fail or panic.
    #[must_use]
    pub fn start_best_effort(config: AudioOutputConfig, force_headless: bool) -> Self {
        let clean: AudioOutputConfig = config.sanitized();
        if force_headless || should_use_headless_audio() {
            return Self::new_pull_mixer(clean);
        }
        #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
        let output: Result<Self, AudioOutputError> = Self::start_stream(clean, false);
        #[cfg(not(any(target_os = "android", target_os = "linux", target_os = "windows")))]
        let output: Result<Self, AudioOutputError> = Self::start_native(clean);
        output.unwrap_or_else(|_| Self::new_pull_mixer(clean))
    }

    /// Updates the continuous procedural soundscape bed mixed smoothly alongside one-shot SFX voices.
    ///
    /// # Arguments
    ///
    /// - `ContinuousAudioBed` - Latest sanitized continuous soundscape parameters.
    pub fn set_continuous_bed(&mut self, bed: ContinuousAudioBed) {
        let Some(guard) = safe_rwlock_write(self.get_core()) else {
            return;
        };
        let mut guard: RwLockWriteGuard<'_, AudioMixerCore> = guard;
        let activate: bool = bed.is_audible() && !guard.get_continuous().is_active();
        guard.get_mut_continuous().set_target_bed(bed);
        drop(guard);
        if activate {
            self.wake_stream();
        }
    }

    /// Immediately silences all continuous soundscape layers and clears queued voices.
    pub fn clear_all_sound(&mut self) {
        if let Some(guard) = safe_rwlock_write(self.get_core()) {
            let mut guard: RwLockWriteGuard<'_, AudioMixerCore> = guard;
            guard.get_mut_voices().clear();
            guard.get_mut_continuous().reset_silent();
            guard.get_mut_ring().clear();
        }
        #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
        if let Some(worker) = self.get_mut_native_slot().get_mut_output() {
            worker.flush();
        }
        #[cfg(target_arch = "wasm32")]
        #[cfg(not(feature = "guest-wasm"))]
        if self.get_driver_kind() == AudioDriverKind::WebAudio {
            web_audio_silence();
        }
    }

    /// Unlocks browser Web Audio on a user interaction gesture (`wasm32` only; harmless no-op on native).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when unlocked or already native.
    pub fn unlock_user_gesture(&mut self) -> bool {
        #[cfg(target_arch = "wasm32")]
        #[cfg(not(feature = "guest-wasm"))]
        {
            if self.get_driver_kind() == AudioDriverKind::WebAudio {
                return web_audio_unlock_gesture();
            }
            false
        }
        #[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
        {
            true
        }
    }

    /// Pumps one frame of stereo PCM into the Web Audio streaming bridge on `wasm32` (no-op on CoreAudio pull-thread and `PullMixer`).
    ///
    /// # Arguments
    ///
    /// - `f32` - Elapsed frame timestep in seconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of stereo frames submitted to Web Audio (`0` on native pull drivers).
    pub fn pump_web_audio_frame(&mut self, dt_secs: f32) -> usize {
        #[cfg(target_arch = "wasm32")]
        #[cfg(not(feature = "guest-wasm"))]
        {
            if self.get_driver_kind() != AudioDriverKind::WebAudio
                || self.get_state() != AudioOutputState::Running
                || !web_audio_is_running()
            {
                return 0;
            }
            let safe_dt: f32 = if dt_secs.is_finite() && dt_secs > 0.0 {
                dt_secs.clamp(0.004, 0.064)
            } else {
                1.0 / 60.0
            };
            let sample_rate_hz: u32 = self.get_config().get_sample_rate_hz();
            let target_frames: usize = ((sample_rate_hz as f32 * safe_dt).round() as usize)
                .clamp(WEB_AUDIO_MIN_CHUNK_FRAMES, WEB_AUDIO_MAX_CHUNK_FRAMES);
            let has_audio: bool = safe_rwlock_read(self.get_core()).is_some_and(
                |guard: RwLockReadGuard<'_, AudioMixerCore>| {
                    !guard.get_muted()
                        && (!guard.get_voices().is_empty()
                            || guard.get_continuous().is_active()
                            || guard.get_ring().get_buffered_frames() > 0)
                },
            );
            if !has_audio {
                return 0;
            }
            let sample_count: usize = target_frames.saturating_mul(2);
            self.get_mut_pump_scratch().resize(sample_count, 0.0);
            let pulled: usize = {
                let Self {
                    core, pump_scratch, ..
                } = self;
                if let Some(guard) = safe_rwlock_write(core) {
                    let mut guard: RwLockWriteGuard<'_, AudioMixerCore> = guard;
                    guard.pull_interleaved_stereo(pump_scratch.as_mut_slice())
                } else {
                    0
                }
            };
            if pulled > 0
                && self.get_config().get_master_gain() > 0.0
                && web_audio_push_pcm(self.get_pump_scratch().as_slice(), sample_rate_hz)
            {
                pulled
            } else {
                0
            }
        }
        #[cfg(not(all(target_arch = "wasm32", not(feature = "guest-wasm"))))]
        {
            let _: f32 = dt_secs;
            0
        }
    }

    /// Drains all pending `AudioCommand` items from `bus` into active mixer voices while syncing mute state.
    ///
    /// # Arguments
    ///
    /// - `&mut AudioBus` - Source game audio bus drained in place.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of audio commands ingested from `bus`.
    pub fn ingest_bus(&mut self, bus: &mut AudioBus) -> usize {
        let commands: Vec<AudioCommand> = bus.drain();
        let count: usize = commands.len();
        let bus_muted: bool = bus.get_muted();
        let Some(guard) = safe_rwlock_write(self.get_core()) else {
            let mut restored: Vec<AudioCommand> = commands;
            restored.append(bus.get_mut_queue());
            *bus.get_mut_queue() = restored;
            return 0;
        };
        let mut guard: RwLockWriteGuard<'_, AudioMixerCore> = guard;
        let mute_changed: bool = guard.get_muted() != bus_muted;
        guard.set_muted(bus_muted);
        if bus_muted {
            guard.get_mut_ring().clear();
        }
        for command in commands {
            guard.enqueue_command(command);
        }
        drop(guard);
        #[cfg(target_arch = "wasm32")]
        #[cfg(not(feature = "guest-wasm"))]
        if mute_changed && bus_muted && self.get_driver_kind() == AudioDriverKind::WebAudio {
            web_audio_silence();
        }
        if count > 0 || mute_changed {
            self.wake_stream();
        }
        #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
        if mute_changed
            && bus_muted
            && let Some(worker) = self.get_mut_native_slot().get_mut_output()
        {
            worker.flush();
        }
        count
    }

    /// Enqueues a single spatialized `AudioCommand` directly into the mixer voice pool.
    ///
    /// # Arguments
    ///
    /// - `AudioCommand` - Audio command specifying cue, volume, pan, and pitch.
    pub fn enqueue_command(&mut self, command: AudioCommand) {
        let Some(guard) = safe_rwlock_write(self.get_core()) else {
            return;
        };
        let mut guard: RwLockWriteGuard<'_, AudioMixerCore> = guard;
        guard.enqueue_command(command);
        drop(guard);
        self.wake_stream();
    }

    /// Synthesizes `frames` stereo PCM frames into the internal ring buffer for asynchronous playback or inspection.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of stereo frames to mix into the ring buffer.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of stereo frames mixed.
    pub fn mix_into_ring(&mut self, frames: usize) -> usize {
        if self.get_state() != AudioOutputState::Running || frames == 0 {
            return 0;
        }
        let Some(mut guard) = safe_rwlock_write(self.get_core()) else {
            return 0;
        };
        let mixed: usize = guard.mix_into_ring(frames);
        drop(guard);
        self.wake_stream();
        mixed
    }

    /// Pulls interleaved stereo `f32` PCM samples (`[L0, R0, L1, R1, ...]`) bounded strictly in `[-1.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `&mut [f32]` - Interleaved stereo destination slice.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of stereo frames written to `output`.
    pub fn pull_interleaved_f32(&mut self, output: &mut [f32]) -> usize {
        if self.get_state() != AudioOutputState::Running {
            output.fill(0.0);
            return output.len() / 2;
        }
        if let Some(guard) = safe_rwlock_write(self.get_core()) {
            let mut guard: RwLockWriteGuard<'_, AudioMixerCore> = guard;
            guard.pull_interleaved_stereo(output)
        } else {
            output.fill(0.0);
            output.len() / 2
        }
    }

    /// Synchronizes the mixer rate and drops buffered samples from a previous clock.
    /// A running CoreAudio unit retains its negotiated rate until it is reopened.
    ///
    /// # Arguments
    ///
    /// - `AudioOutputConfig` - Requested mixer configuration, sanitized before use.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - This backend, unchanged when the mixer lock is unavailable.
    pub fn set_config(&mut self, config: AudioOutputConfig) -> &mut Self {
        let mut next: AudioOutputConfig = config.sanitized();
        let rate_changed: bool;
        #[cfg(target_arch = "wasm32")]
        #[cfg(not(feature = "guest-wasm"))]
        let silence: bool;
        {
            let Self {
                core,
                config,
                driver_kind,
                ..
            } = self;
            let Some(mut mixer) = safe_rwlock_write(core) else {
                return self;
            };
            let previous: AudioOutputConfig = mixer.get_config();
            if matches!(
                *driver_kind,
                AudioDriverKind::CoreAudioAuhal | AudioDriverKind::CoreAudioRemoteIo
            ) {
                next.set_sample_rate_hz(previous.get_sample_rate_hz());
            }
            rate_changed = previous.get_sample_rate_hz() != next.get_sample_rate_hz();
            if rate_changed {
                mixer.get_mut_ring().clear();
                let next_epoch: u64 = mixer.get_rate_epoch().wrapping_add(1);
                mixer.set_rate_epoch(next_epoch);
            }
            #[cfg(target_arch = "wasm32")]
            #[cfg(not(feature = "guest-wasm"))]
            {
                silence = *driver_kind == AudioDriverKind::WebAudio
                    && (rate_changed
                        || (previous.get_master_gain() > 0.0 && next.get_master_gain() == 0.0));
            }
            mixer.set_config(next);
            *config = next;
        }
        #[cfg(target_arch = "wasm32")]
        #[cfg(not(feature = "guest-wasm"))]
        if silence {
            web_audio_silence();
        }
        if rate_changed {
            #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
            if let Some(worker) = self.get_mut_native_slot().get_mut_output() {
                worker.flush();
            }
            self.wake_stream();
        }
        self
    }

    /// Updates the mixer master linear output gain (clamped to `[0.0, 2.0]`).
    ///
    /// # Arguments
    ///
    /// - `f32` - Target master linear gain.
    pub fn set_master_gain(&mut self, gain: f32) {
        let clamped: f32 = if gain.is_finite() {
            gain.clamp(0.0, 2.0)
        } else {
            0.0
        };
        let mut next_config: AudioOutputConfig = self.get_config();
        next_config.set_master_gain(clamped);
        self.set_config(next_config);
    }

    /// Toggles global audio mixer muting without stopping active voice progression.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to mute output to silence, `false` to unmute.
    pub fn set_muted(&mut self, muted: bool) {
        let Some(guard) = safe_rwlock_write(self.get_core()) else {
            return;
        };
        let mut guard: RwLockWriteGuard<'_, AudioMixerCore> = guard;
        if guard.get_muted() == muted {
            return;
        }
        guard.set_muted(muted);
        if muted {
            guard.get_mut_ring().clear();
        }
        drop(guard);
        #[cfg(target_arch = "wasm32")]
        #[cfg(not(feature = "guest-wasm"))]
        if self.get_driver_kind() == AudioDriverKind::WebAudio {
            if muted {
                web_audio_silence();
            } else {
                let _: bool = web_audio_unlock_gesture();
            }
        }
        #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
        if let Some(worker) = self.get_mut_native_slot().get_mut_output() {
            worker.flush();
        }
    }

    /// Pauses output rendering without discarding queued voices or buffered frames.
    pub fn pause(&mut self) {
        if self.get_state() == AudioOutputState::Running {
            self.set_state(AudioOutputState::Paused);
            #[cfg(target_arch = "wasm32")]
            #[cfg(not(feature = "guest-wasm"))]
            if self.get_driver_kind() == AudioDriverKind::WebAudio {
                web_audio_silence();
            }
            #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
            if let Some(worker) = self.get_mut_native_slot().get_mut_output() {
                worker.set_paused(true);
            }
        }
    }

    /// Resumes an output backend after a pause.
    pub fn resume(&mut self) {
        if self.get_state() == AudioOutputState::Paused {
            self.set_state(AudioOutputState::Running);
            #[cfg(target_arch = "wasm32")]
            #[cfg(not(feature = "guest-wasm"))]
            if self.get_driver_kind() == AudioDriverKind::WebAudio {
                let _: bool = web_audio_unlock_gesture();
            }
            #[cfg(any(target_os = "android", target_os = "linux", target_os = "windows"))]
            if let Some(worker) = self.get_mut_native_slot().get_mut_output() {
                worker.set_paused(false);
            }
        }
    }

    /// Stops any native OS audio driver, clears buffered PCM frames, and transitions to `Stopped`.
    pub fn stop(&mut self) {
        self.get_mut_native_slot().stop_native();
        if let Some(guard) = safe_rwlock_write(self.get_core()) {
            let mut guard: RwLockWriteGuard<'_, AudioMixerCore> = guard;
            guard.get_mut_voices().clear();
            guard.get_mut_continuous().reset_silent();
            guard.get_mut_ring().clear();
        }
        self.set_state(AudioOutputState::Stopped);
    }

    /// Captures a live telemetry snapshot of driver status, voice count, ring fill, underruns, and peak amplitude.
    ///
    /// # Returns
    ///
    /// - `AudioOutputMetrics` - Current audio output telemetry snapshot.
    #[must_use]
    pub fn metrics(&self) -> AudioOutputMetrics {
        let driver: AudioDriverKind = self.get_driver_kind();
        let state: AudioOutputState = self.get_state();
        let active_route: AudioRouteKind = PlatformAudioBridge::audio_route_current();
        let Some(guard) = safe_rwlock_read(self.get_core()) else {
            return AudioOutputMetrics {
                driver_kind: driver,
                state,
                active_route,
                ..AudioOutputMetrics::default()
            };
        };
        let guard: RwLockReadGuard<'_, AudioMixerCore> = guard;
        AudioOutputMetrics {
            driver_kind: driver,
            state,
            active_voices: guard.get_voices().len(),
            frames_mixed: guard.get_frames_mixed(),
            commands_ingested: guard.get_commands_ingested(),
            ring_buffered_frames: guard.get_ring().get_buffered_frames(),
            ring_underruns: guard.get_ring().get_underruns(),
            ring_overruns: guard.get_ring().get_overruns(),
            clipped_samples: guard.get_clipped_samples(),
            peak_amplitude: guard.get_peak_amplitude(),
            active_route,
        }
    }

    /// Returns the currently active system audio output route queried via `PlatformAudioBridge`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Audio output backend reference.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Active hardware or OS-selected audio output route.
    #[must_use]
    pub fn active_route(&self) -> AudioRouteKind {
        PlatformAudioBridge::audio_route_current()
    }

    /// Returns `true` when the active audio output route respects connected Bluetooth, wired, or USB headsets (or `SystemDefault`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Audio output backend reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when external headsets are honored.
    #[must_use]
    pub fn respects_external_headset(&self) -> bool {
        PlatformAudioBridge::audio_route_respects_external_headset()
    }

    /// Requests switching the system audio output route while respecting connected Bluetooth, wired, or USB headsets by default.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Audio output backend reference.
    /// - `AudioRouteKind` - Target audio output route.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Resulting active route after external-headset priority rules.
    pub fn set_output_route(&self, route: AudioRouteKind) -> AudioRouteKind {
        PlatformAudioBridge::audio_route_set(route)
    }

    /// Forces switching the system audio output route (e.g. explicit user-initiated Speaker override).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Audio output backend reference.
    /// - `AudioRouteKind` - Target audio output route.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Resulting active audio output route.
    pub fn set_output_route_force(&self, route: AudioRouteKind) -> AudioRouteKind {
        PlatformAudioBridge::audio_route_set_force(route)
    }
}

/// Default unmuted lazy `GameAudioSession` with automatic headless test detection.
impl Default for GameAudioSession {
    /// Creates a default lazy `GameAudioSession`.
    ///
    /// # Returns
    ///
    /// - `Self` - Shared lazy game audio session handle.
    fn default() -> Self {
        Self::new()
    }
}

/// High-level cross-platform game audio lifecycle, muting, bus ingestion, and continuous soundscape API for `GameAudioSession`.
impl GameAudioSession {
    /// Creates a new lazy `GameAudioSession` that starts native or WebAudio output on first active unmuted game frame.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready cloneable game audio controller.
    #[must_use]
    pub fn new() -> Self {
        Self::with_headless(should_use_headless_audio())
    }

    /// Creates a `GameAudioSession` explicitly configured for headless (`PullMixer`) or live hardware output.
    ///
    /// # Arguments
    ///
    /// - `bool` - When `true`, strictly uses deterministic software `PullMixer` without opening hardware speakers.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready cloneable game audio controller.
    #[must_use]
    pub fn with_headless(headless: bool) -> Self {
        Self {
            inner: Rc::new(RefCell::new(GameAudioSessionInner {
                backend: None,
                muted: false,
                bus_muted: false,
                master_gain: 0.85,
                headless,
                gesture_unlocked: false,
            })),
        }
    }

    /// Ensures the backing `AudioOutputBackend` is initialized and synchronized with current mute/gain settings.
    ///
    /// # Arguments
    ///
    /// - `&mut GameAudioSessionInner` - Mutable inner session state.
    ///
    /// # Returns
    ///
    /// - `&mut AudioOutputBackend` - Live initialized audio backend reference.
    fn ensure_backend_locked(inner: &mut GameAudioSessionInner) -> &mut AudioOutputBackend {
        let gain: f32 = inner.master_gain;
        let muted: bool = inner.muted || inner.bus_muted;
        let headless: bool = inner.headless;
        let unlocked: bool = inner.gesture_unlocked;
        inner.backend.get_or_insert_with(|| {
            let mut cfg: AudioOutputConfig = AudioOutputConfig::default();
            cfg.set_master_gain(gain);
            let mut backend: AudioOutputBackend =
                AudioOutputBackend::start_best_effort(cfg, headless);
            backend.set_muted(muted);
            if unlocked {
                let _: bool = backend.unlock_user_gesture();
            }
            backend
        })
    }

    /// Unlocks browser Web Audio on the first pointer/key gesture (no-op on native platforms).
    pub fn unlock_from_user_gesture(&self) {
        let Self { inner } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            guard.gesture_unlocked = true;
            if let Some(backend) = guard.backend.as_mut() {
                let _: bool = backend.unlock_user_gesture();
            } else if !guard.headless {
                #[cfg(target_arch = "wasm32")]
                #[cfg(not(feature = "guest-wasm"))]
                {
                    let _: bool = web_audio_unlock_gesture();
                }
            }
        }
    }

    /// Returns whether global game audio output is currently muted.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when muted.
    #[must_use]
    pub fn is_muted(&self) -> bool {
        let Self { inner } = self;
        inner
            .try_borrow()
            .map(|guard: Ref<'_, GameAudioSessionInner>| guard.muted)
            .unwrap_or(true)
    }

    /// Updates global game audio mute state immediately, silencing any active beds or WebAudio output when muted.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to mute, `false` to unmute.
    pub fn set_muted(&self, muted: bool) {
        let Self { inner } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            guard.muted = muted;
            let effective_mute: bool = muted || guard.bus_muted;
            if let Some(backend) = guard.backend.as_mut() {
                backend.set_muted(effective_mute);
                if muted {
                    backend.clear_all_sound();
                } else if !effective_mute {
                    let _: bool = backend.unlock_user_gesture();
                }
            } else if !muted && !effective_mute && !guard.headless {
                #[cfg(target_arch = "wasm32")]
                #[cfg(not(feature = "guest-wasm"))]
                {
                    let _: bool = web_audio_unlock_gesture();
                }
            }
        }
    }

    /// Updates master linear volume in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Linear volume gain.
    pub fn set_master_gain(&self, gain: f32) {
        let clamped: f32 = if gain.is_finite() {
            gain.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let Self { inner } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            guard.master_gain = clamped;
            if let Some(backend) = guard.backend.as_mut() {
                backend.set_master_gain(clamped);
            }
        }
    }

    /// Drains all pending `AudioCommand` items from `bus` into the audio mixer and applies global mute state.
    ///
    /// # Arguments
    ///
    /// - `&mut AudioBus` - Source game audio bus drained in place.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of sound commands ingested.
    pub fn ingest_bus(&self, bus: &mut AudioBus) -> usize {
        let Self { inner } = self;
        let Ok(mut guard) = inner.try_borrow_mut() else {
            bus.clear_queue();
            return 0;
        };
        let bus_muted: bool = bus.get_muted();
        let mute_changed: bool = guard.bus_muted != bus_muted;
        guard.bus_muted = bus_muted;
        if bus.get_queue().is_empty() {
            if mute_changed
                && !guard.muted
                && let Some(backend) = guard.backend.as_mut()
            {
                backend.set_muted(bus_muted);
            }
            return 0;
        }
        if guard.muted {
            bus.clear_queue();
            return 0;
        }
        let backend: &mut AudioOutputBackend = Self::ensure_backend_locked(&mut guard);
        if backend.get_state() == AudioOutputState::Paused {
            backend.resume();
        }
        backend.ingest_bus(bus)
    }

    /// Updates the continuous procedural soundscape bed (engine, drift, wind, water) for the active game frame.
    ///
    /// # Arguments
    ///
    /// - `ContinuousAudioBed` - Latest soundscape parameters.
    pub fn set_continuous_bed(&self, bed: ContinuousAudioBed) {
        let Self { inner } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            if guard.muted {
                if let Some(backend) = guard.backend.as_mut() {
                    backend.set_continuous_bed(ContinuousAudioBed::silent());
                }
                return;
            }
            if !bed.is_audible() && guard.backend.is_none() {
                return;
            }
            let backend: &mut AudioOutputBackend = Self::ensure_backend_locked(&mut guard);
            if backend.get_state() == AudioOutputState::Paused && bed.is_audible() {
                backend.resume();
            }
            backend.set_continuous_bed(bed);
        }
    }

    /// Advances frame-driven audio streaming (`WebAudio` chunk scheduling on `wasm32`; no-op on CoreAudio pull thread).
    ///
    /// # Arguments
    ///
    /// - `f32` - Simulation timestep in seconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Stereo frames pushed to streaming output (`0` on pull drivers).
    pub fn pump_frame(&self, dt_secs: f32) -> usize {
        let Self { inner } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            if guard.muted {
                return 0;
            }
            if let Some(backend) = guard.backend.as_mut() {
                return backend.pump_web_audio_frame(dt_secs);
            }
        }
        0
    }

    /// Immediately silences all voices and continuous beds and pauses output when leaving a game route or backgrounding.
    pub fn silence_and_pause(&self) {
        let Self { inner } = self;
        if let Ok(mut guard) = inner.try_borrow_mut()
            && let Some(backend) = guard.backend.as_mut()
        {
            backend.clear_all_sound();
            backend.pause();
        }
    }

    /// Resumes a paused audio session when entering or unpausing a game route.
    pub fn resume(&self) {
        let Self { inner } = self;
        if let Ok(mut guard) = inner.try_borrow_mut()
            && !guard.muted
        {
            let unlocked: bool = guard.gesture_unlocked;
            if let Some(backend) = guard.backend.as_mut() {
                backend.resume();
                if unlocked {
                    let _: bool = backend.unlock_user_gesture();
                }
            }
        }
    }

    /// Pulls interleaved stereo PCM samples directly for deterministic testing or offline capture.
    ///
    /// # Arguments
    ///
    /// - `&mut [f32]` - Interleaved stereo destination buffer.
    ///
    /// # Returns
    ///
    /// - `usize` - Stereo frames written.
    pub fn pull_interleaved_f32(&self, output: &mut [f32]) -> usize {
        let Self { inner } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            let backend: &mut AudioOutputBackend = Self::ensure_backend_locked(&mut guard);
            return backend.pull_interleaved_f32(output);
        }
        output.fill(0.0);
        output.len() / 2
    }

    /// Returns live `AudioOutputMetrics` when the backend has been initialized, or default metrics when still dormant.
    ///
    /// # Returns
    ///
    /// - `AudioOutputMetrics` - Current mixer telemetry snapshot.
    #[must_use]
    pub fn metrics(&self) -> AudioOutputMetrics {
        let Self { inner } = self;
        inner
            .try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, GameAudioSessionInner>| {
                guard.backend.as_ref().map(AudioOutputBackend::metrics)
            })
            .unwrap_or_else(|| AudioOutputMetrics {
                active_route: PlatformAudioBridge::audio_route_current(),
                ..AudioOutputMetrics::default()
            })
    }

    /// Returns the currently active system audio output route queried via `PlatformAudioBridge`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Game audio session reference.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Active hardware or OS-selected audio output route.
    #[must_use]
    pub fn active_route(&self) -> AudioRouteKind {
        PlatformAudioBridge::audio_route_current()
    }

    /// Returns `true` when the active audio route honors connected Bluetooth, wired, or USB headsets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Game audio session reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when external headsets are respected.
    #[must_use]
    pub fn respects_external_headset(&self) -> bool {
        PlatformAudioBridge::audio_route_respects_external_headset()
    }

    /// Requests switching the active system audio output route while respecting connected Bluetooth/wired headsets by default.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Game audio session reference.
    /// - `AudioRouteKind` - Target audio output route.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Resulting active audio output route.
    pub fn set_output_route(&self, route: AudioRouteKind) -> AudioRouteKind {
        PlatformAudioBridge::audio_route_set(route)
    }
}

/// Extended static associated API wrappers on `GameAudioSession`.
impl GameAudioSession {
    /// Synchronously unlocks and resumes browser Web Audio inside a native DOM user gesture (`pointerdown`, `mousedown`, `touchstart`, `keydown`); harmless `true` no-op on native platforms.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when audio is unlocked/running or running on a native platform.
    pub fn unlock_web_audio_from_user_gesture() -> bool {
        unlock_web_audio_from_user_gesture()
    }
}
