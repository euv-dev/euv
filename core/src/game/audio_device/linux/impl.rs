use super::*;

/// Inherent implementation of [`NativePcmSink`].
impl NativePcmSink {
    /// Opens the default ALSA playback device at the requested stereo sample rate.
    ///
    /// # Arguments
    ///
    /// - `u32` - Requested PCM sample rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Nonblocking PCM sink or the native error code.
    pub(crate) fn open(rate: u32) -> Result<Self, AudioOutputError> {
        if !(ALSA_MIN_RATE_HZ..=ALSA_MAX_RATE_HZ).contains(&rate) {
            return Err(AudioOutputError::InitializationFailed(ALSA_EINVAL));
        }
        let Ok(library_name) = CString::new(ALSA_LIBRARY) else {
            return Err(AudioOutputError::DriverUnavailable);
        };
        let library: *mut c_void =
            unsafe { dlopen(library_name.as_ptr().cast::<c_char>(), ALSA_RTLD_NOW) };
        if library.is_null() {
            return Err(AudioOutputError::DriverUnavailable);
        }
        let api: AlsaPcmApi = match AlsaPcmApi::load(library) {
            Ok(loaded) => loaded,
            Err(error) => {
                unsafe { dlclose(library) };
                return Err(error);
            }
        };
        Self::open_with_api(api, rate)
    }

    /// Opens and configures an ALSA playback stream using a resolved [`AlsaPcmApi`] function table.
    ///
    /// # Arguments
    ///
    /// - `AlsaPcmApi` - Resolved ALSA C-ABI function table owning `library`.
    /// - `u32` - Requested PCM sample rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Configured nonblocking PCM sink or the native error code.
    pub(crate) fn open_with_api(api: AlsaPcmApi, rate: u32) -> Result<Self, AudioOutputError> {
        let Ok(device) = CString::new(ALSA_PCM_DEFAULT) else {
            api.close_library_handle();
            return Err(AudioOutputError::DriverUnavailable);
        };
        let mut pcm: *mut c_void = null_mut();
        let status: i32 = unsafe {
            (api.get_open())(
                &mut pcm,
                device.as_ptr().cast::<c_char>(),
                ALSA_PCM_STREAM_PLAYBACK,
                ALSA_NONBLOCK,
            )
        };
        if status < 0 || pcm.is_null() {
            api.close_library_handle();
            return Err(AudioOutputError::InitializationFailed(if status < 0 {
                status
            } else {
                ALSA_EIO
            }));
        }
        let status: i32 = unsafe {
            (api.get_set_params())(
                pcm,
                ALSA_PCM_FORMAT_S16_LE,
                ALSA_PCM_ACCESS_RW_INTERLEAVED,
                ALSA_PCM_CHANNELS,
                rate,
                ALSA_SOFT_RESAMPLE,
                ALSA_LATENCY_US,
            )
        };
        if status < 0 {
            unsafe {
                (api.get_close())(pcm);
            }
            api.close_library_handle();
            return Err(AudioOutputError::InitializationFailed(status));
        }
        let status: i32 = unsafe { (api.get_nonblock())(pcm, ALSA_NONBLOCK) };
        if status < 0 {
            unsafe {
                (api.get_close())(pcm);
            }
            api.close_library_handle();
            return Err(AudioOutputError::InitializationFailed(status));
        }
        let pcm_bytes: Vec<u8> = vec![0; ALSA_MAX_CHUNK_FRAMES * ALSA_BYTES_PER_FRAME];
        Ok(Self {
            api,
            pcm,
            pcm_bytes,
        })
    }
}

