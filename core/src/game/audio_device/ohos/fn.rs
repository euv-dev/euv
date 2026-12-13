use super::*;

#[link(name = "ohaudio")]
unsafe extern "C" {
    /// Creates an OHAudio stream builder.
    ///
    /// # Arguments
    ///
    /// - `*mut *mut OhAudioStreamBuilder` - Receives the created builder.
    /// - `OhAudioStreamType` - Renderer or capturer stream type.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_Create(
        builder: *mut *mut OhAudioStreamBuilder,
        stream_type: OhAudioStreamType,
    ) -> i32;
    /// Destroys an OHAudio stream builder.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Builder created by `OH_AudioStreamBuilder_Create`.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_Destroy(builder: *mut OhAudioStreamBuilder) -> i32;
    /// Sets the renderer sample rate.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Active stream builder.
    /// - `i32` - Sample rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_SetSamplingRate(
        builder: *mut OhAudioStreamBuilder,
        rate: i32,
    ) -> i32;
    /// Sets the renderer channel count.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Active stream builder.
    /// - `i32` - Channel count.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_SetChannelCount(
        builder: *mut OhAudioStreamBuilder,
        channel_count: i32,
    ) -> i32;
    /// Sets the renderer sample format.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Active stream builder.
    /// - `OhAudioSampleFormat` - PCM sample format.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_SetSampleFormat(
        builder: *mut OhAudioStreamBuilder,
        format: OhAudioSampleFormat,
    ) -> i32;
    /// Sets the renderer encoding type.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Active stream builder.
    /// - `OhAudioEncodingType` - PCM or compressed encoding.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_SetEncodingType(
        builder: *mut OhAudioStreamBuilder,
        encoding_type: OhAudioEncodingType,
    ) -> i32;
    /// Sets the renderer latency mode.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Active stream builder.
    /// - `OhAudioLatencyMode` - Normal or fast latency mode.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_SetLatencyMode(
        builder: *mut OhAudioStreamBuilder,
        latency_mode: OhAudioLatencyMode,
    ) -> i32;
    /// Sets the renderer usage.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Active stream builder.
    /// - `OhAudioStreamUsage` - Renderer usage such as game audio.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_SetRendererInfo(
        builder: *mut OhAudioStreamBuilder,
        usage: OhAudioStreamUsage,
    ) -> i32;
    /// Sets the requested callback frame size.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Active stream builder.
    /// - `i32` - Frames requested per callback.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_SetFrameSizeInCallback(
        builder: *mut OhAudioStreamBuilder,
        frame_size: i32,
    ) -> i32;
    /// Registers the renderer write-data callback.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Active stream builder.
    /// - `OhAudioWriteDataCallback` - Callback using the official C ABI.
    /// - `*mut c_void` - Callback context retained until renderer release.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_SetRendererWriteDataCallback(
        builder: *mut OhAudioStreamBuilder,
        callback: OhAudioWriteDataCallback,
        user_data: *mut c_void,
    ) -> i32;
    /// Creates the OHAudio renderer.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioStreamBuilder` - Configured stream builder.
    /// - `*mut *mut OhAudioRenderer` - Receives the created renderer.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioStreamBuilder_GenerateRenderer(
        builder: *mut OhAudioStreamBuilder,
        renderer: *mut *mut OhAudioRenderer,
    ) -> i32;
    /// Starts the OHAudio renderer.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioRenderer` - Renderer created by `OH_AudioStreamBuilder_GenerateRenderer`.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioRenderer_Start(renderer: *mut OhAudioRenderer) -> i32;
    /// Requests the official OHAudio stop operation for a running renderer.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioRenderer` - Running renderer created by `OH_AudioStreamBuilder_GenerateRenderer`.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioRenderer_Stop(renderer: *mut OhAudioRenderer) -> i32;
    /// Releases the OHAudio renderer after its callback loop exits.
    ///
    /// # Arguments
    ///
    /// - `*mut OhAudioRenderer` - Renderer created by `OH_AudioStreamBuilder_GenerateRenderer`.
    ///
    /// # Returns
    ///
    /// - `i32` - Official OHAudio status code.
    pub(crate) fn OH_AudioRenderer_Release(renderer: *mut OhAudioRenderer) -> i32;
}

