use super::*;

#[derive(Clone, Debug)]
pub(crate) struct DemoGuestSdkApp {
    pub(crate) version: String,
    pub(crate) events_seen: u32,
    pub(crate) ticks_seen: u32,
    pub(crate) dirty: bool,
    pub(crate) counter: u32,
    pub(crate) reject_restore: bool,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct AltGuestSdkApp {
    pub(crate) marker: u32,
}

pub(crate) struct EbMockGpuPlatform {
    pub(crate) inner: HeadlessPlatform,
    pub(crate) gpu_mode: Rc<Cell<u8>>,
    pub(crate) fb_fail: Rc<Cell<bool>>,
}

pub(crate) struct ExternalHttpHandlerTestGuard {
    pub(crate) _guard: RwLockWriteGuard<'static, ()>,
}
