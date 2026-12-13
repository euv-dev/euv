use super::*;

#[cfg_attr(windows, link(name = "winmm"))]
unsafe extern "system" {
    /// Opens a WaveOut device with an explicit callback mode.
    ///
    /// # Arguments
    ///
    /// - `*mut *mut c_void` - Receives the opened device handle.
    /// - `u32` - WaveOut device identifier or `WAVE_MAPPER`.
    /// - `*const WaveFormatEx` - PCM waveform format.
    /// - `usize` - Callback instance or zero for `CALLBACK_NULL`.
    /// - `usize` - Driver instance or zero.
    /// - `u32` - WaveOut open flags.
    ///
    /// # Returns
    ///
    /// - `u32` - Zero on success or a Win32 multimedia error code.
    pub(crate) fn waveOutOpen(
        handle: *mut *mut c_void,
        device: u32,
        format: *const WaveFormatEx,
        callback: usize,
        instance: usize,
        flags: u32,
    ) -> u32;
    /// Prepares a PCM header for submission to WaveOut.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Opened WaveOut device handle.
    /// - `*mut WaveHeader` - Header with stable data and header addresses.
    /// - `u32` - Header structure size in bytes.
    ///
    /// # Returns
    ///
    /// - `u32` - Zero on success or a Win32 multimedia error code.
    pub(crate) fn waveOutPrepareHeader(
        handle: *mut c_void,
        header: *mut WaveHeader,
        size: u32,
    ) -> u32;
    /// Queues a prepared PCM header for playback.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Opened WaveOut device handle.
    /// - `*mut WaveHeader` - Prepared header to submit.
    /// - `u32` - Header structure size in bytes.
    ///
    /// # Returns
    ///
    /// - `u32` - Zero on success or a Win32 multimedia error code.
    pub(crate) fn waveOutWrite(handle: *mut c_void, header: *mut WaveHeader, size: u32) -> u32;
    /// Releases a prepared header after playback completes.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Opened WaveOut device handle.
    /// - `*mut WaveHeader` - Prepared header to release.
    /// - `u32` - Header structure size in bytes.
    ///
    /// # Returns
    ///
    /// - `u32` - Zero when released or a Win32 multimedia error code.
    pub(crate) fn waveOutUnprepareHeader(
        handle: *mut c_void,
        header: *mut WaveHeader,
        size: u32,
    ) -> u32;
    /// Stops playback and returns all queued headers.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Opened WaveOut device handle.
    ///
    /// # Returns
    ///
    /// - `u32` - Zero on success or a Win32 multimedia error code.
    pub(crate) fn waveOutReset(handle: *mut c_void) -> u32;
    /// Closes an opened WaveOut device.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Opened WaveOut device handle.
    ///
    /// # Returns
    ///
    /// - `u32` - Zero on success or a Win32 multimedia error code.
    pub(crate) fn waveOutClose(handle: *mut c_void) -> u32;
}
