use super::*;

/// Inherent implementation of [`PcmOutputWorker`].
impl PcmOutputWorker {
    /// Starts the single owner of a device. A game can defer opening until PCM is ready.
    ///
    /// # Arguments
    ///
    /// - `Arc<RwLock<AudioMixerCore>>` - Shared scene mixer.
    /// - `u32` - Initial stereo sample rate in Hertz; mixer rate changes reopen the device.
    /// - `bool` - Whether to synchronously report the initial platform open result.
    /// - `OpenDevice` - Creates a device on its owning thread.
    /// - `SubmitFrames` - Accepts a possibly partial block and returns the frame count.
    ///
    /// # Returns
    ///
    /// - `Result<Self, AudioOutputError>` - Live worker or startup failure.
    pub(crate) fn start<Device, OpenDevice, SubmitFrames>(
        core: Arc<RwLock<AudioMixerCore>>,
        rate: u32,
        explicit: bool,
        mut open: OpenDevice,
        submit: SubmitFrames,
    ) -> Result<Self, AudioOutputError>
    where
        OpenDevice: FnMut(u32) -> Result<Device, AudioOutputError> + Send + 'static,
        SubmitFrames:
            FnMut(&mut Device, &[f32]) -> Result<usize, AudioOutputError> + Send + 'static,
    {
        let control: Arc<PcmControl> = Arc::new(PcmControl::default());
        let shared: Arc<PcmControl> = Arc::clone(&control);
        let (tx, rx): OpenResultChannel = sync_channel(1);
        let permit: Option<SemaphorePermit<'static>> = if explicit {
            let slots: &Semaphore =
                PCM_STARTUP_SLOTS.get_or_init(|| Semaphore::new(PCM_STARTUP_LIMIT));
            let Ok(permit) = slots.try_acquire() else {
                return Err(AudioOutputError::DriverUnavailable);
            };
            Some(permit)
        } else {
            None
        };
        let handle: JoinHandle<()> = Builder::new()
            .name(PCM_WORKER_NAME.to_string())
            .spawn(move || {
                let mut device: Option<Device> = None;
                if explicit {
                    match open(rate) {
                        Ok(sink) => device = Some(sink),
                        Err(error) => {
                            let _: Result<_, _> = tx.send(Err(error));
                            return;
                        }
                    }
                    if tx.send(Ok(())).is_err() {
                        return;
                    }
                }
                drop(tx);
                shared.stream(&core, rate, device, open, submit);
            })
            .map_err(|_: io::Error| AudioOutputError::DriverUnavailable)?;
        let mut worker: Self = Self {
            control,
            thread: Some(handle),
        };
        if let Some(permit) = permit {
            match rx.recv_timeout(PCM_OPEN_TIMEOUT) {
                Ok(result) => result?,
                Err(RecvTimeoutError::Disconnected) => {
                    // Drop joins the worker and propagates an opener panic to the caller.
                    return Err(AudioOutputError::DriverUnavailable);
                }
                Err(RecvTimeoutError::Timeout) => {
                    worker
                        .get_control()
                        .get_stopped()
                        .store(true, Ordering::Release);
                    drop(rx);
                    if let Some(handle) = worker.get_mut_thread().take() {
                        Self::reap_late_worker((handle, permit));
                    }
                    return Err(AudioOutputError::DriverUnavailable);
                }
            }
        }
        Ok(worker)
    }

    /// Joins a late opener off the caller thread while retaining its startup slot.
    ///
    /// # Arguments
    ///
    /// - `LatePcmWorker` - Timed-out worker and its permit.
    fn reap_late_worker(late: LatePcmWorker) {
        let (tx, rx): LatePcmChannel = sync_channel(1);
        let monitor: io::Result<JoinHandle<()>> = Builder::new()
            .name(PCM_WORKER_NAME.to_string())
            .spawn(move || {
                if let Ok((handle, permit)) = rx.recv() {
                    let result: Result<(), Box<dyn Any + Send>> = handle.join();
                    drop(permit);
                    #[cfg(test)]
                    if let Some(progress) = PCM_STARTUP_PROGRESS.get() {
                        let _: Result<(), _> = progress.try_send(result.is_err());
                    }
                    if let Err(payload) = result {
                        resume_unwind(payload);
                    }
                }
            });
        let mut retained: LatePcmWorker = if monitor.is_err() {
            late
        } else if let Err(SendError(worker)) = tx.send(late) {
            worker
        } else {
            return;
        };
        // Each occupied fallback slot owns a permit, so one slot is always free for this permit.
        for slot in &PCM_STARTUP_FALLBACK {
            match slot.set(retained) {
                Ok(()) => return,
                Err(worker) => retained = worker,
            }
        }
    }

    /// Registers a one-shot late-join progress channel for startup tests.
    ///
    /// # Arguments
    ///
    /// - `SyncSender<bool>` - Receives one panic observation per joined late worker.
    #[cfg(test)]
    pub(crate) fn set_startup_progress(progress: SyncSender<bool>) {
        let _: Result<(), SyncSender<bool>> = PCM_STARTUP_PROGRESS.set(progress);
    }

    /// Signals newly enqueued audio without allocating or waiting for a native write.
    pub(crate) fn wake(&self) {
        let Self { thread, .. } = self;
        if let Some(thread) = thread {
            thread.thread().unpark();
        }
    }

    /// Observes muted mixer advancement without changing worker scheduling.
    ///
    /// # Arguments
    ///
    /// - `SyncSender<u64>` - Receives the cumulative mixed-frame count after each muted block.
    #[cfg(test)]
    pub(crate) fn set_muted_progress(&self, progress: SyncSender<u64>) {
        let _: Result<(), SyncSender<u64>> = self.get_control().get_muted_progress().set(progress);
    }

    /// Invalidates samples from a previous route or mute state, including partial writes.
    pub(crate) fn flush(&self) {
        let _: u64 = self
            .get_control()
            .get_epoch()
            .fetch_add(1, Ordering::AcqRel);
        self.wake();
    }

    /// Suspends or resumes native pulls without changing the user's mute preference.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether to release the device and suspend consumption.
    pub(crate) fn set_paused(&self, paused: bool) {
        self.get_control()
            .get_paused()
            .store(paused, Ordering::Release);
        self.wake();
    }
}

