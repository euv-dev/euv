use super::*;

/// Pluggable blocking HTTPS/HTTP fetch callback invoked on updater transports across all platforms.
///
/// Arguments: `(url, optional_dest_file, on_progress(downloaded, total), cancel_flag)`.
pub type ReleaseHttpHandler = Arc<
    dyn Fn(&str, Option<&Path>, &dyn Fn(u64, u64), &AtomicBool) -> Result<Vec<u8>, String>
        + Send
        + Sync,
>;

/// Shared browser-side event queue populated by `fetch()` `Promise` callbacks.
#[cfg(target_arch = "wasm32")]
pub(crate) type WebUpdateEventQueue = Rc<RefCell<Vec<ReleaseUpdateEvent>>>;

/// Finalization callback invoked after optional browser SHA-256 verification completes.
#[cfg(target_arch = "wasm32")]
pub(crate) type WebUpdateFinalEmitter = Box<dyn FnOnce(Vec<u8>, bool, &WebUpdateEventQueue)>;

/// Active warm LKG rollback metadata `(version, sha256, source, version_history)`.
pub(crate) type WarmLkgRollbackInfo = (String, String, String, Vec<GuestVersionHistoryEntry>);

/// Full-app `.wasm` rollback probe outcome `(warm_lkg_info, fallback_disk_entry, had_active_guest)`.
pub(crate) type GuestRollbackProbe = (
    Option<WarmLkgRollbackInfo>,
    Option<GuestVersionHistoryEntry>,
    bool,
);
