use super::*;

/// Default voice-optimized microphone capture settings (`16 kHz`, mono, `20 ms`, voice processing enabled).
impl Default for AudioInputConfig {
    /// Creates the default cross-platform microphone capture configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `16 kHz` mono `20 ms` capture configuration.
    fn default() -> Self {
        Self {
            sample_rate_hz: AUDIO_DEFAULT_SAMPLE_RATE_HZ,
            channels: AUDIO_DEFAULT_CHANNELS,
            frame_ms: AUDIO_DEFAULT_FRAME_MS,
            prefer_voice_processing: true,
        }
    }
}

/// Human-readable diagnostic formatting for `AudioCaptureError`.
impl fmt::Display for AudioCaptureError {
    /// Formats `self` into a human-readable diagnostic message.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Capture error variant.
    /// - `&mut Formatter<'_>` - Destination text formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotStarted => formatter.write_str(AUDIO_CAPTURE_ERR_NOT_STARTED),
            Self::Disconnected => formatter.write_str(AUDIO_CAPTURE_ERR_DISCONNECTED),
            Self::DeviceError(msg) => write!(formatter, "audio capture device error: {msg}"),
        }
    }
}

/// Standard error trait marker for `AudioCaptureError`.
impl Error for AudioCaptureError {}

/// Validation and sizing helpers for `AudioInputConfig`.
impl AudioInputConfig {
    /// Returns a clamped copy of this configuration with valid sample rate, channel count, and frame duration.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Capture configuration reference.
    ///
    /// # Returns
    ///
    /// - `Self` - Sanitized configuration safe for all platform audio engines.
    #[must_use]
    pub const fn sanitized(&self) -> Self {
        let Self {
            sample_rate_hz,
            channels,
            frame_ms,
            prefer_voice_processing,
        } = *self;
        let rate: u32 = if sample_rate_hz < AUDIO_MIN_SAMPLE_RATE_HZ {
            AUDIO_MIN_SAMPLE_RATE_HZ
        } else if sample_rate_hz > AUDIO_MAX_SAMPLE_RATE_HZ {
            AUDIO_MAX_SAMPLE_RATE_HZ
        } else {
            sample_rate_hz
        };
        let ch: u16 = if channels < 1 {
            1
        } else if channels > AUDIO_MAX_CHANNELS {
            AUDIO_MAX_CHANNELS
        } else {
            channels
        };
        let fms: u32 = if frame_ms < AUDIO_MIN_FRAME_MS {
            AUDIO_MIN_FRAME_MS
        } else if frame_ms > AUDIO_MAX_FRAME_MS {
            AUDIO_MAX_FRAME_MS
        } else {
            frame_ms
        };
        Self {
            sample_rate_hz: rate,
            channels: ch,
            frame_ms: fms,
            prefer_voice_processing,
        }
    }

    /// Computes the expected interleaved sample count per capture frame after sanitization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Capture configuration reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of `i16` samples in one capture frame.
    #[must_use]
    pub const fn expected_frame_samples(&self) -> usize {
        let clean: Self = self.sanitized();
        let frames_per_chunk: usize =
            ((clean.sample_rate_hz as usize) * (clean.frame_ms as usize)) / 1_000;
        frames_per_chunk * (clean.channels as usize)
    }
}

/// Classification and wire-identifier helpers for `AudioRouteKind`.
impl AudioRouteKind {
    /// Returns `true` when this route targets an external headset or USB audio interface (`Bluetooth`, `WiredHeadset`, or `UsbAudio`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Audio route reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for external headset/USB routes.
    #[must_use]
    pub const fn is_external_headset(&self) -> bool {
        matches!(*self, Self::Bluetooth | Self::WiredHeadset | Self::UsbAudio)
    }

