use super::*;

/// Monotonic temp-file suffix counter used by `atomic_write_synced`.
pub(crate) static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Monotonic owner token counter distinguishing concurrent `writer.lock` acquisitions.
pub(crate) static WRITER_LOCK_TOKEN_SEQ: AtomicU64 = AtomicU64::new(1);

/// Process-wide per-listener update server state registry isolating parallel server instances cleanly.
#[cfg(feature = "update-server")]
pub(crate) static UPDATE_SERVER_REGISTRY: OnceLock<
    RwLock<HashMap<SocketAddr, Arc<UpdateServerState>>>,
> = OnceLock::new();

/// Fallback embedder state used when external Hyperlane servers register update routes without a pre-registered address.
#[cfg(feature = "update-server")]
pub(crate) static DEFAULT_UPDATE_SERVER_STATE: OnceLock<RwLock<Option<Arc<UpdateServerState>>>> =
    OnceLock::new();
