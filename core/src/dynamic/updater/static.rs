use super::*;

/// Optional process-wide custom HTTPS transport callback registered by mobile hosts, downstream apps, or tests.
pub(crate) static EXTERNAL_RELEASE_HTTP_HANDLER: RwLock<Option<ReleaseHttpHandler>> =
    RwLock::const_new(None);
