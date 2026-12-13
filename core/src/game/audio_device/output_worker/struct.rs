use super::*;

/// Session control shared without sending any native device pointers between threads.
#[derive(Default, Getter)]
pub(super) struct PcmControl {
    /// Final shutdown request.
    #[get(pub(super))]
    pub(super) stopped: AtomicBool,
    /// Prevents the device from consuming queued voices while paused.
    #[get(pub(super))]
    pub(super) paused: AtomicBool,
    /// Invalidates partially submitted blocks and the device queue on discontinuities.
    #[get(pub(super))]
    pub(super) epoch: AtomicU64,
    /// Receives one observation after each muted block advances the mixer in tests.
    #[cfg(test)]
    #[get(pub(super))]
    pub(super) muted_progress: OnceLock<SyncSender<u64>>,
}

/// Dedicated owner of a platform output device and its reusable stereo work buffer.
#[derive(Data)]
pub(crate) struct PcmOutputWorker {
    /// Lightweight controls independent of the mixer lock.
    #[get(pub(super))]
    #[get_mut(skip)]
    #[set(skip)]
    pub(super) control: Arc<PcmControl>,
    /// Wake and join handle; the platform stream itself never leaves the worker thread.
    #[get(skip)]
    #[get_mut(pub(super))]
    #[set(skip)]
    pub(super) thread: Option<JoinHandle<()>>,
}
