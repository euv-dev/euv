use super::*;

#[cfg(not(target_arch = "wasm32"))]
pub(crate) static CACHED_HARDWARE_PROBE: OnceLock<(SystemFontInfo, GpuAdapterInfo)> =
    OnceLock::new();

#[cfg(target_arch = "wasm32")]
thread_local! {
    pub(crate) static CACHED_HARDWARE_PROBE: RefCell<Option<(SystemFontInfo, GpuAdapterInfo)>> = const { RefCell::new(None) };
}
