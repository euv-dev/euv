use super::*;

pub(crate) struct DirectGpuSpyCounters {
    pub(crate) gpu_presents: AtomicUsize,
    pub(crate) fb_presents: AtomicUsize,
}

pub(crate) struct DirectGpuSpyBackend {
    pub(crate) inner: HeadlessPlatform,
    pub(crate) counters: Arc<DirectGpuSpyCounters>,
    pub(crate) inject_device_lost: bool,
}
