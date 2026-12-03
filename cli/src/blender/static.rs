use super::*;

/// Monotonic counter isolating temporary Blender headless export script paths across concurrent invocations.
pub(crate) static BLENDER_TMP_SCRIPT_SEQ: AtomicU64 = AtomicU64::new(1);

/// Per-listener Live-Link daemon state registry allowing parallel ephemeral-port servers in tests and CLI sessions.
#[cfg(feature = "update-server")]
pub(crate) static BLENDER_LIVE_SYNC_REGISTRY: OnceLock<
    RwLock<HashMap<SocketAddr, Arc<BlenderLiveSyncState>>>,
> = OnceLock::new();

/// Fallback Live-Link daemon state when external Hyperlane servers register Blender Live-Link routes directly.
#[cfg(feature = "update-server")]
pub(crate) static DEFAULT_BLENDER_LIVE_SYNC_STATE: OnceLock<
    RwLock<Option<Arc<BlenderLiveSyncState>>>,
> = OnceLock::new();