/// Implements [`Drop`] for [`PcmOutputWorker`].
impl Drop for PcmOutputWorker {
    /// Stops the worker and joins it without holding the mixer lock.
    fn drop(&mut self) {
        self.get_control()
            .get_stopped()
            .store(true, Ordering::Release);
        self.wake();
        if let Some(worker) = self.get_mut_thread().take()
            && let Err(payload) = worker.join()
            && !panicking()
        {
            resume_unwind(payload);
        }
    }
}

/// Inherent implementation of [`PcmControl`].
impl PcmControl {
    /// Drains the mixer in bounded blocks. No OS call or wait holds the mixer lock.
    ///
    /// # Arguments
    ///
    /// - `&RwLock<AudioMixerCore>` - Shared game mixer.
    /// - `u32` - Initial stereo sample rate in Hertz; mixer rate changes reopen the device.
    /// - `Option<Device>` - Device already opened by a synchronous caller.
    /// - `OpenDevice` - Output route factory used after disconnection or resume.
    /// - `SubmitFrames` - Nonblocking stereo device writer.
    fn stream<Device, OpenDevice, SubmitFrames>(
        &self,
        core: &RwLock<AudioMixerCore>,
        mut rate: u32,
        mut device: Option<Device>,
        mut open: OpenDevice,
        mut submit: SubmitFrames,
    ) where
        OpenDevice: FnMut(u32) -> Result<Device, AudioOutputError>,
        SubmitFrames: FnMut(&mut Device, &[f32]) -> Result<usize, AudioOutputError>,
    {
        let mut samples: [f32; PCM_BLOCK_FRAMES * 2] = [0.0; PCM_BLOCK_FRAMES * 2];
        let mut cursor: usize = PCM_BLOCK_FRAMES;
        let mut epoch: u64 = 0;
        let mut rate_epoch: u64 = core
            .try_read()
            .map(|mixer: RwLockReadGuard<'_, AudioMixerCore>| mixer.get_rate_epoch())
            .unwrap_or(0);
        let mut last_write: Instant = Instant::now();
        let mut next_open: Instant = last_write;
        while !self.get_stopped().load(Ordering::Acquire) {
            let generation: u64 = self.get_epoch().load(Ordering::Acquire);
            if epoch != generation {
                epoch = generation;
                device = None;
                cursor = PCM_BLOCK_FRAMES;
                next_open = Instant::now();
            }
            if self.get_paused().load(Ordering::Acquire) {
                device = None;
                park();
                continue;
            }
            if cursor == PCM_BLOCK_FRAMES {
                let Ok(mut mixer) = core.try_write() else {
                    park_timeout(PCM_WAIT);
                    continue;
                };
                let mixer_rate: u32 = mixer.get_config().get_sample_rate_hz();
                let mixer_rate_epoch: u64 = mixer.get_rate_epoch();
                if mixer_rate != rate || mixer_rate_epoch != rate_epoch {
                    drop(mixer);
                    rate = mixer_rate;
                    rate_epoch = mixer_rate_epoch;
                    device = None;
                    next_open = Instant::now();
                    continue;
                }
                if mixer.get_muted() {
                    mixer.get_mut_ring().clear();
                    let has_audio: bool =
                        !mixer.get_voices().is_empty() || mixer.get_continuous().is_active();
                    if has_audio {
                        let _: usize = mixer.pull_interleaved_stereo(&mut samples);
                    }
                    #[cfg(test)]
                    let muted_frames: u64 = mixer.get_frames_mixed();
                    drop(mixer);
                    device = None;
                    if has_audio {
                        #[cfg(test)]
                        if let Some(progress) = self.get_muted_progress().get() {
                            let _: Option<()> = progress.try_send(muted_frames).ok();
                        }
                        let block_us: u64 = (PCM_BLOCK_FRAMES as u64)
                            .saturating_mul(1_000_000)
                            .checked_div(rate as u64)
                            .unwrap_or(1)
                            .max(1);
                        park_timeout(Duration::from_micros(block_us));
                    } else {
                        park();
                    }
                    continue;
                }
                if mixer.get_voices().is_empty()
                    && !mixer.get_continuous().is_active()
                    && mixer.get_ring().get_buffered_frames() == 0
                {
                    drop(mixer);
                    let grace: Duration = PCM_IDLE_GRACE.saturating_sub(last_write.elapsed());
                    if device.is_some() && !grace.is_zero() {
                        park_timeout(grace);
                    } else {
                        device = None;
                        park();
                    }
                    continue;
                }
                if device.is_some() {
                    let _: usize = mixer.pull_interleaved_stereo(&mut samples);
                    cursor = 0;
                }
            }
            let Some(sink) = device.as_mut() else {
                let wait: Duration = next_open.saturating_duration_since(Instant::now());
                if !wait.is_zero() {
                    park_timeout(wait);
                    continue;
                }
                match open(rate) {
                    Ok(stream) => {
                        device = Some(stream);
                        last_write = Instant::now();
                    }
                    Err(_) => next_open = Instant::now() + PCM_REOPEN_DELAY,
                }
                continue;
            };
            if self.get_epoch().load(Ordering::Acquire) != epoch
                || self.get_paused().load(Ordering::Acquire)
                || self.get_stopped().load(Ordering::Acquire)
            {
                continue;
            }
            let Ok(mixer) = core.try_read() else {
                park_timeout(PCM_WAIT);
                continue;
            };
            let rate_matches: bool = mixer.get_config().get_sample_rate_hz() == rate
                && mixer.get_rate_epoch() == rate_epoch;
            let muted: bool = mixer.get_muted();
            drop(mixer);
            if muted || !rate_matches {
                if !rate_matches {
                    device = None;
                }
                cursor = PCM_BLOCK_FRAMES;
                continue;
            }
            match submit(sink, &samples[cursor * 2..]) {
                Ok(0) if last_write.elapsed() < PCM_WRITE_TIMEOUT => park_timeout(PCM_WAIT),
                Ok(count) if count > 0 && count <= PCM_BLOCK_FRAMES - cursor => {
                    cursor += count;
                    last_write = Instant::now();
                }
                _ => {
                    device = None;
                    next_open = Instant::now() + PCM_REOPEN_DELAY;
                }
            }
        }
    }
}
