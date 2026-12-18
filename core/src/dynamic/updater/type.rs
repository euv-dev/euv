use super::*;

/// Pluggable blocking HTTPS/HTTP fetch callback invoked on background updater threads.
///
/// Arguments: `(url, optional_dest_file, on_progress(downloaded, total), cancel_flag)`.
#[cfg(not(target_arch = "wasm32"))]
pub type ReleaseHttpHandler = Arc<
    dyn Fn(&str, Option<&Path>, &dyn Fn(u64, u64), &AtomicBool) -> Result<Vec<u8>, String>
        + Send
        + Sync,
>;

/// Shared browser-side event queue populated by `fetch()` `Promise` callbacks.
#[cfg(target_arch = "wasm32")]
pub(crate) type WebUpdateEventQueue = Rc<RefCell<Vec<ReleaseUpdateEvent>>>;