/// Configures the official OHAudio builder for stereo S16 game playback.
///
/// # Arguments
///
/// - `*mut OhAudioStreamBuilder` - Builder created by `OH_AudioStreamBuilder_Create`.
/// - `u32` - Requested PCM sample rate in Hertz.
/// - `*mut OhAudioCallbackQueue` - Callback context retained by the renderer.
///
/// # Returns
///
/// - `Result<(), AudioOutputError>` - Success or the native initialization status.
pub(crate) fn configure_builder(
    builder: *mut OhAudioStreamBuilder,
    rate: u32,
    queue: *mut OhAudioCallbackQueue,
) -> Result<(), AudioOutputError> {
    let rate: i32 = rate as i32;
    let status: i32 = unsafe { OH_AudioStreamBuilder_SetSamplingRate(builder, rate) };
    check_initialization(status)?;
    let status: i32 = unsafe { OH_AudioStreamBuilder_SetChannelCount(builder, OHAUDIO_CHANNELS) };
    check_initialization(status)?;
    let status: i32 =
        unsafe { OH_AudioStreamBuilder_SetSampleFormat(builder, OhAudioSampleFormat::S16Le) };
    check_initialization(status)?;
    let status: i32 =
        unsafe { OH_AudioStreamBuilder_SetEncodingType(builder, OhAudioEncodingType::Raw) };
    check_initialization(status)?;
    let status: i32 =
        unsafe { OH_AudioStreamBuilder_SetLatencyMode(builder, OhAudioLatencyMode::Normal) };
    check_initialization(status)?;
    let status: i32 =
        unsafe { OH_AudioStreamBuilder_SetRendererInfo(builder, OhAudioStreamUsage::Game) };
    check_initialization(status)?;
    let status: i32 =
        unsafe { OH_AudioStreamBuilder_SetFrameSizeInCallback(builder, OHAUDIO_CALLBACK_FRAMES) };
    check_initialization(status)?;
    let status: i32 = unsafe {
        OH_AudioStreamBuilder_SetRendererWriteDataCallback(
            builder,
            ohos_write_data,
            queue.cast::<c_void>(),
        )
    };
    check_initialization(status)
}

/// Maps one OHAudio initialization status to the shared audio error type.
///
/// # Arguments
///
/// - `i32` - Native OHAudio status code.
///
/// # Returns
///
/// - `Result<(), AudioOutputError>` - Success or the native initialization status.
fn check_initialization(status: i32) -> Result<(), AudioOutputError> {
    if status == OHAUDIO_SUCCESS {
        Ok(())
    } else {
        Err(AudioOutputError::InitializationFailed(status))
    }
}

/// Converts one float sample to clamped signed 16-bit PCM.
///
/// # Arguments
///
/// - `f32` - Interleaved input sample.
///
/// # Returns
///
/// - `i16` - Sanitized PCM sample value.
pub(crate) fn sanitize_sample(sample: f32) -> i16 {
    if sample.is_nan() {
        return 0;
    }
    (sample.clamp(-1.0, 1.0) * OHAUDIO_PCM_FULL_SCALE).round() as i16
}

/// Copies queued OHAudio callback data and zero-fills a short packet remainder.
///
/// # Safety
///
/// `user_data` must be the live queue pointer registered with the renderer.
unsafe extern "C" fn ohos_write_data(
    _renderer: *mut OhAudioRenderer,
    user_data: *mut c_void,
    audio_data: *mut c_void,
    audio_data_size: i32,
) -> OhAudioDataCallbackResult {
    if user_data.is_null() {
        return OhAudioDataCallbackResult::Invalid;
    }
    let queue: &OhAudioCallbackQueue = unsafe { &*user_data.cast::<OhAudioCallbackQueue>() };
    unsafe { queue.fill_callback(audio_data, audio_data_size) }
}
