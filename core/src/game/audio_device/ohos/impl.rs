use super::*;

/// Inherent implementation of [`OhAudioCallbackQueue`].
impl OhAudioCallbackQueue {
    /// Returns the atomic stereo sample slots.
    ///
    /// # Returns
    ///
    /// - `&[AtomicU32]` - Interleaved left/right bit-pattern storage.
    pub(crate) fn get_samples(&self) -> &[AtomicU32] {
        self.samples.as_ref()
    }

    /// Returns the producer cursor.
    ///
    /// # Returns
    ///
    /// - `&AtomicUsize` - Cursor published after complete frame writes.
    pub(crate) fn get_write_frame(&self) -> &AtomicUsize {
        &self.write_frame
    }

    /// Returns the consumer cursor.
    ///
    /// # Returns
    ///
    /// - `&AtomicUsize` - Cursor published after complete callback reads.
    pub(crate) fn get_read_frame(&self) -> &AtomicUsize {
        &self.read_frame
    }

    /// Returns the callback acceptance flag.
    ///
    /// # Returns
    ///
    /// - `&AtomicBool` - Cleared before renderer release.
    pub(crate) fn get_accepting(&self) -> &AtomicBool {
        &self.accepting
    }

    /// Returns the callback failure status.
    ///
    /// # Returns
    ///
    /// - `&AtomicI32` - First invalid callback contract status.
    pub(crate) fn get_failure(&self) -> &AtomicI32 {
        &self.failure
    }

    /// Allocates the fixed-capacity lock-free stereo sample queue.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty queue with atomic sample slots and SPSC cursors.
    pub(crate) fn new() -> Self {
        let samples: Vec<AtomicU32> = (0..OHAUDIO_QUEUE_FRAMES * 2)
            .map(|_| AtomicU32::new(0))
            .collect();
        Self {
            samples: samples.into_boxed_slice(),
            write_frame: AtomicUsize::new(0),
            read_frame: AtomicUsize::new(0),
            accepting: AtomicBool::new(true),
            failure: AtomicI32::new(0),
        }
    }

    /// Publishes complete stereo frames without allocating or blocking.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Interleaved left/right samples; an odd trailing sample is ignored.
    ///
    /// # Returns
    ///
    /// - `usize` - Accepted stereo frames, or zero when closed or full.
    pub(crate) fn push_frames(&self, samples: &[f32]) -> usize {
        if !self.get_accepting().load(Ordering::Acquire) {
            return 0;
        }
        let write_frame: usize = self.get_write_frame().load(Ordering::Relaxed);
        let read_frame: usize = self.get_read_frame().load(Ordering::Acquire);
        let buffered: usize = write_frame.wrapping_sub(read_frame);
        if buffered >= OHAUDIO_QUEUE_FRAMES {
            return 0;
        }
        let count: usize = (samples.len() / 2).min(OHAUDIO_QUEUE_FRAMES - buffered);
        for frame in 0..count {
            let slot: usize = ((write_frame.wrapping_add(frame)) & (OHAUDIO_QUEUE_FRAMES - 1)) * 2;
            let Some(left) = self.get_samples().get(slot) else {
                return 0;
            };
            let Some(right) = self.get_samples().get(slot + 1) else {
                return 0;
            };
            left.store(samples[frame * 2].to_bits(), Ordering::Relaxed);
            right.store(samples[frame * 2 + 1].to_bits(), Ordering::Relaxed);
        }
        self.get_write_frame()
            .store(write_frame.wrapping_add(count), Ordering::Release);
        count
    }

