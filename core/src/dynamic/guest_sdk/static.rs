use super::*;

thread_local! {
    /// Thread-local Guest SDK v2 harness state shared across guest C-ABI exports.
    pub(crate) static GUEST_SDK_HARNESS: RefCell<GuestSdkHarnessState> =
        RefCell::new(GuestSdkHarnessState::new());
}
