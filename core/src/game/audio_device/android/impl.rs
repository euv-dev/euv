use super::*;

/// Inherent implementation of [`AaudioApi`].
impl AaudioApi {
    /// Dynamically loads `libaaudio.so` and resolves required API 26+ and optional API 28+ symbols.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Loaded function table or `DriverUnavailable` on Android < 8.0.
    pub(crate) fn load() -> Result<Self, AudioOutputError> {
        let Ok(lib_name) = CString::new(AAUDIO_LIBRARY) else {
            return Err(AudioOutputError::DriverUnavailable);
        };
        // SAFETY: `lib_name` is a valid null-terminated library soname.
        let library: *mut c_void =
            unsafe { dlopen(lib_name.as_ptr().cast::<c_char>(), AAUDIO_RTLD_NOW) };
        if library.is_null() {
            return Err(AudioOutputError::DriverUnavailable);
        }
        let create_builder: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_CREATE_BUILDER);
        let delete_builder: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_DELETE_BUILDER);
        let open_stream: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_OPEN_STREAM);
        let set_sample_rate: *mut c_void =
            resolve_aaudio_symbol(library, AAUDIO_SYM_SET_SAMPLE_RATE);
        let set_channel_count: *mut c_void =
            resolve_aaudio_symbol(library, AAUDIO_SYM_SET_CHANNEL_COUNT);
        let set_usage: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_SET_USAGE);
        let set_content_type: *mut c_void =
            resolve_aaudio_symbol(library, AAUDIO_SYM_SET_CONTENT_TYPE);
        let set_performance_mode: *mut c_void =
            resolve_aaudio_symbol(library, AAUDIO_SYM_SET_PERFORMANCE_MODE);
        let set_format: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_SET_FORMAT);
        let request_start: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_REQUEST_START);
        let request_stop: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_REQUEST_STOP);
        let close_stream: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_CLOSE);
        let write_stream: *mut c_void = resolve_aaudio_symbol(library, AAUDIO_SYM_WRITE);
        let get_frames_per_burst: *mut c_void =
            resolve_aaudio_symbol(library, AAUDIO_SYM_GET_FRAMES_PER_BURST);
        let set_buffer_size: *mut c_void =
            resolve_aaudio_symbol(library, AAUDIO_SYM_SET_BUFFER_SIZE);
        if [
            create_builder,
            delete_builder,
            open_stream,
            set_sample_rate,
            set_channel_count,
            set_performance_mode,
            set_format,
            request_start,
            request_stop,
            close_stream,
            write_stream,
            get_frames_per_burst,
            set_buffer_size,
        ]
        .contains(&null_mut())
        {
            // SAFETY: Releases the opened `libaaudio.so` handle on incomplete symbol resolution.
            unsafe {
                let _: i32 = dlclose(library);
            }
            return Err(AudioOutputError::DriverUnavailable);
        }
        // SAFETY: Every resolved non-null pointer matches the documented Android NDK AAudio C ABI.
        unsafe {
            Ok(Self {
                library,
                create_builder: transmute::<*mut c_void, AaudioCreateBuilderFn>(create_builder),
                delete_builder: transmute::<*mut c_void, AaudioHandleResultFn>(delete_builder),
                open_stream: transmute::<*mut c_void, AaudioOpenStreamFn>(open_stream),
                set_sample_rate: transmute::<*mut c_void, AaudioBuilderSetIntFn>(set_sample_rate),
                set_channel_count: transmute::<*mut c_void, AaudioBuilderSetIntFn>(
                    set_channel_count,
                ),
                set_usage: if set_usage.is_null() {
                    None
                } else {
                    Some(transmute::<*mut c_void, AaudioBuilderSetIntFn>(set_usage))
                },
                set_content_type: if set_content_type.is_null() {
                    None
                } else {
                    Some(transmute::<*mut c_void, AaudioBuilderSetIntFn>(
                        set_content_type,
                    ))
                },
                set_performance_mode: transmute::<*mut c_void, AaudioBuilderSetIntFn>(
                    set_performance_mode,
                ),
                set_format: transmute::<*mut c_void, AaudioBuilderSetIntFn>(set_format),
                request_start: transmute::<*mut c_void, AaudioHandleResultFn>(request_start),
                request_stop: transmute::<*mut c_void, AaudioHandleResultFn>(request_stop),
                close_stream: transmute::<*mut c_void, AaudioHandleResultFn>(close_stream),
                write_stream: transmute::<*mut c_void, AaudioStreamWriteFn>(write_stream),
                get_frames_per_burst: transmute::<*mut c_void, AaudioHandleResultFn>(
                    get_frames_per_burst,
                ),
                set_buffer_size: transmute::<*mut c_void, AaudioStreamSetIntFn>(set_buffer_size),
                close_library: dlclose,
            })
        }
    }

    /// Releases the dynamically loaded `libaaudio.so` handle.
    pub(crate) fn close_library_handle(&self) {
        if !self.get_library().is_null() {
            // SAFETY: Releases the library handle opened in `AaudioApi::load`.
            unsafe {
                let _: i32 = (self.get_close_library())(self.get_library());
            }
        }
    }
}

