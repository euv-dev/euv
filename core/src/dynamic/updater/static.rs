use super::*;

/// Optional process-wide custom HTTPS transport callback registered by mobile hosts, downstream apps, or tests.
pub(crate) static EXTERNAL_RELEASE_HTTP_HANDLER: RwLock<Option<ReleaseHttpHandler>> =
    RwLock::const_new(None);

/// Optional runtime host `ReleaseTarget` override installed inside `guest-wasm` from `GuestHostInit`.
pub(crate) static GUEST_HOST_TARGET_OVERRIDE: RwLock<Option<ReleaseTarget>> =
    RwLock::const_new(None);