    /// Fills one OHAudio callback buffer, zero-filling any short packet remainder.
    ///
    /// # Safety
    ///
    /// `audio_data` must point to `audio_data_size` writable bytes.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - OHAudio callback buffer.
    /// - `i32` - Callback buffer size in bytes.
    ///
    /// # Returns
    ///
    /// - `OhAudioDataCallbackResult` - Valid after filling queued frames and silence.
    pub(crate) unsafe fn fill_callback(
        &self,
        audio_data: *mut c_void,
        audio_data_size: i32,
    ) -> OhAudioDataCallbackResult {
        if !self.get_accepting().load(Ordering::Acquire)
            || audio_data.is_null()
            || audio_data_size <= 0
            || !(audio_data_size as usize).is_multiple_of(OHAUDIO_FRAME_BYTES)
        {
            return OhAudioDataCallbackResult::Invalid;
        }
        let byte_count: usize = audio_data_size as usize;
        let requested: usize = byte_count / OHAUDIO_FRAME_BYTES;
        if requested > OHAUDIO_QUEUE_FRAMES {
            self.get_failure()
                .store(OHAUDIO_ERROR_INVALID_PARAM, Ordering::Release);
            return OhAudioDataCallbackResult::Invalid;
        }
        let write_frame: usize = self.get_write_frame().load(Ordering::Acquire);
        let read_frame: usize = self.get_read_frame().load(Ordering::Relaxed);
        let available: usize = write_frame.wrapping_sub(read_frame);
        if available > OHAUDIO_QUEUE_FRAMES {
            self.get_failure()
                .store(OHAUDIO_ERROR_INVALID_PARAM, Ordering::Release);
            return OhAudioDataCallbackResult::Invalid;
        }
        let count: usize = available.min(requested);
        let output: &mut [u8] = unsafe { from_raw_parts_mut(audio_data.cast::<u8>(), byte_count) };
        output.fill(0);
        for frame in 0..count {
            let slot: usize = ((read_frame.wrapping_add(frame)) & (OHAUDIO_QUEUE_FRAMES - 1)) * 2;
            let Some(left) = self.get_samples().get(slot) else {
                self.get_failure()
                    .store(OHAUDIO_ERROR_INVALID_PARAM, Ordering::Release);
                return OhAudioDataCallbackResult::Invalid;
            };
            let Some(right) = self.get_samples().get(slot + 1) else {
                self.get_failure()
                    .store(OHAUDIO_ERROR_INVALID_PARAM, Ordering::Release);
                return OhAudioDataCallbackResult::Invalid;
            };
            let Some(destination) = output.get_mut(frame * OHAUDIO_FRAME_BYTES..) else {
                self.get_failure()
                    .store(OHAUDIO_ERROR_INVALID_PARAM, Ordering::Release);
                return OhAudioDataCallbackResult::Invalid;
            };
            let left: i16 = sanitize_sample(f32::from_bits(left.load(Ordering::Relaxed)));
            let right: i16 = sanitize_sample(f32::from_bits(right.load(Ordering::Relaxed)));
            destination[..OHAUDIO_SAMPLE_BYTES].copy_from_slice(&left.to_le_bytes());
            destination[OHAUDIO_SAMPLE_BYTES..OHAUDIO_FRAME_BYTES]
                .copy_from_slice(&right.to_le_bytes());
        }
        self.get_read_frame()
            .store(read_frame.wrapping_add(count), Ordering::Release);
        OhAudioDataCallbackResult::Valid
    }
}

