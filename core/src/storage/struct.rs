use super::*;

/// Cross-platform key-value store backed by atomic JSON files on native OSes, `localStorage` on Web, and host storage on `guest-wasm`.
#[derive(Clone, Debug)]
pub struct KeyValueStore {
    /// Sanitized namespace identifier isolating keys per application or feature.
    pub(crate) namespace: String,
    /// Optional native JSON file path when disk persistence is enabled.
    pub(crate) file_path: Option<PathBuf>,
    /// Whether mutations mirror to browser `localStorage` or `guest-wasm` host storage.
    pub(crate) use_platform_backend: bool,
    /// In-memory mirrored key-value map guarded by Tokio `RwLock`.
    pub(crate) entries: Arc<RwLock<HashMap<String, String>>>,
}
