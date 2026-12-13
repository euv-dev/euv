use super::*;

/// Converts a nonblocking AAudio write result to an accepted stereo frame count.
///
/// # Arguments
///
/// - `i32` - Frame count or a negative native status.
///
/// # Returns
///
/// - `Result<usize, AudioOutputError>` - Accepted frames or a stream failure.
pub(crate) fn aaudio_write_result(accepted: i32) -> Result<usize, AudioOutputError> {
    if accepted == AAUDIO_ERROR_WOULD_BLOCK {
        return Ok(0);
    }
    usize::try_from(accepted).map_err(|_| AudioOutputError::StartFailed(accepted))
}

#[cfg(target_os = "android")]
#[link(name = "aaudio")]
unsafe extern "C" {
    /// Allocates a stream builder.
    ///
    /// # Arguments
    ///
    /// - `*mut *mut c_void` - Native stream builder handle or result address.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudio_createStreamBuilder(builder: *mut *mut c_void) -> i32;

    /// Disposes the builder after attempting to open the stream.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native stream builder handle or result address.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudioStreamBuilder_delete(builder: *mut c_void) -> i32;

    /// Opens the configured output stream.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native stream builder handle or result address.
    /// - `*mut *mut c_void` - Native AAudio stream handle or result address.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudioStreamBuilder_openStream(
        builder: *mut c_void,
        stream: *mut *mut c_void,
    ) -> i32;

    /// Selects the mixer sample rate.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native stream builder handle or result address.
    /// - `i32` - Frames per second.
    pub(crate) fn AAudioStreamBuilder_setSampleRate(builder: *mut c_void, rate: i32);

    /// Requests stereo PCM.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native stream builder handle or result address.
    /// - `i32` - PCM channel count.
    pub(crate) fn AAudioStreamBuilder_setChannelCount(builder: *mut c_void, channels: i32);

    /// Selects media routing for games.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native stream builder handle or result address.
    /// - `i32` - Requested audio usage.
    pub(crate) fn AAudioStreamBuilder_setUsage(builder: *mut c_void, usage: i32);

    /// Labels sound effects for Android audio policy.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native stream builder handle or result address.
    /// - `i32` - Requested content classification.
    pub(crate) fn AAudioStreamBuilder_setContentType(builder: *mut c_void, content: i32);

    /// Suggests a low-latency shared stream.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native stream builder handle or result address.
    /// - `i32` - Performance preference.
    pub(crate) fn AAudioStreamBuilder_setPerformanceMode(builder: *mut c_void, mode: i32);

    /// Specifies the interleaved float sample representation.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native stream builder handle or result address.
    /// - `i32` - PCM format identifier.
    pub(crate) fn AAudioStreamBuilder_setFormat(builder: *mut c_void, format: i32);

    /// Starts the configured output stream.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native AAudio stream handle or result address.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudioStream_requestStart(stream: *mut c_void) -> i32;

    /// Stops playback before closing.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native AAudio stream handle or result address.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudioStream_requestStop(stream: *mut c_void) -> i32;

    /// Releases the owned output stream.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native AAudio stream handle or result address.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudioStream_close(stream: *mut c_void) -> i32;

    /// Queues stereo frames without retaining the source buffer.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native AAudio stream handle or result address.
    /// - `*const c_void` - Contiguous stereo PCM samples.
    /// - `i32` - Stereo frame count.
    /// - `i64` - Maximum wait in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudioStream_write(
        stream: *mut c_void,
        buffer: *const c_void,
        frames: i32,
        timeout_ns: i64,
    ) -> i32;

    /// Queries the underlying hardware burst size.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native AAudio stream handle or result address.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudioStream_getFramesPerBurst(stream: *mut c_void) -> i32;

    /// Requests a bounded latency in stereo frames.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Native AAudio stream handle or result address.
    /// - `i32` - Stereo frame count.
    ///
    /// # Returns
    ///
    /// - `i32` - Nonnegative status or frame count, or a negative AAudio error.
    pub(crate) fn AAudioStream_setBufferSizeInFrames(stream: *mut c_void, frames: i32) -> i32;
}