/// Inherent implementation of [`NativePcmSink`].
impl NativePcmSink {
    /// Opens and starts a stereo OHAudio renderer using the official callback ABI.
    ///
    /// # Arguments
    ///
    /// - `u32` - Requested PCM sample rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Started renderer or native status.
    pub(crate) fn open(rate: u32) -> Result<Self, AudioOutputError> {
        if !(OHAUDIO_MIN_RATE_HZ..=OHAUDIO_MAX_RATE_HZ).contains(&rate) {
            return Err(AudioOutputError::InitializationFailed(
                OHAUDIO_ERROR_INVALID_PARAM,
            ));
        }
        let mut builder: *mut OhAudioStreamBuilder = null_mut();
        let status: i32 =
            unsafe { OH_AudioStreamBuilder_Create(&mut builder, OhAudioStreamType::Renderer) };
        if status != OHAUDIO_SUCCESS || builder.is_null() {
            return Err(AudioOutputError::InitializationFailed(
                if status == OHAUDIO_SUCCESS {
                    OHAUDIO_ERROR_INVALID_PARAM
                } else {
                    status
                },
            ));
        }
        let queue: *mut OhAudioCallbackQueue = Box::into_raw(Box::new(OhAudioCallbackQueue::new()));
        if let Err(error) = configure_builder(builder, rate, queue) {
            unsafe {
                OH_AudioStreamBuilder_Destroy(builder);
                drop(Box::from_raw(queue));
            }
            return Err(error);
        }
        let mut renderer: *mut OhAudioRenderer = null_mut();
        let status: i32 = unsafe { OH_AudioStreamBuilder_GenerateRenderer(builder, &mut renderer) };
        unsafe {
            OH_AudioStreamBuilder_Destroy(builder);
        }
        if status != OHAUDIO_SUCCESS || renderer.is_null() {
            unsafe {
                drop(Box::from_raw(queue));
            }
            return Err(AudioOutputError::InitializationFailed(
                if status == OHAUDIO_SUCCESS {
                    OHAUDIO_ERROR_INVALID_PARAM
                } else {
                    status
                },
            ));
        }
        let status: i32 = unsafe { OH_AudioRenderer_Start(renderer) };
        if status != OHAUDIO_SUCCESS {
            drop(Self {
                renderer,
                queue,
                state: OhAudioRendererLifecycle::Created,
            });
            return Err(AudioOutputError::StartFailed(status));
        }
        Ok(Self {
            renderer,
            queue,
            state: OhAudioRendererLifecycle::Running,
        })
    }

    /// Returns the opaque OHAudio renderer handle.
    ///
    /// # Returns
    ///
    /// - `*mut OhAudioRenderer` - Renderer pointer valid until this sink is dropped.
    pub(crate) fn get_renderer(&self) -> *mut OhAudioRenderer {
        self.renderer
    }

    /// Returns the locally tracked renderer lifecycle state.
    ///
    /// # Returns
    ///
    /// - `OhAudioRendererLifecycle` - Created or successfully started state.
    pub(crate) fn get_state(&self) -> OhAudioRendererLifecycle {
        self.state
    }

    /// Returns the callback queue shared with the OHAudio renderer.
    ///
    /// # Returns
    ///
    /// - `*mut OhAudioCallbackQueue` - Live queue pointer owned by this sink.
    pub(crate) fn get_queue(&self) -> *mut OhAudioCallbackQueue {
        self.queue
    }

    /// Queues interleaved stereo PCM without allocating or blocking.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Interleaved left/right samples; an odd trailing sample is ignored.
    ///
    /// # Returns
    ///
    /// - `Result<usize, AudioOutputError>` - Accepted stereo frames, zero when full, or a native error.
    pub(crate) fn write(&mut self, samples: &[f32]) -> Result<usize, AudioOutputError> {
        if self.get_renderer().is_null() || self.get_queue().is_null() {
            return Err(AudioOutputError::StartFailed(OHAUDIO_ERROR_INVALID_PARAM));
        }
        let queue: &OhAudioCallbackQueue = unsafe { &*self.get_queue() };
        let failure: i32 = queue.get_failure().load(Ordering::Acquire);
        if failure != 0 {
            return Err(AudioOutputError::StartFailed(failure));
        }
        Ok(queue.push_frames(samples))
    }
}

/// Implements [`Drop`] for [`NativePcmSink`].
impl Drop for NativePcmSink {
    /// Releases the OHAudio renderer and joins its callback loop before teardown.
    fn drop(&mut self) {
        if self.get_queue().is_null() {
            return;
        }
        unsafe {
            (*self.get_queue())
                .get_accepting()
                .store(false, Ordering::Release);
        }
        if self.get_renderer().is_null() {
            unsafe {
                drop(Box::from_raw(self.get_queue()));
            }
            return;
        }
        if self.get_state() == OhAudioRendererLifecycle::Running {
            let _: i32 = unsafe { OH_AudioRenderer_Stop(self.get_renderer()) };
        }
        let status: i32 = unsafe { OH_AudioRenderer_Release(self.get_renderer()) };
        if status == OHAUDIO_SUCCESS {
            unsafe {
                drop(Box::from_raw(self.get_queue()));
            }
        }
    }
}