    /// Returns the canonical lowercase wire identifier for this audio route.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Audio route reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Canonical lowercase route name.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match *self {
            Self::SystemDefault => AUDIO_ROUTE_NAME_SYSTEM_DEFAULT,
            Self::BuiltInSpeaker => AUDIO_ROUTE_NAME_SPEAKER,
            Self::Earpiece => AUDIO_ROUTE_NAME_EARPIECE,
            Self::Bluetooth => AUDIO_ROUTE_NAME_BLUETOOTH,
            Self::WiredHeadset => AUDIO_ROUTE_NAME_WIRED_HEADSET,
            Self::UsbAudio => AUDIO_ROUTE_NAME_USB_AUDIO,
        }
    }

    /// Parses a canonical audio route identifier or common alias (case-insensitive).
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate audio route name.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Matching `AudioRouteKind`, if recognized.
    #[must_use]
    pub fn from_str_id(name: &str) -> Option<Self> {
        let lower: String = name.trim().to_ascii_lowercase();
        match lower.as_str() {
            AUDIO_ROUTE_NAME_SYSTEM_DEFAULT | AUDIO_ROUTE_ALIAS_DEFAULT => {
                Some(Self::SystemDefault)
            }
            AUDIO_ROUTE_NAME_SPEAKER | AUDIO_ROUTE_ALIAS_SPEAKER => Some(Self::BuiltInSpeaker),
            AUDIO_ROUTE_NAME_EARPIECE => Some(Self::Earpiece),
            AUDIO_ROUTE_NAME_BLUETOOTH | AUDIO_ROUTE_ALIAS_BT => Some(Self::Bluetooth),
            AUDIO_ROUTE_NAME_WIRED_HEADSET | AUDIO_ROUTE_ALIAS_WIRED => Some(Self::WiredHeadset),
            AUDIO_ROUTE_NAME_USB_AUDIO | AUDIO_ROUTE_ALIAS_USB => Some(Self::UsbAudio),
            _ => None,
        }
    }
}

