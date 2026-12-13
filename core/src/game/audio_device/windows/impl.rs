use super::*;

/// Inherent implementation of [`NativePcmSink`].
impl NativePcmSink {
    /// Opens nonblocking stereo PCM output through the Windows multimedia API.
    ///
    /// # Arguments
    ///
    /// - `u32` - Requested sample rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Owning sink or the native error status.
    pub(crate) fn open(rate: u32) -> Result<Self, AudioOutputError> {
        if rate == 0 {
            return Err(AudioOutputError::InitializationFailed(0));
        }
        let buffers: Vec<WaveOutBuffer> = (0..BUFFER_CAPACITY)
            .map(|_| {
                let mut data: Box<[u8; BUFFER_BYTES]> = Box::new([0; BUFFER_BYTES]);
                let header: WaveHeader = WaveHeader {
                    data: data.as_mut_ptr().cast(),
                    buffer_length: 0,
                    bytes_recorded: 0,
                    user: 0,
                    flags: 0,
                    loops: 0,
                    next: null_mut(),
                    reserved: 0,
                };
                WaveOutBuffer {
                    data,
                    header: Box::new(UnsafeCell::new(header)),
                    prepared: false,
                }
            })
            .collect();
        let format: WaveFormatEx = WaveFormatEx {
            format_tag: WAVEFORMAT_PCM,
            channels: CHANNEL_COUNT as u16,
            samples_per_sec: rate,
            avg_bytes_per_sec: rate.saturating_mul(FRAME_BYTES as u32),
            block_align: FRAME_BYTES as u16,
            bits_per_sample: (SAMPLE_BYTES * 8) as u16,
            size: 0,
        };
        let mut handle: *mut c_void = null_mut();
        let status: u32 =
            unsafe { waveOutOpen(&mut handle, WAVE_MAPPER, &format, 0, 0, CALLBACK_NULL) };
        if status != 0 {
            return Err(AudioOutputError::InitializationFailed(status as i32));
        }
        Ok(Self { handle, buffers })
    }

    /// Submits interleaved stereo PCM without waiting for device capacity.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Interleaved left/right samples; an unmatched trailing sample is ignored.
    ///
    /// # Returns
    ///
    /// - `Result<usize, AudioOutputError>` - Accepted stereo frames, zero when full, or a native error.
    pub(crate) fn write(&mut self, samples: &[f32]) -> Result<usize, AudioOutputError> {
        let handle: *mut c_void = self.get_handle();
        self.reclaim_completed()?;
        let frames: usize = samples.len() / CHANNEL_COUNT;
        let count: usize = frames.min(MAX_WRITE_FRAMES);
        if count == 0 {
            return Ok(0);
        }
        let Some(buffer) = self
            .get_mut_buffers()
            .iter_mut()
            .find(|buffer: &&mut WaveOutBuffer| !buffer.prepared)
        else {
            return Ok(0);
        };
        for (frame, output) in buffer.data[..count * FRAME_BYTES]
            .as_chunks_mut::<FRAME_BYTES>()
            .0
            .iter_mut()
            .enumerate()
        {
            for (channel, bytes) in output
                .as_chunks_mut::<SAMPLE_BYTES>()
                .0
                .iter_mut()
                .enumerate()
            {
                let sample: f32 = samples[frame * CHANNEL_COUNT + channel];
                let value: i16 = if sample.is_finite() {
                    (sample.clamp(-1.0, 1.0) * 32767.0) as i16
                } else {
                    0
                };
                bytes.copy_from_slice(&value.to_le_bytes());
            }
        }
        // SAFETY: This header is not queued and has been unprepared before reuse.
        unsafe {
            (*buffer.header.get()).buffer_length = (count * FRAME_BYTES) as u32;
            (*buffer.header.get()).flags = 0;
        }
        let header_size: u32 = size_of::<WaveHeader>() as u32;
        let status: u32 = unsafe { waveOutPrepareHeader(handle, buffer.header.get(), header_size) };
        if status != 0 {
            return Err(AudioOutputError::StartFailed(status as i32));
        }
        buffer.prepared = true;
        let status: u32 = unsafe { waveOutWrite(handle, buffer.header.get(), header_size) };
        if status != 0 {
            let release: u32 =
                unsafe { waveOutUnprepareHeader(handle, buffer.header.get(), header_size) };
            if release == 0 {
                buffer.prepared = false;
            }
            return Err(AudioOutputError::StartFailed(status as i32));
        }
        Ok(count)
    }

    /// Reclaims only headers accepted by `waveOutUnprepareHeader`, never reading shared flags.
    ///
    /// # Returns
    ///
    /// - `Result<(), AudioOutputError>` - Success or a non-transient native unprepare error.
    fn reclaim_completed(&mut self) -> Result<(), AudioOutputError> {
        let handle: *mut c_void = self.get_handle();
        for buffer in self.get_mut_buffers() {
            if !buffer.prepared {
                continue;
            }
            let status: u32 = unsafe {
                waveOutUnprepareHeader(handle, buffer.header.get(), size_of::<WaveHeader>() as u32)
            };
            match status {
                0 => buffer.prepared = false,
                WAVERR_STILLPLAYING => {}
                _ => return Err(AudioOutputError::StartFailed(status as i32)),
            }
        }
        Ok(())
    }
}

/// Implements [`Drop`] for [`NativePcmSink`].
impl Drop for NativePcmSink {
    /// Resets the device and frees every buffer only after native unprepare succeeds.
    ///
    /// # Returns
    ///
    /// - `()` - Returns after best-effort cleanup, leaking storage still referenced by Win32.
    fn drop(&mut self) {
        let handle: *mut c_void = self.get_handle();
        if handle.is_null() {
            return;
        }
        let _: u32 = unsafe { waveOutReset(handle) };
        let retry_delay: Duration = Duration::from_millis(DROP_RETRY_DELAY_MS);
        let mut native_reference: bool = false;
        while let Some(buffer) = self.get_mut_buffers().pop() {
            if buffer.prepared {
                let mut status: u32 = WAVERR_STILLPLAYING;
                for attempt in 0..DROP_UNPREPARE_MAX_ATTEMPTS {
                    status = unsafe {
                        waveOutUnprepareHeader(
                            handle,
                            buffer.header.get(),
                            size_of::<WaveHeader>() as u32,
                        )
                    };
                    if status != WAVERR_STILLPLAYING {
                        break;
                    }
                    if attempt + 1 < DROP_UNPREPARE_MAX_ATTEMPTS {
                        sleep(retry_delay);
                    }
                }
                if status != 0 {
                    native_reference = true;
                    let _: *mut UnsafeCell<WaveHeader> = Box::into_raw(buffer.header);
                    let _: *mut [u8; BUFFER_BYTES] = Box::into_raw(buffer.data);
                }
            }
        }
        if !native_reference {
            for attempt in 0..DROP_UNPREPARE_MAX_ATTEMPTS {
                let close_status: u32 = unsafe { waveOutClose(handle) };
                if close_status != WAVERR_STILLPLAYING {
                    break;
                }
                if attempt + 1 < DROP_UNPREPARE_MAX_ATTEMPTS {
                    sleep(retry_delay);
                }
            }
        }
    }
}
