use super::*;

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
        let mut builder: *mut c_void = null_mut();
        // SAFETY: AAudio fills a pointer-sized out parameter for this worker only.
        let status: i32 = unsafe { AAudio_createStreamBuilder(&mut builder) };
        if status != 0 || builder.is_null() {
            return Err(AudioOutputError::InitializationFailed(status));
        }
        let mut stream: *mut c_void = null_mut();
        // SAFETY: The builder is valid until delete, including the open failure path.
        let opened: i32 = unsafe {
            AAudioStreamBuilder_setSampleRate(builder, rate as i32);
            AAudioStreamBuilder_setChannelCount(builder, i32::from(DEFAULT_AUDIO_CHANNELS));
            AAudioStreamBuilder_setFormat(builder, PCM_FLOAT);
            AAudioStreamBuilder_setUsage(builder, USAGE_GAME);
            AAudioStreamBuilder_setContentType(builder, CONTENT_EFFECTS);
            AAudioStreamBuilder_setPerformanceMode(builder, LOW_LATENCY);
            let result: i32 = AAudioStreamBuilder_openStream(builder, &mut stream);
            let _: i32 = AAudioStreamBuilder_delete(builder);
            result
        };
        if opened != 0 {
            return Err(AudioOutputError::InitializationFailed(opened));
        }
        let sink: Self = Self {
            stream: NonNull::new(stream).ok_or(AudioOutputError::DriverUnavailable)?,
        };
        // SAFETY: The stream belongs to the sink; Drop also covers startup failure.
        let started: i32 = unsafe {
            let burst: i32 = AAudioStream_getFramesPerBurst(stream);
            if burst > 0 {
                let _: i32 = AAudioStream_setBufferSizeInFrames(stream, burst.saturating_mul(3));
            }
            AAudioStream_requestStart(stream)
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
        // SAFETY: The stream was opened for stereo float PCM; AAudio copies synchronously.
        let accepted: i32 = unsafe {
            AAudioStream_write(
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
        // SAFETY: This worker is the sole owner. There are no callbacks or outstanding writes.
        unsafe {
            let _: i32 = AAudioStream_requestStop(self.get_stream().as_ptr());
            let _: i32 = AAudioStream_close(self.get_stream().as_ptr());
        }
    }
}