/// Inherent implementation of [`AlsaPcmApi`].
impl AlsaPcmApi {
    /// Resolves every required ALSA symbol from an open library handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Handle returned by `dlopen`.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Complete function table or driver unavailable.
    pub(crate) fn load(library: *mut c_void) -> Result<Self, AudioOutputError> {
        let open_symbol: *mut c_void = resolve_symbol(library, ALSA_SYM_OPEN);
        let set_params_symbol: *mut c_void = resolve_symbol(library, ALSA_SYM_SET_PARAMS);
        let nonblock_symbol: *mut c_void = resolve_symbol(library, ALSA_SYM_NONBLOCK);
        let writei_symbol: *mut c_void = resolve_symbol(library, ALSA_SYM_WRITEI);
        let drop_symbol: *mut c_void = resolve_symbol(library, ALSA_SYM_DROP);
        let close_symbol: *mut c_void = resolve_symbol(library, ALSA_SYM_CLOSE);
        if [
            open_symbol,
            set_params_symbol,
            nonblock_symbol,
            writei_symbol,
            drop_symbol,
            close_symbol,
        ]
        .contains(&null_mut())
        {
            return Err(AudioOutputError::DriverUnavailable);
        }
        Ok(Self {
            library,
            open: unsafe { transmute::<*mut c_void, SndPcmOpen>(open_symbol) },
            set_params: unsafe { transmute::<*mut c_void, SndPcmSetParams>(set_params_symbol) },
            nonblock: unsafe { transmute::<*mut c_void, SndPcmNonblock>(nonblock_symbol) },
            writei: unsafe { transmute::<*mut c_void, SndPcmWritei>(writei_symbol) },
            drop_pcm: unsafe { transmute::<*mut c_void, SndPcmSimple>(drop_symbol) },
            close: unsafe { transmute::<*mut c_void, SndPcmSimple>(close_symbol) },
            close_library: dlclose,
        })
    }

    /// Releases the dynamically loaded ALSA library handle.
    pub(crate) fn close_library_handle(&self) {
        if !self.get_library().is_null() {
            unsafe { (self.get_close_library())(self.get_library()) };
        }
    }
}

/// Inherent implementation of [`NativePcmSink`].
impl NativePcmSink {
    /// Writes interleaved stereo PCM without waiting for device capacity.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Interleaved left/right samples; an unmatched trailing sample is ignored.
    ///
    /// # Returns
    ///
    /// - `Result<usize, AudioOutputError>` - Accepted stereo frames, zero when ALSA is full, or a native error.
    pub(crate) fn write(&mut self, samples: &[f32]) -> Result<usize, AudioOutputError> {
        let api: AlsaPcmApi = *self.get_api();
        let pcm: *mut c_void = self.get_pcm();
        let pcm_bytes: &mut [u8] = self.get_mut_pcm_bytes();
        let frames: usize = (samples.len() / 2).min(pcm_bytes.len() / ALSA_BYTES_PER_FRAME);
        if frames == 0 {
            return Ok(0);
        }
        for (frame, bytes) in pcm_bytes[..frames * ALSA_BYTES_PER_FRAME]
            .as_chunks_mut::<ALSA_BYTES_PER_FRAME>()
            .0
            .iter_mut()
            .enumerate()
        {
            let left: i16 = sanitize_sample(samples[frame * 2]);
            let right: i16 = sanitize_sample(samples[frame * 2 + 1]);
            bytes[..ALSA_PCM_BYTES_PER_SAMPLE].copy_from_slice(&left.to_le_bytes());
            bytes[ALSA_PCM_BYTES_PER_SAMPLE..].copy_from_slice(&right.to_le_bytes());
        }
        let written: isize =
            unsafe { (api.get_writei())(pcm, pcm_bytes.as_ptr().cast::<c_void>(), frames) };
        if written == ALSA_EAGAIN as isize {
            return Ok(0);
        }
        if written < 0 {
            return Err(AudioOutputError::StartFailed(written as i32));
        }
        if written > frames as isize {
            return Err(AudioOutputError::StartFailed(ALSA_EIO));
        }
        Ok(written as usize)
    }
}

/// Implements [`Drop`] for [`NativePcmSink`].
impl Drop for NativePcmSink {
    /// Flushes, closes, and releases ALSA resources without waiting or panicking.
    ///
    /// # Returns
    ///
    /// - `()` - Returns after best-effort native cleanup.
    fn drop(&mut self) {
        let pcm: *mut c_void = self.get_pcm();
        if !pcm.is_null() {
            let api: AlsaPcmApi = *self.get_api();
            unsafe {
                (api.get_drop_pcm())(pcm);
                (api.get_close())(pcm);
            }
            self.set_pcm(null_mut());
        }
        self.get_api().close_library_handle();
    }
}
