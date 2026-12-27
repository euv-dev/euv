use super::*;

thread_local! {
    /// Thread-local Guest SDK v2 harness state shared across guest C-ABI exports.
    pub(crate) static GUEST_SDK_HARNESS: RefCell<GuestSdkHarnessState> =
        RefCell::new(GuestSdkHarnessState::new());
    /// Dedicated thread-local guest text measurement cache decoupled from `GUEST_SDK_HARNESS` to prevent re-entrant `RefCell` borrow conflicts during `render`/`tick`/`handle_event`.
    pub(crate) static GUEST_TEXT_CACHE: RefCell<GuestTextMeasureCache> =
        RefCell::new(GuestTextMeasureCache::default());
    /// Dedicated thread-local guest persistent storage mirror decoupled from `GUEST_SDK_HARNESS`.
    pub(crate) static GUEST_STORAGE_CACHE: RefCell<GuestStorageCache> =
        RefCell::new(GuestStorageCache::new());
}