/// Unified cross-platform audio routing and microphone capture operations on `PlatformAudioBridge`.
impl PlatformAudioBridge {
    /// Returns the process-wide synchronized `PlatformAudioBridgeState` lock.
    ///
    /// # Returns
    ///
    /// - `&'static RwLock<PlatformAudioBridgeState>` - Global audio bridge lock.
    fn state() -> &'static RwLock<PlatformAudioBridgeState> {
        PLATFORM_AUDIO_BRIDGE_STATE.get_or_init(|| RwLock::new(PlatformAudioBridgeState::default()))
    }

    /// Registers native or browser audio output route hooks without clobbering an already-installed `query_hook` when `None` is passed.
    ///
    /// # Arguments
    ///
    /// - `Option<AudioRouteQueryHook>` - Optional live OS route query callback (`None` preserves existing query hook).
    /// - `Option<AudioRouteSetHook>` - Optional live OS route switch callback (`None` preserves existing set hook).
    pub fn register_route_hooks(
        query_hook: Option<AudioRouteQueryHook>,
        set_hook: Option<AudioRouteSetHook>,
    ) {
        if let Some(mut guard) = safe_rwlock_write(Self::state()) {
            if let Some(q) = query_hook {
                guard.route_query_hook = Some(q);
            }
            if let Some(s) = set_hook {
                guard.route_set_hook = Some(s);
            }
        }
    }

    /// Registers native or browser microphone PCM capture hooks.
    ///
    /// # Arguments
    ///
    /// - `Option<AudioCaptureStartHook>` - Optional capture start callback.
    /// - `Option<AudioCaptureReadHook>` - Optional PCM frame read callback.
    /// - `Option<AudioCaptureStopHook>` - Optional capture stop callback.
    pub fn register_capture_hooks(
        start_hook: Option<AudioCaptureStartHook>,
        read_hook: Option<AudioCaptureReadHook>,
        stop_hook: Option<AudioCaptureStopHook>,
    ) {
        if let Some(mut guard) = safe_rwlock_write(Self::state()) {
            if let Some(start) = start_hook {
                guard.capture_start_hook = Some(start);
            }
            if let Some(read) = read_hook {
                guard.capture_read_hook = Some(read);
            }
            if let Some(stop) = stop_hook {
                guard.capture_stop_hook = Some(stop);
            }
        }
    }

    /// Clears all registered platform audio hooks, stops any fallback capture state, and restores `AudioRouteKind::SystemDefault`.
    pub fn clear_hooks() {
        if let Some(mut guard) = safe_rwlock_write(Self::state()) {
            guard.route = AudioRouteKind::SystemDefault;
            guard.capturing = false;
            guard.active_config = None;
            guard.route_query_hook = None;
            guard.route_set_hook = None;
            guard.capture_start_hook = None;
            guard.capture_read_hook = None;
            guard.capture_stop_hook = None;
            guard.fallback_queue.clear();
            guard.fallback_loopback_enabled = false;
            guard.pending_capture_error = None;
        }
    }

    /// Explicitly enables or disables the synthetic in-memory loopback fallback queue when no real OS capture hook is registered.
    ///
    /// # Arguments
    ///
    /// - `bool` - `true` to permit `audio_capture_start` to succeed using the synthetic loopback queue without OS hooks; `false` (default) to fail honestly when unhooked.
    pub fn audio_capture_enable_fallback_loopback(enabled: bool) {
        if let Some(mut guard) = safe_rwlock_write(Self::state()) {
            guard.fallback_loopback_enabled = enabled;
        }
    }

    /// Records an OS audio capture error (`Disconnected` or `DeviceError`) to be delivered by the next `audio_capture_read_pcm` call.
    ///
    /// # Arguments
    ///
    /// - `AudioCaptureError` - Capture stream disconnect or device fault reported by the host backend.
    pub fn audio_capture_report_error(err: AudioCaptureError) {
        if let Some(mut guard) = safe_rwlock_write(Self::state()) {
            if matches!(err, AudioCaptureError::Disconnected) {
                guard.capturing = false;
                guard.active_config = None;
            }
            guard.pending_capture_error = Some(err);
        }
    }

    /// Queries the currently active system audio output route across all targets.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Active hardware or OS-selected audio output route.
    #[must_use]
    pub fn audio_route_current() -> AudioRouteKind {
        let (hook_opt, stored): (Option<AudioRouteQueryHook>, AudioRouteKind) =
            if let Some(guard) = safe_rwlock_read(Self::state()) {
                (guard.route_query_hook.clone(), guard.route)
            } else {
                (None, AudioRouteKind::SystemDefault)
            };
        if let Some(hook) = hook_opt {
            hook()
        } else {
            stored
        }
    }

    /// Returns `true` when the active audio route honors an external headset or USB audio device (or OS default).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Bluetooth, WiredHeadset, UsbAudio, or SystemDefault is active.
    #[must_use]
    pub fn audio_route_respects_external_headset() -> bool {
        let active: AudioRouteKind = Self::audio_route_current();
        active.is_external_headset() || active == AudioRouteKind::SystemDefault
    }

    /// Requests switching the active system audio output route while respecting connected Bluetooth/wired/USB headsets by default.
    ///
    /// # Arguments
    ///
    /// - `AudioRouteKind` - Requested target audio output route.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Resulting active audio output route after enforcing external-headset priority.
    pub fn audio_route_set(requested: AudioRouteKind) -> AudioRouteKind {
        Self::audio_route_set_internal(requested, false)
    }

    /// Explicitly switches the active system audio output route, allowing caller-initiated override of an active external headset (e.g. user tapping Speaker).
    ///
    /// # Arguments
    ///
    /// - `AudioRouteKind` - Requested target audio output route.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Resulting active audio output route.
    pub fn audio_route_set_force(requested: AudioRouteKind) -> AudioRouteKind {
        Self::audio_route_set_internal(requested, true)
    }

    /// Shared implementation applying audio route switches with optional external-headset protection.
    ///
    /// # Arguments
    ///
    /// - `AudioRouteKind` - Requested target audio output route.
    /// - `bool` - When `false`, refuses to hijack an active external headset to built-in speaker or earpiece.
    ///
    /// # Returns
    ///
    /// - `AudioRouteKind` - Resulting active audio output route.
    fn audio_route_set_internal(requested: AudioRouteKind, force_override: bool) -> AudioRouteKind {
        let current: AudioRouteKind = Self::audio_route_current();
        let target: AudioRouteKind =
            if !force_override && current.is_external_headset() && !requested.is_external_headset()
            {
                current
            } else {
                requested
            };
        let set_hook_opt: Option<AudioRouteSetHook> = safe_rwlock_read(Self::state()).and_then(
            |guard: RwLockReadGuard<'_, PlatformAudioBridgeState>| guard.route_set_hook.clone(),
        );
        let accepted: bool = if let Some(hook) = set_hook_opt {
            hook(target)
        } else {
            true
        };
        if accepted && let Some(mut guard) = safe_rwlock_write(Self::state()) {
            guard.route = target;
        }
        Self::audio_route_current()
    }

    /// Starts a cross-platform microphone PCM capture session with `config`.
    ///
    /// # Arguments
    ///
    /// - `AudioInputConfig` - Desired sample rate, channels, frame duration, and voice processing settings.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when capture started cleanly.
    pub fn audio_capture_start(config: AudioInputConfig) -> bool {
        let clean: AudioInputConfig = config.sanitized();
        let (start_hook_opt, loopback_enabled): (Option<AudioCaptureStartHook>, bool) =
            safe_rwlock_read(Self::state())
                .map(|guard: RwLockReadGuard<'_, PlatformAudioBridgeState>| {
                    (
                        guard.capture_start_hook.clone(),
                        guard.fallback_loopback_enabled,
                    )
                })
                .unwrap_or((None, false));
        let started: bool = if let Some(hook) = start_hook_opt {
            hook(&clean)
        } else {
            loopback_enabled
        };
        if started && let Some(mut guard) = safe_rwlock_write(Self::state()) {
            guard.capturing = true;
            guard.active_config = Some(clean);
            guard.pending_capture_error = None;
        }
        started
    }

    /// Returns `true` while a microphone PCM capture session is active.
    ///
    /// # Returns
    ///
    /// - `bool` - Active microphone capture state.
    #[must_use]
    pub fn audio_capture_is_active() -> bool {
        safe_rwlock_read(Self::state())
            .is_some_and(|guard: RwLockReadGuard<'_, PlatformAudioBridgeState>| guard.capturing)
    }

    /// Returns the active sanitized `AudioInputConfig` when capture is running.
    ///
    /// # Returns
    ///
    /// - `Option<AudioInputConfig>` - Active capture configuration, or `None` when stopped.
    #[must_use]
    pub fn audio_capture_config() -> Option<AudioInputConfig> {
        safe_rwlock_read(Self::state())
            .and_then(|guard: RwLockReadGuard<'_, PlatformAudioBridgeState>| guard.active_config)
    }

    /// Pushes a synthetic or host-mirrored PCM frame into the bounded fallback capture queue.
    ///
    /// # Arguments
    ///
    /// - `AudioCaptureFrame` - PCM audio frame to enqueue for subsequent `audio_capture_read_pcm` reads.
    pub fn audio_capture_push_fallback_frame(frame: AudioCaptureFrame) {
        if let Some(mut guard) = safe_rwlock_write(Self::state()) {
            if guard.fallback_queue.len() >= AUDIO_FALLBACK_QUEUE_CAP {
                let _: Option<AudioCaptureFrame> = guard.fallback_queue.pop_front();
            }
            guard.fallback_queue.push_back(frame);
        }
    }

    /// Reads the next captured linear PCM frame (up to `max_samples`) from the active microphone session.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum number of `i16` samples requested (`0` uses the active frame size).
    ///
    /// # Returns
    ///
    /// - `Result<Option<AudioCaptureFrame>, AudioCaptureError>` - `Ok(Some(frame))` when PCM samples are ready, `Ok(None)` when active with no frame queued yet, or `Err(AudioCaptureError)` on unstarted/disconnected/device failure.
    pub fn audio_capture_read_pcm(
        max_samples: usize,
    ) -> Result<Option<AudioCaptureFrame>, AudioCaptureError> {
        let pending_err: Option<AudioCaptureError> = safe_rwlock_write(Self::state()).and_then(
            |mut guard: RwLockWriteGuard<'_, PlatformAudioBridgeState>| {
                guard.pending_capture_error.take()
            },
        );
        if let Some(err) = pending_err {
            return Err(err);
        }
        let (is_active, cap_limit, read_hook_opt): (bool, usize, Option<AudioCaptureReadHook>) = {
            let Some(guard) = safe_rwlock_read(Self::state()) else {
                return Err(AudioCaptureError::NotStarted);
            };
            let fallback_limit: usize = guard
                .active_config
                .map_or(320, |cfg: AudioInputConfig| cfg.expected_frame_samples());
            let limit: usize = if max_samples == 0 {
                fallback_limit
            } else {
                max_samples
            };
            (guard.capturing, limit, guard.capture_read_hook.clone())
        };
        if !is_active {
            return Err(AudioCaptureError::NotStarted);
        }
        if let Some(hook) = read_hook_opt {
            return Ok(hook(cap_limit));
        }
        let Some(mut guard) = safe_rwlock_write(Self::state()) else {
            return Err(AudioCaptureError::NotStarted);
        };
        let Some(mut frame) = guard.fallback_queue.pop_front() else {
            return Ok(None);
        };
        if frame.samples_i16.len() > cap_limit {
            frame.samples_i16.truncate(cap_limit);
        }
        Ok(Some(frame))
    }

    /// Stops the active cross-platform microphone PCM capture session and clears buffered fallback frames.
    pub fn audio_capture_stop() {
        let stop_hook_opt: Option<AudioCaptureStopHook> =
            if let Some(mut guard) = safe_rwlock_write(Self::state()) {
                guard.capturing = false;
                guard.active_config = None;
                guard.fallback_queue.clear();
                guard.pending_capture_error = None;
                guard.capture_stop_hook.clone()
            } else {
                None
            };
        if let Some(hook) = stop_hook_opt {
            hook();
        }
    }
}