/// Inherent implementation of [`NativePcmSink`].
impl NativePcmSink {
    /// Opens Android's default shared output device; no audio input permission is needed.
    ///
    /// # Arguments
    ///
    /// - `u32` - Sanitized sample rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Started stream or the native status code.
    pub(crate) fn open(rate: u32) -> Result<Self, AudioOutputError> {
        let api: AaudioApi = AaudioApi::load()?;
        let mut builder: *mut c_void = null_mut();
        // SAFETY: AAudio fills a pointer-sized out parameter for this worker only.
        let status: i32 = unsafe { (api.get_create_builder())(&mut builder) };
        if status != 0 || builder.is_null() {
            api.close_library_handle();
            return Err(AudioOutputError::InitializationFailed(status));
        }
        let mut stream: *mut c_void = null_mut();
        // SAFETY: The builder is valid until delete, including the open failure path.
        let opened: i32 = unsafe {
            (api.get_set_sample_rate())(builder, rate as i32);
            (api.get_set_channel_count())(builder, i32::from(DEFAULT_AUDIO_CHANNELS));
            (api.get_set_format())(builder, PCM_FLOAT);
            if let Some(set_usage) = api.get_set_usage() {
                set_usage(builder, USAGE_GAME);
            }
            if let Some(set_content_type) = api.get_set_content_type() {
                set_content_type(builder, CONTENT_EFFECTS);
            }
            (api.get_set_performance_mode())(builder, LOW_LATENCY);
            let result: i32 = (api.get_open_stream())(builder, &mut stream);
            let _: i32 = (api.get_delete_builder())(builder);
            result
        };
        if opened != 0 {
            api.close_library_handle();
            return Err(AudioOutputError::InitializationFailed(opened));
        }
        let Some(stream_nn) = NonNull::new(stream) else {
            api.close_library_handle();
            return Err(AudioOutputError::DriverUnavailable);
        };
        let sink: Self = Self {
            api,
            stream: stream_nn,
        };
        // SAFETY: The stream belongs to the sink; Drop also covers startup failure.
        let started: i32 = unsafe {
            let burst: i32 = (api.get_get_frames_per_burst())(stream);
            if burst > 0 {
                let _: i32 = (api.get_set_buffer_size())(stream, burst.saturating_mul(3));
            }
            (api.get_request_start())(stream)
        };
        if started != 0 {
            return Err(AudioOutputError::StartFailed(started));
        }
        Ok(sink)
    }

    /// Queues as many complete stereo frames as fit without blocking.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Left and right samples in interleaved order.
    ///
    /// # Returns
    ///
    /// - `Result<usize, AudioOutputError>` - Accepted frame count or a device failure.
    pub(crate) fn write(&mut self, samples: &[f32]) -> Result<usize, AudioOutputError> {
        let frames: i32 = (samples.len() / 2).min(i32::MAX as usize) as i32;
        if frames == 0 {
            return Ok(0);
        }
        let api: AaudioApi = self.get_api();
        // SAFETY: The stream was opened for stereo float PCM; AAudio copies synchronously.
        let accepted: i32 = unsafe {
            (api.get_write_stream())(
                self.get_stream().as_ptr(),
                samples.as_ptr().cast(),
                frames,
                0,
            )
        };
        aaudio_write_result(accepted)
    }
}

/// Implements [`Drop`] for [`NativePcmSink`].
impl Drop for NativePcmSink {
    /// Closes the native output after all synchronous writes return.
    fn drop(&mut self) {
        let api: AaudioApi = self.get_api();
        // SAFETY: This worker is the sole owner. There are no callbacks or outstanding writes.
        unsafe {
            let _: i32 = (api.get_request_stop())(self.get_stream().as_ptr());
            let _: i32 = (api.get_close_stream())(self.get_stream().as_ptr());
        }
        api.close_library_handle();
    }
}
