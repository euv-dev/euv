use super::*;

/// Human-readable diagnostic formatting for `GuestRuntimeError`.
impl fmt::Display for GuestRuntimeError {
    /// Formats a guest runtime error into `f`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error value to format.
    /// - `&mut Formatter<'_>` - Target formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting result.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedPlatform => {
                write!(f, "guest WASM runtime is not available on this target")
            }
            Self::BinaryTooLarge { actual, limit } => {
                write!(f, "guest WASM binary size {actual} exceeded limit {limit}")
            }
            Self::ChecksumMismatch { expected, actual } => {
                write!(
                    f,
                    "guest WASM SHA-256 mismatch: expected {expected}, actual {actual}"
                )
            }
            Self::InvalidSignature => write!(f, "guest WASM release signature verification failed"),
            Self::QuarantinedHash(hash) => write!(f, "guest WASM SHA-256 {hash} is quarantined"),
            Self::CompileFailed(msg) => write!(f, "guest WASM compilation failed: {msg}"),
            Self::MissingExport(name) => write!(f, "guest WASM missing mandatory export '{name}'"),
            Self::InvalidAbiVersion { expected, actual } => {
                write!(
                    f,
                    "guest WASM ABI version mismatch: expected {expected}, got {actual}"
                )
            }
            Self::InstantiationFailed(msg) => write!(f, "guest WASM instantiation failed: {msg}"),
            Self::Trap { function, message } => {
                write!(f, "guest WASM trap in '{function}': {message}")
            }
            Self::OutOfFuel { function } => {
                write!(f, "guest WASM exhausted fuel budget in '{function}'")
            }
            Self::GuestErrorCode { function, code } => {
                write!(
                    f,
                    "guest WASM function '{function}' returned error code {code}"
                )
            }
            Self::MemoryOutOfBounds { ptr, len } => {
                write!(
                    f,
                    "guest WASM linear memory range ({ptr}, {len}) out of bounds"
                )
            }
            Self::Abi(err) => write!(f, "guest ABI codec error: {err}"),
            Self::Io(msg) => write!(f, "guest persistence I/O error: {msg}"),
            Self::NoActiveGuest => write!(f, "no active guest WASM runtime is loaded"),
            Self::NoLkgAvailable => write!(f, "no warm LKG guest runtime available for rollback"),
            Self::NoStagedModule => write!(f, "no staged guest WASM module is ready to commit"),
            Self::AlreadyStaging => write!(f, "another guest WASM staging compile is in progress"),
        }
    }
}

/// Standard `Error` marker implementation for `GuestRuntimeError`.
impl Error for GuestRuntimeError {}

/// Conversion from `GuestAbiError` into `GuestRuntimeError`.
impl From<GuestAbiError> for GuestRuntimeError {
    /// Wraps a `GuestAbiError` inside `GuestRuntimeError::Abi`.
    ///
    /// # Arguments
    ///
    /// - `GuestAbiError` - ABI codec error.
    ///
    /// # Returns
    ///
    /// - `Self` - Wrapped runtime error.
    fn from(err: GuestAbiError) -> Self {
        Self::Abi(err)
    }
}

/// Default sandboxing limits and per-call fuel budgets for `GuestRuntimeConfig`.
impl Default for GuestRuntimeConfig {
    /// Returns the recommended production `GuestRuntimeConfig`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default configuration (`64 MiB` max binary, `512 MiB` linear memory cap, full-app fuel budgets enabled).
    fn default() -> Self {
        Self {
            max_wasm_bytes: GUEST_DEFAULT_MAX_WASM_BYTES,
            memory_limit_bytes: GUEST_DEFAULT_MEMORY_LIMIT_BYTES,
            init_fuel: GUEST_DEFAULT_INIT_FUEL,
            event_fuel: GUEST_DEFAULT_EVENT_FUEL,
            tick_fuel: GUEST_DEFAULT_TICK_FUEL,
            render_fuel: GUEST_DEFAULT_RENDER_FUEL,
            snapshot_fuel: GUEST_DEFAULT_SNAPSHOT_FUEL,
            event_buffer_cap: GUEST_DEFAULT_EVENT_BUFFER_CAP,
            auto_rollback: false,
        }
    }
}

/// Default initialized `NoopGuestHostBridge` with non-zero PRNG seed and handle counter.
impl Default for NoopGuestHostBridge {
    /// Creates a new `NoopGuestHostBridge` ready for headless or fallback execution.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized no-op host bridge.
    fn default() -> Self {
        Self {
            next_image_id: 1,
            images: HashMap::new(),
            prng_state: 0x9e37_79b9_7f4a_7c15,
            monotonic_ns: 1_000_000,
            unix_ms: 1_700_000_000_000,
        }
    }
}

/// Helper constructors and inspection methods for `NoopGuestHostBridge`.
impl NoopGuestHostBridge {
    /// Creates a new default `NoopGuestHostBridge`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready bridge instance.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the number of currently registered host image buffers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of active image handles.
    #[must_use]
    pub fn registered_image_count(&self) -> usize {
        let Self { images, .. } = self;
        images.len()
    }
}

/// Default `GuestHostBridge` implementation for `NoopGuestHostBridge`.
impl GuestHostBridge for NoopGuestHostBridge {
    /// Returns the configured Unix epoch timestamp in milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Unix milliseconds.
    fn now_unix_ms(&mut self) -> u64 {
        let Self { unix_ms, .. } = self;
        *unix_ms
    }

    /// Returns a strictly increasing monotonic timestamp in nanoseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic nanoseconds.
    fn now_monotonic_ns(&mut self) -> u64 {
        let Self { monotonic_ns, .. } = self;
        let current: u64 = *monotonic_ns;
        *monotonic_ns = monotonic_ns.saturating_add(1_000);
        current
    }

    /// Fills `dest` using a deterministic splitmix64 byte stream.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `&mut [u8]` - Destination byte slice.
    ///
    /// # Returns
    ///
    /// - `u32` - Always `0`.
    fn random_fill(&mut self, dest: &mut [u8]) -> u32 {
        let Self { prng_state, .. } = self;
        for chunk in dest.chunks_mut(8) {
            *prng_state = prng_state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z: u64 = *prng_state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^= z >> 31;
            let bytes: [u8; 8] = z.to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        0
    }

    /// Registers an RGBA8 pixel buffer and returns its assigned handle ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u32` - Width in pixels.
    /// - `u32` - Height in pixels.
    /// - `Vec<u8>` - Packed RGBA8 pixels.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero handle ID, or `0` on invalid pixel length.
    fn register_image(&mut self, width: u32, height: u32, rgba: Vec<u8>) -> u64 {
        let Self {
            next_image_id,
            images,
            ..
        } = self;
        let expected: Option<usize> = (width as usize)
            .checked_mul(height as usize)
            .and_then(|px: usize| px.checked_mul(4));
        if expected != Some(rgba.len()) {
            return 0;
        }
        let handle: u64 = *next_image_id;
        *next_image_id = next_image_id.saturating_add(1);
        images.insert(handle, ImageBuffer::new(width, height, rgba));
        handle
    }

    /// Removes a previously registered image handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge reference.
    /// - `u64` - Image handle ID.
    fn release_image(&mut self, image_id: u64) {
        let Self { images, .. } = self;
        images.remove(&image_id);
    }

    /// Resolves a registered image handle to its `ImageBuffer`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    /// - `u64` - Image handle ID.
    ///
    /// # Returns
    ///
    /// - `Option<ImageBuffer>` - Cloned zero-copy image handle if present.
    fn resolve_image(&self, image_id: u64) -> Option<ImageBuffer> {
        let Self { images, .. } = self;
        images.get(&image_id).cloned()
    }
}

/// Atomic disk persistence, semver retirement, and cold-start quarantine helpers for `GuestPersistenceStore`.
impl GuestPersistenceStore {
    /// Creates a new persistence store rooted at `root_dir` (bundles are stored under `<root_dir>/hot_app/`).
    ///
    /// # Arguments
    ///
    /// - `P` - Base data directory path.
    ///
    /// # Returns
    ///
    /// - `Self` - Persistence store handle.
    #[must_use]
    pub fn new<P>(root_dir: P) -> Self
    where
        P: Into<PathBuf>,
    {
        Self {
            root_dir: root_dir.into(),
        }
    }

    /// Returns the `<root_dir>/hot_app` directory path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Hot-app directory path.
    #[must_use]
    pub fn hot_app_dir(&self) -> PathBuf {
        self.get_root_dir().join(GUEST_PERSISTENCE_SUBDIR)
    }

    /// Returns the `<root_dir>/hot_app/active-app.wasm` file path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Active guest WASM file path.
    #[must_use]
    pub fn active_wasm_path(&self) -> PathBuf {
        self.hot_app_dir().join(GUEST_ACTIVE_WASM_FILE)
    }

    /// Returns the `<root_dir>/hot_app/versions` directory path storing historical content-addressed `.wasm` binaries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Version archive directory path.
    #[must_use]
    pub fn versions_dir(&self) -> PathBuf {
        self.hot_app_dir().join(GUEST_VERSIONS_SUBDIR)
    }

    /// Returns the `<root_dir>/hot_app/versions/<sha256>.wasm` file path for a specific historical version digest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Verified lowercase SHA-256 hex digest.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Content-addressed version binary path.
    #[must_use]
    pub fn version_wasm_path(&self, sha256: &str) -> PathBuf {
        let safe: String = sha256
            .chars()
            .filter(|ch: &char| ch.is_ascii_hexdigit())
            .collect();
        let file_name: String = if safe.is_empty() {
            GUEST_ACTIVE_WASM_FILE.to_string()
        } else {
            format!("{safe}.wasm")
        };
        self.versions_dir().join(file_name)
    }

    /// Returns the `<root_dir>/hot_app/lkg-app.wasm` file path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Last-known-good guest WASM file path.
    #[must_use]
    pub fn lkg_wasm_path(&self) -> PathBuf {
        self.hot_app_dir().join(GUEST_LKG_WASM_FILE)
    }

    /// Returns the `<root_dir>/hot_app/active-app.json` metadata file path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `PathBuf` - Atomic metadata JSON path.
    #[must_use]
    pub fn metadata_path(&self) -> PathBuf {
        self.hot_app_dir().join(GUEST_METADATA_FILE)
    }

    /// Returns `true` when semantic version `candidate` is greater than or equal to `baseline` using `CompareVersion::compare_version`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate version string (e.g. built-in host binary version).
    /// - `&str` - Baseline version string (e.g. persisted active hot-app version).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `candidate >= baseline`.
    #[must_use]
    pub fn is_version_at_least(candidate: &str, baseline: &str) -> bool {
        is_semver_at_least(candidate, baseline)
    }

    /// Writes `bytes` atomically to `target` via sibling `.tmp` file, `sync_all`, and `rename`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination file path.
    /// - `&[u8]` - File content bytes.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - I/O result.
    #[cfg(not(target_arch = "wasm32"))]
    fn write_file_atomic(target: &Path, bytes: &[u8]) -> Result<(), GuestRuntimeError> {
        if let Some(parent) = target.parent()
            && let Err(err) = fs::create_dir_all(parent)
        {
            return Err(GuestRuntimeError::Io(err.to_string()));
        }
        let tmp_path: PathBuf = PathBuf::from(format!("{}.tmp", target.display()));
        let mut file: File = match File::create(&tmp_path) {
            Ok(handle) => handle,
            Err(err) => return Err(GuestRuntimeError::Io(err.to_string())),
        };
        if let Err(err) = file.write_all(bytes) {
            let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
            return Err(GuestRuntimeError::Io(err.to_string()));
        }
        if let Err(err) = file.sync_all() {
            let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
            return Err(GuestRuntimeError::Io(err.to_string()));
        }
        drop(file);
        if let Err(err) = fs::rename(&tmp_path, target) {
            let _: Result<(), io::Error> = fs::remove_file(&tmp_path);
            return Err(GuestRuntimeError::Io(err.to_string()));
        }
        Ok(())
    }

    /// Loads `active-app.json` metadata if present on disk.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `Result<Option<GuestPersistenceMetadata>, GuestRuntimeError>` - Parsed metadata or `None` if absent.
    pub fn load_metadata(&self) -> Result<Option<GuestPersistenceMetadata>, GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: &Self = self;
            Ok(None)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path: PathBuf = self.metadata_path();
            if !path.exists() {
                return Ok(None);
            }
            let text: String = match fs::read_to_string(&path) {
                Ok(content) => content,
                Err(err) => return Err(GuestRuntimeError::Io(err.to_string())),
            };
            match from_str::<GuestPersistenceMetadata>(&text) {
                Ok(meta) => Ok(Some(meta)),
                Err(err) => Err(GuestRuntimeError::Abi(GuestAbiError::InvalidJson(
                    err.to_string(),
                ))),
            }
        }
    }

    /// Synchronizes every `history` entry's `active` flag with `active_version` and `active_sha256` so `active-app.json` never persists stale active markers.
    ///
    /// # Arguments
    ///
    /// - `&mut GuestPersistenceMetadata` - Metadata record to normalize in place.
    #[cfg(not(target_arch = "wasm32"))]
    fn sync_history_active_flags(meta: &mut GuestPersistenceMetadata) {
        let has_active: bool = !meta.active_version.is_empty() && !meta.active_sha256.is_empty();
        for item in meta.history.iter_mut() {
            item.active = has_active && item.sha256 == meta.active_sha256;
        }
    }

    /// Atomically persists `meta` to `active-app.json`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&GuestPersistenceMetadata` - Metadata snapshot to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - Persistence result.
    pub fn save_metadata(&self, meta: &GuestPersistenceMetadata) -> Result<(), GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&Self, &GuestPersistenceMetadata) = (self, meta);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut normalized: GuestPersistenceMetadata = meta.clone();
            Self::sync_history_active_flags(&mut normalized);
            let json: String = match to_string_pretty(&normalized) {
                Ok(content) => content,
                Err(err) => {
                    return Err(GuestRuntimeError::Abi(GuestAbiError::InvalidJson(
                        err.to_string(),
                    )));
                }
            };
            Self::write_file_atomic(&self.metadata_path(), json.as_bytes())
        }
    }

    /// Persists a newly committed active guest WASM bundle with explicit source metadata, archiving it in `versions/` for manual rollback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - New active version string.
    /// - `&str` - Verified lowercase SHA-256 hex digest of `wasm_bytes`.
    /// - `&str` - Optional release signature string (empty if unsigned).
    /// - `&str` - Download source tag (`"github"`, `"proxy"`, or `"local"`).
    /// - `&str` - Originating repository slug or proxy server URL.
    /// - `&[u8]` - Raw WebAssembly binary bytes.
    ///
    /// # Returns
    ///
    /// - `Result<GuestPersistenceMetadata, GuestRuntimeError>` - Updated persisted metadata.
    pub fn record_active_with_source(
        &self,
        version: &str,
        sha256: &str,
        signature: &str,
        source: &str,
        source_url: &str,
        wasm_bytes: &[u8],
    ) -> Result<GuestPersistenceMetadata, GuestRuntimeError> {
        self.record_active_with_source_and_host(
            version,
            sha256,
            signature,
            (source, source_url, ""),
            wasm_bytes,
        )
    }

    /// Atomically persists a verified guest WebAssembly module with source, origin URL, and installing native host version.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Version string of the guest module.
    /// - `&str` - Verified lowercase SHA-256 hex digest.
    /// - `&str` - Verified HMAC-SHA256 release signature (empty if unsigned).
    /// - `(&str, &str, &str)` - Source tag, originating repository slug or proxy URL, and active native host binary version.
    /// - `&[u8]` - Raw WebAssembly binary bytes.
    ///
    /// # Returns
    ///
    /// - `Result<GuestPersistenceMetadata, GuestRuntimeError>` - Updated persisted metadata.
    pub(crate) fn record_active_with_source_and_host(
        &self,
        version: &str,
        sha256: &str,
        signature: &str,
        origin: (&str, &str, &str),
        wasm_bytes: &[u8],
    ) -> Result<GuestPersistenceMetadata, GuestRuntimeError> {
        let (source, source_url, host_version): (&str, &str, &str) = origin;
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&Self, &str, &str, &str, &str, &str, &str, &[u8]) = (
                self,
                version,
                sha256,
                signature,
                source,
                source_url,
                host_version,
                wasm_bytes,
            );
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut meta: GuestPersistenceMetadata = self.load_metadata()?.unwrap_or_default();
            let active_path: PathBuf = self.active_wasm_path();
            let version_path: PathBuf = self.version_wasm_path(sha256);
            let normalized_source: String = if source.trim().is_empty() {
                GUEST_SOURCE_LOCAL.to_string()
            } else {
                source.trim().to_string()
            };
            let normalized_url: String = source_url.trim().to_string();
            let normalized_host_ver: String = host_version.trim().to_string();
            let installed_at_ms: u64 = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|dur: Duration| dur.as_millis() as u64)
                .unwrap_or(0);
            Self::write_file_atomic(&version_path, wasm_bytes)?;
            let same_active: bool = meta.active_sha256 == sha256 && active_path.exists();
            if !same_active {
                if !meta.active_sha256.is_empty()
                    && meta.active_sha256 != sha256
                    && !meta
                        .quarantined_sha256s
                        .iter()
                        .any(|h: &String| h == &meta.active_sha256)
                    && active_path.exists()
                    && let Ok(prev_bytes) = fs::read(&active_path)
                    && sha256_hex(&prev_bytes) == meta.active_sha256
                {
                    Self::write_file_atomic(&self.lkg_wasm_path(), &prev_bytes)?;
                    let prev_ver_path: PathBuf = self.version_wasm_path(&meta.active_sha256);
                    if !prev_ver_path.exists() {
                        let _: Result<(), GuestRuntimeError> =
                            Self::write_file_atomic(&prev_ver_path, &prev_bytes);
                    }
                    meta.lkg_version = Some(meta.active_version.clone());
                    meta.lkg_sha256 = Some(meta.active_sha256.clone());
                    meta.lkg_signature = Some(meta.active_signature.clone());
                }
                Self::write_file_atomic(&active_path, wasm_bytes)?;
            }
            meta.quarantined_sha256s
                .retain(|item: &String| item != sha256);
            meta.active_version = version.to_string();
            meta.active_sha256 = sha256.to_string();
            if !signature.is_empty() || !same_active {
                meta.active_signature = signature.to_string();
            }
            meta.active_source = normalized_source.clone();
            meta.active_source_url = normalized_url.clone();
            if !normalized_host_ver.is_empty() || !same_active {
                meta.installed_host_version = normalized_host_ver;
            }
            if !same_active {
                meta.boot_attempts = 0;
                meta.health_confirmed = false;
            }
            meta.history
                .retain(|item: &GuestVersionHistoryEntry| item.sha256 != sha256);
            for item in meta.history.iter_mut() {
                item.active = false;
            }
            let mut entry: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
                version.to_string(),
                sha256.to_string(),
                normalized_source,
                normalized_url,
                wasm_bytes.len() as u64,
                installed_at_ms,
                true,
            );
            let _: &mut GuestVersionHistoryEntry = entry.set_signature(signature.to_string());
            meta.history.insert(0, entry);
            if meta.history.len() > GUEST_VERSION_HISTORY_CAP {
                meta.history.truncate(GUEST_VERSION_HISTORY_CAP);
            }
            self.save_metadata(&meta)?;
            Ok(meta)
        }
    }

    /// Persists a newly committed active guest WASM bundle, promoting the previous active bundle to `lkg-app.wasm`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - New active version string.
    /// - `&str` - Verified lowercase SHA-256 hex digest of `wasm_bytes`.
    /// - `&str` - Optional release signature string (empty if unsigned).
    /// - `&[u8]` - Raw WebAssembly binary bytes.
    ///
    /// # Returns
    ///
    /// - `Result<GuestPersistenceMetadata, GuestRuntimeError>` - Updated persisted metadata.
    pub fn record_active(
        &self,
        version: &str,
        sha256: &str,
        signature: &str,
        wasm_bytes: &[u8],
    ) -> Result<GuestPersistenceMetadata, GuestRuntimeError> {
        self.record_active_with_source(
            version,
            sha256,
            signature,
            GUEST_SOURCE_LOCAL,
            "",
            wasm_bytes,
        )
    }

    /// Lists all persisted historical guest WASM versions in newest-first order with accurate `active` markers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<GuestVersionHistoryEntry>, GuestRuntimeError>` - Ordered installed version history.
    pub fn list_versions(&self) -> Result<Vec<GuestVersionHistoryEntry>, GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: &Self = self;
            Ok(Vec::new())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(meta) = self.load_metadata()? else {
                return Ok(Vec::new());
            };
            let active_sha: &str = meta.active_sha256.as_str();
            let mut entries: Vec<GuestVersionHistoryEntry> = meta.history;
            if entries.is_empty() && !active_sha.is_empty() && !meta.active_version.is_empty() {
                let size_bytes: u64 = fs::metadata(self.active_wasm_path())
                    .map(|m: fs::Metadata| m.len())
                    .unwrap_or(0);
                let src: String = if meta.active_source.is_empty() {
                    GUEST_SOURCE_LOCAL.to_string()
                } else {
                    meta.active_source.clone()
                };
                let mut entry: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
                    meta.active_version.clone(),
                    meta.active_sha256.clone(),
                    src,
                    meta.active_source_url.clone(),
                    size_bytes,
                    0,
                    true,
                );
                let _: &mut GuestVersionHistoryEntry =
                    entry.set_signature(meta.active_signature.clone());
                entries.push(entry);
            } else {
                for entry in entries.iter_mut() {
                    entry.active = !active_sha.is_empty() && entry.sha256 == active_sha;
                }
            }
            Ok(entries)
        }
    }

    /// Loads and SHA-256-verifies raw `.wasm` bytes for a historical version identified by `sha256`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Lowercase SHA-256 hex digest of the requested historical version.
    ///
    /// # Returns
    ///
    /// - `Result<Option<(GuestVersionHistoryEntry, Vec<u8>)>, GuestRuntimeError>` - Verified entry and `.wasm` bytes when present on disk.
    pub fn load_version_bytes(
        &self,
        sha256: &str,
    ) -> Result<Option<(GuestVersionHistoryEntry, Vec<u8>)>, GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&Self, &str) = (self, sha256);
            Ok(None)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let target_sha: &str = sha256.trim();
            if target_sha.is_empty() {
                return Ok(None);
            }
            let versions: Vec<GuestVersionHistoryEntry> = self.list_versions()?;
            let entry: GuestVersionHistoryEntry = versions
                .into_iter()
                .find(|item: &GuestVersionHistoryEntry| item.sha256 == target_sha)
                .unwrap_or_else(|| {
                    GuestVersionHistoryEntry::new(
                        String::new(),
                        target_sha.to_string(),
                        GUEST_SOURCE_LOCAL.to_string(),
                        String::new(),
                        0,
                        0,
                        false,
                    )
                });
            let candidates: [PathBuf; 3] = [
                self.version_wasm_path(target_sha),
                self.active_wasm_path(),
                self.lkg_wasm_path(),
            ];
            for path in candidates.iter() {
                if !path.exists() {
                    continue;
                }
                let Ok(bytes) = fs::read(path) else {
                    continue;
                };
                if constant_time_eq(sha256_hex(&bytes).as_bytes(), target_sha.as_bytes()) {
                    return Ok(Some((entry, bytes)));
                }
            }
            Ok(None)
        }
    }

    /// Switches the persisted active hot-app selection to an already-installed version without quarantining or reordering history entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Restored application version string.
    /// - `&str` - Verified lowercase SHA-256 hex digest of the restored version.
    /// - `&str` - Optional verified release HMAC-SHA256 signature.
    /// - `&str` - Download source tag (`"github"`, `"proxy"`, or `"local"`).
    /// - `&str` - Originating repository slug or proxy server URL.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - Persistence update result.
    pub(crate) fn set_active_version_without_quarantine(
        &self,
        version: &str,
        sha256: &str,
        signature: &str,
        source: &str,
        source_url: &str,
    ) -> Result<(), GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&Self, &str, &str, &str, &str, &str) =
                (self, version, sha256, signature, source, source_url);
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(mut meta) = self.load_metadata()? else {
                return Ok(());
            };
            if let Some((_, bytes)) = self.load_version_bytes(sha256)? {
                Self::write_file_atomic(&self.active_wasm_path(), &bytes)?;
            }
            meta.active_version = version.to_string();
            meta.active_sha256 = sha256.to_string();
            meta.active_signature = signature.to_string();
            meta.active_source = source.to_string();
            meta.active_source_url = source_url.to_string();
            meta.boot_attempts = 0;
            meta.health_confirmed = true;
            for item in meta.history.iter_mut() {
                item.active = !sha256.is_empty() && item.sha256 == sha256;
            }
            self.save_metadata(&meta)?;
            Ok(())
        }
    }

    /// Clears the active persisted hot-app selection while preserving historical `.wasm` archives in `versions/` so users can switch back later.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - Persistence update result.
    pub fn clear_active_selection(&self) -> Result<(), GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: &Self = self;
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let active_path: PathBuf = self.active_wasm_path();
            if active_path.exists() {
                let _: Result<(), io::Error> = fs::remove_file(&active_path);
            }
            if let Some(mut meta) = self.load_metadata()? {
                meta.active_version.clear();
                meta.active_sha256.clear();
                meta.active_signature.clear();
                meta.active_source.clear();
                meta.active_source_url.clear();
                meta.boot_attempts = 0;
                meta.health_confirmed = false;
                for item in meta.history.iter_mut() {
                    item.active = false;
                }
                self.save_metadata(&meta)?;
            }
            Ok(())
        }
    }

    /// Marks the persisted active bundle as healthy after observing `GUEST_HEALTH_CONFIRM_FRAMES` clean frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Active module SHA-256 hex digest.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - Persistence result.
    pub fn confirm_healthy(&self, active_sha256: &str) -> Result<(), GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&Self, &str) = (self, active_sha256);
            Ok(())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(mut meta) = self.load_metadata()? else {
                return Ok(());
            };
            if meta.active_sha256 == active_sha256 {
                meta.boot_attempts = 0;
                meta.health_confirmed = true;
                self.save_metadata(&meta)?;
            }
            Ok(())
        }
    }

    /// Permanently quarantines `bad_sha256` and promotes valid `lkg-app.wasm` back to `active-app.wasm` when available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Faulty module SHA-256 hex digest to quarantine.
    ///
    /// # Returns
    ///
    /// - `Result<GuestPersistenceMetadata, GuestRuntimeError>` - Updated persisted metadata.
    pub fn quarantine_and_rollback(
        &self,
        bad_sha256: &str,
    ) -> Result<GuestPersistenceMetadata, GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&Self, &str) = (self, bad_sha256);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut meta: GuestPersistenceMetadata = self.load_metadata()?.unwrap_or_default();
            if !bad_sha256.is_empty()
                && !meta
                    .quarantined_sha256s
                    .iter()
                    .any(|item: &String| item == bad_sha256)
            {
                meta.quarantined_sha256s.push(bad_sha256.to_string());
            }
            let lkg_path: PathBuf = self.lkg_wasm_path();
            let mut promoted_lkg: bool = false;
            if let (Some(lkg_ver), Some(lkg_hash)) =
                (meta.lkg_version.clone(), meta.lkg_sha256.clone())
                && !meta
                    .quarantined_sha256s
                    .iter()
                    .any(|item: &String| item == &lkg_hash)
                && lkg_path.exists()
                && let Ok(lkg_bytes) = fs::read(&lkg_path)
                && sha256_hex(&lkg_bytes) == lkg_hash
            {
                Self::write_file_atomic(&self.active_wasm_path(), &lkg_bytes)?;
                meta.active_version = lkg_ver;
                meta.active_sha256 = lkg_hash;
                meta.active_signature = meta.lkg_signature.clone().unwrap_or_default();
                meta.boot_attempts = 0;
                meta.health_confirmed = true;
                promoted_lkg = true;
            }
            if !promoted_lkg {
                meta.active_version.clear();
                meta.active_sha256.clear();
                meta.active_signature.clear();
                meta.boot_attempts = 0;
                meta.health_confirmed = false;
                let active_path: PathBuf = self.active_wasm_path();
                if active_path.exists() {
                    let _: Result<(), io::Error> = fs::remove_file(&active_path);
                }
            }
            Self::sync_history_active_flags(&mut meta);
            self.save_metadata(&meta)?;
            Ok(meta)
        }
    }

    /// Evaluates cold-start boot policy with an explicit `auto_rollback` flag (default policy keeps the pinned active version without automatic retirement or rollback).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Built-in application version bundled inside the native binary.
    /// - `Option<&[u8]>` - Optional trusted HMAC-SHA256 verification key.
    /// - `bool` - When `true`, enables semver auto-retirement and crash-loop quarantine rollback; when `false`, preserves the pinned active version.
    ///
    /// # Returns
    ///
    /// - `Result<GuestBootDecision, GuestRuntimeError>` - Deterministic cold-start boot decision.
    pub fn prepare_cold_start_with_policy(
        &self,
        builtin_version: &str,
        verify_key: Option<&[u8]>,
        auto_rollback: bool,
    ) -> Result<GuestBootDecision, GuestRuntimeError> {
        #[cfg(target_arch = "wasm32")]
        {
            let _: (&Self, &str, Option<&[u8]>, bool) =
                (self, builtin_version, verify_key, auto_rollback);
            Ok(GuestBootDecision::UseBuiltin)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(mut meta) = self.load_metadata()? else {
                return Ok(GuestBootDecision::UseBuiltin);
            };
            if meta.active_version.is_empty() || meta.active_sha256.is_empty() {
                return Ok(GuestBootDecision::UseBuiltin);
            }
            if Self::should_retire_for_builtin(&meta, builtin_version) {
                meta.active_version.clear();
                meta.active_sha256.clear();
                meta.active_signature.clear();
                meta.installed_host_version.clear();
                meta.boot_attempts = 0;
                meta.health_confirmed = false;
                Self::sync_history_active_flags(&mut meta);
                let active_path: PathBuf = self.active_wasm_path();
                if active_path.exists() {
                    let _: Result<(), io::Error> = fs::remove_file(&active_path);
                }
                self.save_metadata(&meta)?;
                return Ok(GuestBootDecision::UseBuiltin);
            }
            let is_quarantined: bool = auto_rollback
                && meta
                    .quarantined_sha256s
                    .iter()
                    .any(|item: &String| item == &meta.active_sha256);
            let exceeded_boots: bool = auto_rollback
                && !meta.health_confirmed
                && meta.boot_attempts >= GUEST_MAX_BOOT_ATTEMPTS;
            let active_path: PathBuf = self.active_wasm_path();
            let active_bytes_opt: Option<Vec<u8>> = if !is_quarantined && !exceeded_boots {
                match fs::read(&active_path) {
                    Ok(bytes) => {
                        let hash_ok: bool = constant_time_eq(
                            sha256_hex(&bytes).as_bytes(),
                            meta.active_sha256.as_bytes(),
                        );
                        let sig_ok: bool = match verify_key {
                            Some(key) => {
                                verify_release_signature(&bytes, &meta.active_signature, key)
                            }
                            None => true,
                        };
                        if hash_ok && sig_ok { Some(bytes) } else { None }
                    }
                    Err(_) => None,
                }
            } else {
                None
            };
            if let Some(wasm_bytes) = active_bytes_opt {
                if auto_rollback && !meta.health_confirmed {
                    meta.boot_attempts = meta.boot_attempts.saturating_add(1);
                    self.save_metadata(&meta)?;
                }
                return Ok(GuestBootDecision::LoadActive {
                    version: meta.active_version,
                    sha256: meta.active_sha256,
                    signature: meta.active_signature,
                    wasm_bytes,
                });
            }
            if !auto_rollback {
                return Ok(GuestBootDecision::UseBuiltin);
            }
            let bad_sha256: String = meta.active_sha256.clone();
            let updated: GuestPersistenceMetadata = self.quarantine_and_rollback(&bad_sha256)?;
            if !updated.active_version.is_empty()
                && !updated.active_sha256.is_empty()
                && !Self::should_retire_for_builtin(&updated, builtin_version)
                && let Ok(lkg_bytes) = fs::read(self.active_wasm_path())
                && constant_time_eq(
                    sha256_hex(&lkg_bytes).as_bytes(),
                    updated.active_sha256.as_bytes(),
                )
            {
                let lkg_sig_ok: bool = match verify_key {
                    Some(key) => {
                        verify_release_signature(&lkg_bytes, &updated.active_signature, key)
                    }
                    None => true,
                };
                if lkg_sig_ok {
                    return Ok(GuestBootDecision::LoadLkg {
                        version: updated.active_version,
                        sha256: updated.active_sha256,
                        signature: updated.active_signature,
                        wasm_bytes: lkg_bytes,
                        quarantined_sha256: Some(bad_sha256),
                    });
                }
            }
            Ok(GuestBootDecision::UseBuiltin)
        }
    }

    /// Evaluates whether a persisted guest entry should be retired in favor of the compiled-in `builtin_version`.
    ///
    /// # Arguments
    ///
    /// - `&GuestPersistenceMetadata` - Persisted guest metadata.
    /// - `&str` - Compiled-in native binary version.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the persisted guest is superseded by the compiled-in native binary.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    fn should_retire_for_builtin(meta: &GuestPersistenceMetadata, builtin_version: &str) -> bool {
        if meta.active_source == GUEST_SOURCE_PROXY {
            let installed: &str = meta.installed_host_version.trim();
            let current: &str = builtin_version.trim();
            return !installed.is_empty() && !current.is_empty() && installed != current;
        }
        Self::is_version_at_least(builtin_version, &meta.active_version)
    }

    /// Evaluates cold-start boot policy preserving the pinned active version without automatic version rollback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Built-in application version bundled inside the native binary.
    /// - `Option<&[u8]>` - Optional trusted HMAC-SHA256 verification key.
    ///
    /// # Returns
    ///
    /// - `Result<GuestBootDecision, GuestRuntimeError>` - Deterministic cold-start boot decision.
    pub fn prepare_cold_start(
        &self,
        builtin_version: &str,
        verify_key: Option<&[u8]>,
    ) -> Result<GuestBootDecision, GuestRuntimeError> {
        self.prepare_cold_start_with_policy(builtin_version, verify_key, false)
    }
}

/// Verification and eager compilation helpers for `StagedGuestModule`.
impl StagedGuestModule {
    /// Attaches explicit download source metadata to this compiled `StagedGuestModule`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Compiled staged module.
    /// - `String` - Download source tag (`"github"`, `"proxy"`, or `"local"`).
    /// - `String` - Originating repository slug or proxy server URL.
    ///
    /// # Returns
    ///
    /// - `Self` - Staged module annotated with source metadata.
    #[must_use]
    pub fn with_source(mut self, source: String, source_url: String) -> Self {
        let normalized_source: String = if source.trim().is_empty() {
            GUEST_SOURCE_LOCAL.to_string()
        } else {
            source.trim().to_string()
        };
        let Self {
            source: src_field,
            source_url: url_field,
            ..
        } = &mut self;
        *src_field = normalized_source;
        *url_field = source_url.trim().to_string();
        self
    }

    /// Verifies size, SHA-256 digest, quarantine list, optional HMAC-SHA256 signature, and eagerly compiles `wasm_bytes`.
    ///
    /// # Arguments
    ///
    /// - `Vec<u8>` - Candidate raw WebAssembly module bytes.
    /// - `String` - Candidate application version string.
    /// - `Option<&str>` - Optional expected lowercase SHA-256 hex digest.
    /// - `Option<&str>` - Optional release HMAC-SHA256 signature string.
    /// - `Option<&[u8]>` - Optional trusted verification key bytes.
    /// - `&HashSet<String>` - Quarantined SHA-256 digest set.
    /// - `&GuestRuntimeConfig` - Active size and sandbox configuration.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestRuntimeError>` - Verified, pre-compiled staged guest module.
    pub fn compile(
        wasm_bytes: Vec<u8>,
        version: String,
        expected_sha256: Option<&str>,
        signature: Option<&str>,
        verify_key: Option<&[u8]>,
        quarantined: &HashSet<String>,
        config: &GuestRuntimeConfig,
    ) -> Result<Self, GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (Vec<u8>, String) = (wasm_bytes, version);
            let _: (Option<&str>, Option<&str>, Option<&[u8]>) =
                (expected_sha256, signature, verify_key);
            let _: (&HashSet<String>, &GuestRuntimeConfig) = (quarantined, config);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            if wasm_bytes.len() > config.max_wasm_bytes {
                return Err(GuestRuntimeError::BinaryTooLarge {
                    actual: wasm_bytes.len(),
                    limit: config.max_wasm_bytes,
                });
            }
            let actual_sha256: String = sha256_hex(&wasm_bytes);
            if let Some(expected) = expected_sha256
                && !constant_time_eq(actual_sha256.as_bytes(), expected.as_bytes())
            {
                return Err(GuestRuntimeError::ChecksumMismatch {
                    expected: expected.to_string(),
                    actual: actual_sha256,
                });
            }
            if quarantined.contains(&actual_sha256) {
                return Err(GuestRuntimeError::QuarantinedHash(actual_sha256));
            }
            if let Some(key) = verify_key {
                let sig_str: &str = signature.unwrap_or("");
                if !verify_release_signature(&wasm_bytes, sig_str, key) {
                    return Err(GuestRuntimeError::InvalidSignature);
                }
            }
            let sig_owned: String = signature.unwrap_or("").to_string();
            #[cfg(not(target_arch = "wasm32"))]
            {
                let mut wasmi_cfg: wasmi::Config = wasmi::Config::default();
                wasmi_cfg
                    .consume_fuel(true)
                    .compilation_mode(wasmi::CompilationMode::Eager)
                    .wasm_bulk_memory(true)
                    .wasm_multi_value(true)
                    .wasm_sign_extension(true)
                    .wasm_saturating_float_to_int(true)
                    .wasm_mutable_global(true)
                    .wasm_simd(true);
                let engine: wasmi::Engine = wasmi::Engine::new(&wasmi_cfg);
                let module: wasmi::Module = match wasmi::Module::new(&engine, &wasm_bytes) {
                    Ok(compiled) => compiled,
                    Err(err) => return Err(GuestRuntimeError::CompileFailed(err.to_string())),
                };
                Ok(Self {
                    version,
                    sha256: actual_sha256,
                    signature: sig_owned,
                    source: GUEST_SOURCE_LOCAL.to_string(),
                    source_url: String::new(),
                    wasm_bytes,
                    engine,
                    module,
                })
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            {
                let js_bytes: Uint8Array = Uint8Array::from(wasm_bytes.as_slice());
                let web_module: WebAssembly::Module =
                    match WebAssembly::Module::new(&js_bytes.into()) {
                        Ok(compiled) => compiled,
                        Err(err) => {
                            return Err(GuestRuntimeError::CompileFailed(format!("{err:?}")));
                        }
                    };
                Ok(Self {
                    version,
                    sha256: actual_sha256,
                    signature: sig_owned,
                    source: GUEST_SOURCE_LOCAL.to_string(),
                    source_url: String::new(),
                    wasm_bytes,
                    web_module,
                })
            }
        }
    }

    /// Returns the candidate application version string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Staged module reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Version string.
    #[must_use]
    pub fn get_version(&self) -> &str {
        &self.version
    }

    /// Returns the verified lowercase SHA-256 hex digest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Staged module reference.
    ///
    /// # Returns
    ///
    /// - `&str` - SHA-256 hex digest.
    #[must_use]
    pub fn get_sha256(&self) -> &str {
        &self.sha256
    }

    /// Returns the verified raw WebAssembly binary bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Staged module reference.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Raw `.wasm` byte slice.
    #[must_use]
    pub fn get_wasm_bytes(&self) -> &[u8] {
        &self.wasm_bytes
    }

    /// Returns the download source tag (`"github"`, `"proxy"`, or `"local"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Staged module reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Download source tag.
    #[must_use]
    pub fn get_source(&self) -> &str {
        &self.source
    }

    /// Returns the originating repository slug or update server URL.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Staged module reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Originating source URL or repository slug.
    #[must_use]
    pub fn get_source_url(&self) -> &str {
        &self.source_url
    }
}

/// Sandboxed Guest ABI v2 execution runtime for native (`wasmi 2.0.6`), Web (`WebAssembly.Instance`), and guest stubs.
impl GuestAppRuntime {
    /// Checks linear memory `(ptr, len)` bounds without integer overflow.
    ///
    /// # Arguments
    ///
    /// - `usize` - Total linear memory byte size.
    /// - `u32` - Start byte offset.
    /// - `u32` - Requested byte length.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, usize)>` - Valid `(start, end)` slice bounds.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    fn checked_mem_range(mem_len: usize, ptr: u32, len: u32) -> Option<(usize, usize)> {
        let start: usize = ptr as usize;
        let end: usize = start.checked_add(len as usize)?;
        if end <= mem_len {
            Some((start, end))
        } else {
            None
        }
    }

    /// Resolves guest linear memory inside a native `wasmi` host import callback.
    ///
    /// # Arguments
    ///
    /// - `&wasmi::Caller<'_, GuestStoreState>` - Active host callback caller context.
    ///
    /// # Returns
    ///
    /// - `Option<wasmi::Memory>` - Exported guest linear memory handle.
    #[cfg(not(target_arch = "wasm32"))]
    fn caller_memory(caller: &wasmi::Caller<'_, GuestStoreState>) -> Option<wasmi::Memory> {
        if let Some(mem) = caller.data().memory {
            return Some(mem);
        }
        caller
            .get_export(GUEST_EXPORT_MEMORY)
            .and_then(wasmi::Extern::into_memory)
    }

    /// Extracts a concise human-readable panic message and source location from a captured guest error log line.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw error or `[EUV_PANIC_FORENSICS_JSON]` log line emitted by the guest.
    ///
    /// # Returns
    ///
    /// - `String` - Concise bounded panic diagnostic summary.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    fn extract_guest_panic_detail(raw_log: &str) -> String {
        let trimmed: &str = raw_log.trim();
        let detail: String = if let Some(rest) = trimmed.strip_prefix(PANIC_FORENSICS_STDERR_PREFIX)
        {
            let json_tail: &str = rest.trim();
            if let Ok(rec) = from_str::<PanicForensicsRecord>(json_tail) {
                let msg: &str = rec.get_message().trim();
                let file: &str = rec.get_location_file().trim();
                let line: u32 = rec.get_location_line();
                let col: u32 = rec.get_location_col();
                if !file.is_empty() && line > 0 {
                    format!("{msg} ({file}:{line}:{col})")
                } else if !file.is_empty() {
                    format!("{msg} ({file})")
                } else if !msg.is_empty() {
                    msg.to_string()
                } else {
                    trimmed.to_string()
                }
            } else if let Ok(val) = from_str::<Value>(json_tail) {
                let msg: &str = val
                    .get(GUEST_PANIC_JSON_KEY_MESSAGE)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                let file: &str = val
                    .get(GUEST_PANIC_JSON_KEY_FILE)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                let line: u64 = val
                    .get(GUEST_PANIC_JSON_KEY_LINE)
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                let col: u64 = val
                    .get(GUEST_PANIC_JSON_KEY_COL)
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                if !msg.is_empty() && !file.is_empty() && line > 0 {
                    format!("{msg} ({file}:{line}:{col})")
                } else if !msg.is_empty() {
                    msg.to_string()
                } else {
                    trimmed.to_string()
                }
            } else {
                trimmed.to_string()
            }
        } else {
            trimmed.to_string()
        };
        SafeSync::utf8_prefix(&detail, GUEST_PANIC_DIAG_MAX_BYTES).to_string()
    }

    /// Formats a trap message, appending captured guest panic forensics when present.
    ///
    /// # Arguments
    ///
    /// - `&str` - Base runtime trap message.
    /// - `Option<&str>` - Optional captured guest error or panic forensics line.
    ///
    /// # Returns
    ///
    /// - `String` - Enriched diagnostic trap message.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    fn format_trap_message(base_message: &str, captured_log: Option<&str>) -> String {
        if let Some(raw) = captured_log {
            let trimmed: &str = raw.trim();
            if !trimmed.is_empty() {
                let detail: String = Self::extract_guest_panic_detail(trimmed);
                return format!("{base_message} | guest panic: {detail}");
            }
        }
        base_message.to_string()
    }

    /// Classifies a `wasmi` call error into `OutOfFuel` or `Trap`, enriching traps with captured guest panic forensics.
    ///
    /// # Arguments
    ///
    /// - `&'static str` - Exported guest function name.
    /// - `wasmi::Error` - Underlying `wasmi` execution error.
    /// - `Option<&str>` - Optional captured guest error or panic forensics line.
    ///
    /// # Returns
    ///
    /// - `GuestRuntimeError` - Classified runtime error.
    #[cfg(not(target_arch = "wasm32"))]
    fn classify_wasmi_error(
        function: &'static str,
        err: wasmi::Error,
        captured_log: Option<&str>,
    ) -> GuestRuntimeError {
        if err.as_trap_code() == Some(wasmi::TrapCode::OutOfFuel) {
            return GuestRuntimeError::OutOfFuel { function };
        }
        let base_msg: String = err.to_string();
        let message: String = Self::format_trap_message(&base_msg, captured_log);
        if captured_log.is_some() {
            let mut err_stream: io::Stderr = stderr();
            let _: io::Result<()> =
                writeln!(err_stream, "guest WASM trap in '{function}': {message}");
        }
        GuestRuntimeError::Trap { function, message }
    }

    /// Converts a `wasmi` linker registration result into `GuestRuntimeError::InstantiationFailed`.
    ///
    /// # Arguments
    ///
    /// - `Result<T, E>` - Linker registration result.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - Normalized registration outcome.
    #[cfg(not(target_arch = "wasm32"))]
    fn map_link_err<T, E>(res: Result<T, E>) -> Result<(), GuestRuntimeError>
    where
        E: fmt::Display,
    {
        match res {
            Ok(_) => Ok(()),
            Err(err) => Err(GuestRuntimeError::InstantiationFailed(err.to_string())),
        }
    }

    /// Registers all 23 `"euv_host"` platform import functions on `linker`.
    ///
    /// # Arguments
    ///
    /// - `&mut wasmi::Linker<GuestStoreState>` - Mutable `wasmi` linker.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - Linker registration result.
    #[cfg(not(target_arch = "wasm32"))]
    fn register_native_host_imports(
        linker: &mut wasmi::Linker<GuestStoreState>,
    ) -> Result<(), GuestRuntimeError> {
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_NOW_UNIX_MS,
            |mut caller: wasmi::Caller<'_, GuestStoreState>| -> u64 {
                caller.data_mut().bridge.now_unix_ms()
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_NOW_MONOTONIC_NS,
            |mut caller: wasmi::Caller<'_, GuestStoreState>| -> u64 {
                caller.data_mut().bridge.now_monotonic_ns()
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_RANDOM_FILL,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u32 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 1;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 1;
                };
                state.bridge.random_fill(&mut bytes[start..end])
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_LOG,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, level: u32, ptr: u32, len: u32| {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                if let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len)
                    && let Ok(text) = from_utf8(&bytes[start..end])
                {
                    if level >= GUEST_LOG_LEVEL_ERROR
                        || text.starts_with(PANIC_FORENSICS_STDERR_PREFIX)
                    {
                        state.last_error_log = Some(text.to_string());
                    }
                    state.bridge.log(level, text);
                }
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_MEASURE_TEXT,
            |mut caller: wasmi::Caller<'_, GuestStoreState>,
             text_ptr: u32,
             text_len: u32,
             style_ptr: u32,
             style_len: u32,
             max_w: f32,
             out_w_ptr: u32,
             out_h_ptr: u32|
             -> u32 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 1;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let mem_len: usize = bytes.len();
                let Some((ts, te)) = Self::checked_mem_range(mem_len, text_ptr, text_len) else {
                    return 1;
                };
                let Some((ss, se)) = Self::checked_mem_range(mem_len, style_ptr, style_len) else {
                    return 1;
                };
                let Some((ws, we)) = Self::checked_mem_range(mem_len, out_w_ptr, 4) else {
                    return 1;
                };
                let Some((hs, he)) = Self::checked_mem_range(mem_len, out_h_ptr, 4) else {
                    return 1;
                };
                let Ok(text) = from_utf8(&bytes[ts..te]) else {
                    return 1;
                };
                let Ok(style) = DisplayListWireCodec::decode_text_style(&bytes[ss..se]) else {
                    return 1;
                };
                let measured: Size = state.bridge.measure_text(text, &style, max_w);
                bytes[ws..we].copy_from_slice(&measured.get_width().to_bits().to_le_bytes());
                bytes[hs..he].copy_from_slice(&measured.get_height().to_bits().to_le_bytes());
                0
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_SET_CURSOR,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, cursor_code: u32| {
                caller.data_mut().bridge.set_cursor(cursor_code);
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_SET_IME_RECT,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, x: f32, y: f32, w: f32, h: f32| {
                if x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite() {
                    caller.data_mut().bridge.set_ime_rect(Rect::new(x, y, w, h));
                }
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_PUSH_WINDOW_COMMAND,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u32 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 1;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 1;
                };
                state.bridge.push_window_command(&bytes[start..end])
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_REQUEST_FRAME_WAKEUP,
            |mut caller: wasmi::Caller<'_, GuestStoreState>| {
                caller.data_mut().bridge.request_frame_wakeup();
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_HTTP_START,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u64 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 0;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 0;
                };
                state.bridge.http_start(&bytes[start..end])
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_HTTP_CANCEL,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, req_id: u64| {
                caller.data_mut().bridge.http_cancel(req_id);
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_STORAGE_OP,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u64 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 0;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 0;
                };
                state.bridge.storage_op(&bytes[start..end])
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_FS_OP,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u64 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 0;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 0;
                };
                state.bridge.fs_op(&bytes[start..end])
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_EXEC_START,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u64 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 0;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 0;
                };
                state.bridge.exec_start(&bytes[start..end])
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_EXEC_CANCEL,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, proc_id: u64| {
                caller.data_mut().bridge.exec_cancel(proc_id);
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_AUDIO_OP,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u64 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 0;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 0;
                };
                state.bridge.audio_op(&bytes[start..end])
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_CLIPBOARD_WRITE,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u32 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 1;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 1;
                };
                let Ok(text) = from_utf8(&bytes[start..end]) else {
                    return 1;
                };
                state.bridge.clipboard_write(text)
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_CLIPBOARD_READ,
            |mut caller: wasmi::Caller<'_, GuestStoreState>| -> u64 {
                caller.data_mut().bridge.clipboard_read()
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_OPEN_EXTERNAL_URL,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u32 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 1;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 1;
                };
                let Ok(url) = from_utf8(&bytes[start..end]) else {
                    return 1;
                };
                state.bridge.open_external_url(url)
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_NOTIFY,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, ptr: u32, len: u32| -> u32 {
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 1;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 1;
                };
                state.bridge.notify(&bytes[start..end])
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_HAPTIC,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, kind: u32| {
                caller.data_mut().bridge.haptic(kind);
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_REGISTER_IMAGE,
            |mut caller: wasmi::Caller<'_, GuestStoreState>,
             width: u32,
             height: u32,
             ptr: u32,
             len: u32|
             -> u64 {
                if (len as usize) > DISPLAY_LIST_MAX_IMAGE_BYTES {
                    return 0;
                }
                let Some(mem) = Self::caller_memory(&caller) else {
                    return 0;
                };
                let (bytes, state): (&mut [u8], &mut GuestStoreState) =
                    mem.data_and_store_mut(&mut caller);
                let Some((start, end)) = Self::checked_mem_range(bytes.len(), ptr, len) else {
                    return 0;
                };
                let rgba: Vec<u8> = bytes[start..end].to_vec();
                state.bridge.register_image(width, height, rgba)
            },
        ))?;
        Self::map_link_err(linker.func_wrap(
            GUEST_HOST_IMPORT_MODULE,
            GUEST_IMPORT_RELEASE_IMAGE,
            |mut caller: wasmi::Caller<'_, GuestStoreState>, image_id: u64| {
                caller.data_mut().bridge.release_image(image_id);
            },
        ))?;
        Ok(())
    }

    /// Reads an exported JS function from a Web `WebAssembly.Instance`.
    ///
    /// # Arguments
    ///
    /// - `&WebAssembly::Instance` - Browser WebAssembly instance.
    /// - `&'static str` - Export symbol name.
    ///
    /// # Returns
    ///
    /// - `Result<Function, GuestRuntimeError>` - Resolved JS function handle.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    fn web_export_fn(
        instance: &WebAssembly::Instance,
        name: &'static str,
    ) -> Result<Function, GuestRuntimeError> {
        let exports: Object = instance.exports();
        let value: JsValue = match Reflect::get(&exports, &JsValue::from_str(name)) {
            Ok(val) => val,
            Err(_) => return Err(GuestRuntimeError::MissingExport(name)),
        };
        value
            .dyn_into::<Function>()
            .map_err(|_err: JsValue| GuestRuntimeError::MissingExport(name))
    }

    /// Reads a byte range from a Web `WebAssembly.Memory` into a newly allocated `Vec<u8>`.
    ///
    /// # Arguments
    ///
    /// - `&WebAssembly::Memory` - Browser linear memory.
    /// - `u32` - Start byte offset.
    /// - `u32` - Byte length.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, GuestRuntimeError>` - Copied linear memory bytes.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    fn web_read_mem(
        memory: &WebAssembly::Memory,
        ptr: u32,
        len: u32,
    ) -> Result<Vec<u8>, GuestRuntimeError> {
        let full: Uint8Array = Uint8Array::new(&memory.buffer());
        let total: usize = full.length() as usize;
        if Self::checked_mem_range(total, ptr, len).is_none() {
            return Err(GuestRuntimeError::MemoryOutOfBounds { ptr, len });
        }
        let view: Uint8Array =
            Uint8Array::new_with_byte_offset_and_length(&memory.buffer(), ptr, len);
        let mut out: Vec<u8> = vec![0u8; len as usize];
        view.copy_to(&mut out);
        Ok(out)
    }

    /// Writes `data` into a Web `WebAssembly.Memory` at byte offset `ptr`.
    ///
    /// # Arguments
    ///
    /// - `&WebAssembly::Memory` - Browser linear memory.
    /// - `u32` - Start byte offset.
    /// - `&[u8]` - Source bytes.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - Bounds-checked write result.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    fn web_write_mem(
        memory: &WebAssembly::Memory,
        ptr: u32,
        data: &[u8],
    ) -> Result<(), GuestRuntimeError> {
        let len: u32 = match u32::try_from(data.len()) {
            Ok(value) => value,
            Err(_) => {
                return Err(GuestRuntimeError::MemoryOutOfBounds { ptr, len: u32::MAX });
            }
        };
        let full: Uint8Array = Uint8Array::new(&memory.buffer());
        let total: usize = full.length() as usize;
        if Self::checked_mem_range(total, ptr, len).is_none() {
            return Err(GuestRuntimeError::MemoryOutOfBounds { ptr, len });
        }
        let view: Uint8Array =
            Uint8Array::new_with_byte_offset_and_length(&memory.buffer(), ptr, len);
        view.copy_from(data);
        Ok(())
    }

    /// Attaches one JS host import function onto `host_obj`.
    ///
    /// # Arguments
    ///
    /// - `&Object` - Host import namespace object.
    /// - `&str` - Import function name.
    /// - `&JsValue` - JS function closure handle.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    fn web_attach_import(host_obj: &Object, name: &str, js_fn: &JsValue) {
        let _: Result<bool, JsValue> = Reflect::set(host_obj, &JsValue::from_str(name), js_fn);
    }

    /// Builds the browser `"euv_host"` WebAssembly import object wired to `bridge_cell`.
    ///
    /// # Arguments
    ///
    /// - `&Rc<RefCell<Box<dyn GuestHostBridge>>>` - Shared bridge cell.
    /// - `&Rc<RefCell<Option<WebAssembly::Memory>>>` - Deferred guest memory cell.
    /// - `&Rc<RefCell<Option<String>>>` - Shared cell capturing guest error or panic forensics log lines.
    ///
    /// # Returns
    ///
    /// - `(Object, Vec<Box<dyn Any>>)` - JS import object and retained closure guards.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    fn build_web_imports(
        bridge_cell: &Rc<RefCell<Box<dyn GuestHostBridge>>>,
        mem_cell: &Rc<RefCell<Option<WebAssembly::Memory>>>,
        err_log_cell: &Rc<RefCell<Option<String>>>,
    ) -> (Object, Vec<Box<dyn Any>>) {
        let imports: Object = Object::new();
        let host_obj: Object = Object::new();
        let mut guards: Vec<Box<dyn Any>> = Vec::with_capacity(23);
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut() -> u64> =
                Closure::wrap(Box::new(move || -> u64 { b.borrow_mut().now_unix_ms() }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_NOW_UNIX_MS, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut() -> u64> = Closure::wrap(Box::new(move || -> u64 {
                b.borrow_mut().now_monotonic_ns()
            }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_NOW_MONOTONIC_NS, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u32> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u32 {
                    let Some(mem) = m.borrow().clone() else {
                        return 1;
                    };
                    let mut buf: Vec<u8> = vec![0u8; len as usize];
                    let rc: u32 = b.borrow_mut().random_fill(&mut buf);
                    if rc != 0 {
                        return rc;
                    }
                    if Self::web_write_mem(&mem, ptr, &buf).is_err() {
                        return 1;
                    }
                    0
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_RANDOM_FILL, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let err_log: Rc<RefCell<Option<String>>> = Rc::clone(err_log_cell);
            let cb: Closure<dyn FnMut(u32, u32, u32)> =
                Closure::wrap(Box::new(move |level: u32, ptr: u32, len: u32| {
                    if let Some(mem) = m.borrow().clone()
                        && let Ok(bytes) = Self::web_read_mem(&mem, ptr, len)
                        && let Ok(text) = from_utf8(&bytes)
                    {
                        if (level >= GUEST_LOG_LEVEL_ERROR
                            || text.starts_with(PANIC_FORENSICS_STDERR_PREFIX))
                            && let Ok(mut guard) = err_log.try_borrow_mut()
                        {
                            *guard = Some(text.to_string());
                        }
                        b.borrow_mut().log(level, text);
                    }
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_LOG, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32, u32, u32, f32, u32, u32) -> u32> =
                Closure::wrap(Box::new(
                    move |tp: u32,
                          tl: u32,
                          sp: u32,
                          sl: u32,
                          max_w: f32,
                          ow: u32,
                          oh: u32|
                          -> u32 {
                        let Some(mem) = m.borrow().clone() else {
                            return 1;
                        };
                        let Ok(tb) = Self::web_read_mem(&mem, tp, tl) else {
                            return 1;
                        };
                        let Ok(sb) = Self::web_read_mem(&mem, sp, sl) else {
                            return 1;
                        };
                        let Ok(text) = from_utf8(&tb) else {
                            return 1;
                        };
                        let Ok(style) = DisplayListWireCodec::decode_text_style(&sb) else {
                            return 1;
                        };
                        let sz: Size = b.borrow_mut().measure_text(text, &style, max_w);
                        if Self::web_write_mem(&mem, ow, &sz.get_width().to_bits().to_le_bytes())
                            .is_err()
                            || Self::web_write_mem(
                                &mem,
                                oh,
                                &sz.get_height().to_bits().to_le_bytes(),
                            )
                            .is_err()
                        {
                            return 1;
                        }
                        0
                    },
                ));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_MEASURE_TEXT, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut(u32)> =
                Closure::wrap(Box::new(move |code: u32| b.borrow_mut().set_cursor(code)));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_SET_CURSOR, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut(f32, f32, f32, f32)> =
                Closure::wrap(Box::new(move |x: f32, y: f32, w: f32, h: f32| {
                    if x.is_finite() && y.is_finite() && w.is_finite() && h.is_finite() {
                        b.borrow_mut().set_ime_rect(Rect::new(x, y, w, h));
                    }
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_SET_IME_RECT, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u32> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u32 {
                    let Some(mem) = m.borrow().clone() else {
                        return 1;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 1;
                    };
                    b.borrow_mut().push_window_command(&bytes)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_PUSH_WINDOW_COMMAND, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut()> =
                Closure::wrap(Box::new(move || b.borrow_mut().request_frame_wakeup()));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_REQUEST_FRAME_WAKEUP, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u64> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u64 {
                    let Some(mem) = m.borrow().clone() else {
                        return 0;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 0;
                    };
                    b.borrow_mut().http_start(&bytes)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_HTTP_START, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut(u64)> =
                Closure::wrap(Box::new(move |id: u64| b.borrow_mut().http_cancel(id)));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_HTTP_CANCEL, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u64> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u64 {
                    let Some(mem) = m.borrow().clone() else {
                        return 0;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 0;
                    };
                    b.borrow_mut().storage_op(&bytes)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_STORAGE_OP, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u64> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u64 {
                    let Some(mem) = m.borrow().clone() else {
                        return 0;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 0;
                    };
                    b.borrow_mut().fs_op(&bytes)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_FS_OP, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u64> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u64 {
                    let Some(mem) = m.borrow().clone() else {
                        return 0;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 0;
                    };
                    b.borrow_mut().exec_start(&bytes)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_EXEC_START, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut(u64)> =
                Closure::wrap(Box::new(move |id: u64| b.borrow_mut().exec_cancel(id)));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_EXEC_CANCEL, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u64> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u64 {
                    let Some(mem) = m.borrow().clone() else {
                        return 0;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 0;
                    };
                    b.borrow_mut().audio_op(&bytes)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_AUDIO_OP, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u32> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u32 {
                    let Some(mem) = m.borrow().clone() else {
                        return 1;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 1;
                    };
                    let Ok(text) = from_utf8(&bytes) else {
                        return 1;
                    };
                    b.borrow_mut().clipboard_write(text)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_CLIPBOARD_WRITE, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut() -> u64> =
                Closure::wrap(Box::new(move || -> u64 { b.borrow_mut().clipboard_read() }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_CLIPBOARD_READ, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u32> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u32 {
                    let Some(mem) = m.borrow().clone() else {
                        return 1;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 1;
                    };
                    let Ok(url) = from_utf8(&bytes) else {
                        return 1;
                    };
                    b.borrow_mut().open_external_url(url)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_OPEN_EXTERNAL_URL, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32) -> u32> =
                Closure::wrap(Box::new(move |ptr: u32, len: u32| -> u32 {
                    let Some(mem) = m.borrow().clone() else {
                        return 1;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 1;
                    };
                    b.borrow_mut().notify(&bytes)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_NOTIFY, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut(u32)> =
                Closure::wrap(Box::new(move |kind: u32| b.borrow_mut().haptic(kind)));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_HAPTIC, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let m: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::clone(mem_cell);
            let cb: Closure<dyn FnMut(u32, u32, u32, u32) -> u64> =
                Closure::wrap(Box::new(move |w: u32, h: u32, ptr: u32, len: u32| -> u64 {
                    if (len as usize) > DISPLAY_LIST_MAX_IMAGE_BYTES {
                        return 0;
                    }
                    let Some(mem) = m.borrow().clone() else {
                        return 0;
                    };
                    let Ok(bytes) = Self::web_read_mem(&mem, ptr, len) else {
                        return 0;
                    };
                    b.borrow_mut().register_image(w, h, bytes)
                }));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_REGISTER_IMAGE, cb.as_ref());
            guards.push(Box::new(cb));
        }
        {
            let b: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::clone(bridge_cell);
            let cb: Closure<dyn FnMut(u64)> =
                Closure::wrap(Box::new(move |id: u64| b.borrow_mut().release_image(id)));
            Self::web_attach_import(&host_obj, GUEST_IMPORT_RELEASE_IMAGE, cb.as_ref());
            guards.push(Box::new(cb));
        }
        let _: Result<bool, JsValue> = Reflect::set(
            &imports,
            &JsValue::from_str(GUEST_HOST_IMPORT_MODULE),
            &host_obj,
        );
        (imports, guards)
    }

    /// Instantiates a pre-compiled `StagedGuestModule`, validates ABI v2 exports & version, and allocates the out-param slot.
    ///
    /// # Arguments
    ///
    /// - `&StagedGuestModule` - Verified, eagerly compiled guest module.
    /// - `GuestRuntimeConfig` - Sandbox memory limits and fuel budgets.
    /// - `Box<dyn GuestHostBridge>` - Host platform capability bridge.
    ///
    /// # Returns
    ///
    /// - `Result<Self, GuestRuntimeError>` - Live guest runtime ready for `init`.
    pub fn instantiate(
        staged: &StagedGuestModule,
        config: GuestRuntimeConfig,
        bridge: Box<dyn GuestHostBridge>,
    ) -> Result<Self, GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (
                &StagedGuestModule,
                GuestRuntimeConfig,
                Box<dyn GuestHostBridge>,
            ) = (staged, config, bridge);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let limits: wasmi::StoreLimits = wasmi::StoreLimitsBuilder::new()
                .memory_size(config.memory_limit_bytes)
                .tables(GUEST_MAX_TABLES)
                .instances(GUEST_MAX_INSTANCES)
                .memories(1)
                .trap_on_grow_failure(false)
                .build();
            let mut store: wasmi::Store<GuestStoreState> = wasmi::Store::new(
                &staged.engine,
                GuestStoreState {
                    limits,
                    bridge,
                    memory: None,
                    last_error_log: None,
                },
            );
            store.limiter(|state: &mut GuestStoreState| &mut state.limits);
            if let Err(err) = store.set_fuel(config.init_fuel) {
                return Err(GuestRuntimeError::InstantiationFailed(err.to_string()));
            }
            let mut linker: wasmi::Linker<GuestStoreState> = wasmi::Linker::new(&staged.engine);
            Self::register_native_host_imports(&mut linker)?;
            let instance: wasmi::Instance = match linker
                .instantiate_and_start(&mut store, &staged.module)
            {
                Ok(inst) => inst,
                Err(err) => return Err(GuestRuntimeError::InstantiationFailed(err.to_string())),
            };
            let memory: wasmi::Memory = instance
                .get_memory(&store, GUEST_EXPORT_MEMORY)
                .ok_or(GuestRuntimeError::MissingExport(GUEST_EXPORT_MEMORY))?;
            store.data_mut().memory = Some(memory);
            let fn_abi_version: wasmi::TypedFunc<(), u32> = instance
                .get_typed_func(&store, GUEST_EXPORT_ABI_VERSION)
                .map_err(|_err: wasmi::Error| {
                    GuestRuntimeError::MissingExport(GUEST_EXPORT_ABI_VERSION)
                })?;
            let fn_alloc: wasmi::TypedFunc<(u32, u32), u32> = instance
                .get_typed_func(&store, GUEST_EXPORT_ALLOC)
                .map_err(|_err: wasmi::Error| {
                    GuestRuntimeError::MissingExport(GUEST_EXPORT_ALLOC)
                })?;
            let fn_dealloc: wasmi::TypedFunc<(u32, u32, u32), ()> = instance
                .get_typed_func(&store, GUEST_EXPORT_DEALLOC)
                .map_err(|_err: wasmi::Error| {
                    GuestRuntimeError::MissingExport(GUEST_EXPORT_DEALLOC)
                })?;
            let fn_init: wasmi::TypedFunc<(u32, u32), u32> =
                instance.get_typed_func(&store, GUEST_EXPORT_INIT).map_err(
                    |_err: wasmi::Error| GuestRuntimeError::MissingExport(GUEST_EXPORT_INIT),
                )?;
            let fn_handle_event: wasmi::TypedFunc<(u32, u32), u32> = instance
                .get_typed_func(&store, GUEST_EXPORT_HANDLE_EVENT)
                .map_err(|_err: wasmi::Error| {
                    GuestRuntimeError::MissingExport(GUEST_EXPORT_HANDLE_EVENT)
                })?;
            let fn_tick: wasmi::TypedFunc<(u64, u64), u64> =
                instance.get_typed_func(&store, GUEST_EXPORT_TICK).map_err(
                    |_err: wasmi::Error| GuestRuntimeError::MissingExport(GUEST_EXPORT_TICK),
                )?;
            let fn_render: wasmi::TypedFunc<(f32, f32, f32, u32, u32), u32> = instance
                .get_typed_func(&store, GUEST_EXPORT_RENDER)
                .map_err(|_err: wasmi::Error| {
                    GuestRuntimeError::MissingExport(GUEST_EXPORT_RENDER)
                })?;
            let fn_snapshot_state: wasmi::TypedFunc<(u32, u32), u32> = instance
                .get_typed_func(&store, GUEST_EXPORT_SNAPSHOT_STATE)
                .map_err(|_err: wasmi::Error| {
                    GuestRuntimeError::MissingExport(GUEST_EXPORT_SNAPSHOT_STATE)
                })?;
            let fn_restore_state: wasmi::TypedFunc<(u32, u32), u32> = instance
                .get_typed_func(&store, GUEST_EXPORT_RESTORE_STATE)
                .map_err(|_err: wasmi::Error| {
                    GuestRuntimeError::MissingExport(GUEST_EXPORT_RESTORE_STATE)
                })?;
            let fn_shutdown: wasmi::TypedFunc<(), ()> = instance
                .get_typed_func(&store, GUEST_EXPORT_SHUTDOWN)
                .map_err(|_err: wasmi::Error| {
                    GuestRuntimeError::MissingExport(GUEST_EXPORT_SHUTDOWN)
                })?;
            let actual_abi: u32 = match fn_abi_version.call(&mut store, ()) {
                Ok(ver) => ver,
                Err(err) => {
                    let captured: Option<String> = store.data_mut().last_error_log.take();
                    return Err(Self::classify_wasmi_error(
                        GUEST_EXPORT_ABI_VERSION,
                        err,
                        captured.as_deref(),
                    ));
                }
            };
            if actual_abi != GUEST_APP_ABI_VERSION {
                return Err(GuestRuntimeError::InvalidAbiVersion {
                    expected: GUEST_APP_ABI_VERSION,
                    actual: actual_abi,
                });
            }
            store.data_mut().last_error_log = None;
            let out_slot_ptr: u32 =
                match fn_alloc.call(&mut store, (GUEST_OUT_PARAMS_BYTES, GUEST_OUT_PARAMS_ALIGN)) {
                    Ok(ptr) => ptr,
                    Err(err) => {
                        let captured: Option<String> = store.data_mut().last_error_log.take();
                        return Err(Self::classify_wasmi_error(
                            GUEST_EXPORT_ALLOC,
                            err,
                            captured.as_deref(),
                        ));
                    }
                };
            let mem_len: usize = memory.data_size(&store);
            if Self::checked_mem_range(mem_len, out_slot_ptr, GUEST_OUT_PARAMS_BYTES).is_none() {
                return Err(GuestRuntimeError::MemoryOutOfBounds {
                    ptr: out_slot_ptr,
                    len: GUEST_OUT_PARAMS_BYTES,
                });
            }
            let memory_limit_bytes: usize = config.get_memory_limit_bytes();
            let telemetry: GuestCallTelemetry = GuestCallTelemetry {
                last_fuel_used: 0,
                last_fuel_budget: 0,
                peak_fuel_used: 0,
                linear_memory_bytes: mem_len,
                peak_linear_memory_bytes: mem_len,
                memory_limit_bytes,
            };
            Ok(Self {
                version: staged.version.clone(),
                sha256: staged.sha256.clone(),
                signature: staged.signature.clone(),
                source: staged.source.clone(),
                source_url: staged.source_url.clone(),
                config,
                telemetry,
                event_scratch: Vec::with_capacity(256),
                store,
                memory,
                fn_abi_version,
                fn_alloc,
                fn_dealloc,
                fn_init,
                fn_handle_event,
                fn_tick,
                fn_render,
                fn_snapshot_state,
                fn_restore_state,
                fn_shutdown,
                out_slot_ptr,
            })
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let bridge_cell: Rc<RefCell<Box<dyn GuestHostBridge>>> = Rc::new(RefCell::new(bridge));
            let mem_cell: Rc<RefCell<Option<WebAssembly::Memory>>> = Rc::new(RefCell::new(None));
            let err_log_cell: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
            let (imports, web_closures): (Object, Vec<Box<dyn Any>>) =
                Self::build_web_imports(&bridge_cell, &mem_cell, &err_log_cell);
            let web_instance: WebAssembly::Instance =
                match WebAssembly::Instance::new(&staged.web_module, &imports) {
                    Ok(inst) => inst,
                    Err(err) => {
                        return Err(GuestRuntimeError::InstantiationFailed(format!("{err:?}")));
                    }
                };
            let exports: Object = web_instance.exports();
            let mem_val: JsValue =
                match Reflect::get(&exports, &JsValue::from_str(GUEST_EXPORT_MEMORY)) {
                    Ok(val) => val,
                    Err(_) => return Err(GuestRuntimeError::MissingExport(GUEST_EXPORT_MEMORY)),
                };
            let web_memory: WebAssembly::Memory = mem_val
                .dyn_into::<WebAssembly::Memory>()
                .map_err(|_err: JsValue| GuestRuntimeError::MissingExport(GUEST_EXPORT_MEMORY))?;
            *mem_cell.borrow_mut() = Some(web_memory.clone());
            let abi_fn: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_ABI_VERSION)?;
            let alloc_fn: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_ALLOC)?;
            let _: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_DEALLOC)?;
            let _: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_INIT)?;
            let _: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_HANDLE_EVENT)?;
            let _: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_TICK)?;
            let _: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_RENDER)?;
            let _: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_SNAPSHOT_STATE)?;
            let _: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_RESTORE_STATE)?;
            let _: Function = Self::web_export_fn(&web_instance, GUEST_EXPORT_SHUTDOWN)?;
            let abi_val: JsValue = match Reflect::apply(&abi_fn, &JsValue::NULL, &Array::new()) {
                Ok(val) => val,
                Err(err) => {
                    let captured: Option<String> = err_log_cell
                        .try_borrow_mut()
                        .ok()
                        .and_then(|mut g: RefMut<'_, Option<String>>| g.take());
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_ABI_VERSION,
                        message: Self::format_trap_message(
                            &format!("{err:?}"),
                            captured.as_deref(),
                        ),
                    });
                }
            };
            let actual_abi: u32 = abi_val.as_f64().unwrap_or(0.0) as u32;
            if actual_abi != GUEST_APP_ABI_VERSION {
                return Err(GuestRuntimeError::InvalidAbiVersion {
                    expected: GUEST_APP_ABI_VERSION,
                    actual: actual_abi,
                });
            }
            if let Ok(mut g) = err_log_cell.try_borrow_mut() {
                *g = None;
            }
            let alloc_args: Array = Array::new();
            alloc_args.push(&JsValue::from_f64(f64::from(GUEST_OUT_PARAMS_BYTES)));
            alloc_args.push(&JsValue::from_f64(f64::from(GUEST_OUT_PARAMS_ALIGN)));
            let slot_val: JsValue = match Reflect::apply(&alloc_fn, &JsValue::NULL, &alloc_args) {
                Ok(val) => val,
                Err(err) => {
                    let captured: Option<String> = err_log_cell
                        .try_borrow_mut()
                        .ok()
                        .and_then(|mut g: RefMut<'_, Option<String>>| g.take());
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_ALLOC,
                        message: Self::format_trap_message(
                            &format!("{err:?}"),
                            captured.as_deref(),
                        ),
                    });
                }
            };
            let web_out_slot_ptr: u32 = slot_val.as_f64().unwrap_or(0.0) as u32;
            let _: Vec<u8> =
                Self::web_read_mem(&web_memory, web_out_slot_ptr, GUEST_OUT_PARAMS_BYTES)?;
            let initial_mem_bytes: usize = web_memory
                .buffer()
                .dyn_into::<ArrayBuffer>()
                .map(|buf: ArrayBuffer| buf.byte_length() as usize)
                .unwrap_or(0);
            let memory_limit_bytes: usize = config.get_memory_limit_bytes();
            let telemetry: GuestCallTelemetry = GuestCallTelemetry {
                last_fuel_used: 0,
                last_fuel_budget: 0,
                peak_fuel_used: 0,
                linear_memory_bytes: initial_mem_bytes,
                peak_linear_memory_bytes: initial_mem_bytes,
                memory_limit_bytes,
            };
            Ok(Self {
                version: staged.version.clone(),
                sha256: staged.sha256.clone(),
                signature: staged.signature.clone(),
                source: staged.source.clone(),
                source_url: staged.source_url.clone(),
                config,
                telemetry,
                event_scratch: Vec::with_capacity(256),
                web_instance,
                web_memory,
                web_bridge: bridge_cell,
                web_closures,
                web_out_slot_ptr,
                web_last_error_log: err_log_cell,
            })
        }
    }

    /// Returns the guest application version string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Version string.
    #[must_use]
    pub fn get_version(&self) -> &str {
        &self.version
    }

    /// Returns the verified lowercase SHA-256 hex digest of this running guest module.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime reference.
    ///
    /// # Returns
    ///
    /// - `&str` - SHA-256 hex digest.
    #[must_use]
    pub fn get_sha256(&self) -> &str {
        &self.sha256
    }

    /// Returns the download source tag (`"github"`, `"proxy"`, or `"local"`) for this guest runtime.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Download source tag.
    #[must_use]
    pub fn get_source(&self) -> &str {
        &self.source
    }

    /// Returns the originating repository slug or update server URL for this guest runtime.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Originating source URL or repository slug.
    #[must_use]
    pub fn get_source_url(&self) -> &str {
        &self.source_url
    }

    /// Returns the active sandboxing and fuel configuration.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime reference.
    ///
    /// # Returns
    ///
    /// - `&GuestRuntimeConfig` - Configuration reference.
    #[must_use]
    pub fn get_config(&self) -> &GuestRuntimeConfig {
        &self.config
    }

    /// Returns the latest per-call fuel and linear-memory telemetry snapshot for this runtime.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime reference.
    ///
    /// # Returns
    ///
    /// - `GuestCallTelemetry` - Current and peak fuel and linear-memory metrics.
    #[must_use]
    pub fn telemetry(&self) -> GuestCallTelemetry {
        let Self { telemetry, .. } = self;
        *telemetry
    }

    /// Resets peak fuel and peak linear-memory high-water marks on this runtime to current baselines.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    pub fn reset_peak_telemetry(&mut self) {
        let Self { telemetry, .. } = self;
        telemetry.peak_fuel_used = 0;
        telemetry.peak_linear_memory_bytes = telemetry.linear_memory_bytes;
    }

    /// Clears any previously captured guest error or panic forensics log line before an export call.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    fn clear_error_log(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { store, .. } = self;
            store.data_mut().last_error_log = None;
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let Self {
                web_last_error_log, ..
            } = self;
            if let Ok(mut guard) = web_last_error_log.try_borrow_mut() {
                *guard = None;
            }
        }
    }

    /// Takes the most recently captured guest error or panic forensics log line, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Captured error or panic forensics line.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    fn take_error_log(&mut self) -> Option<String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { store, .. } = self;
            store.data_mut().last_error_log.take()
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let Self {
                web_last_error_log, ..
            } = self;
            web_last_error_log
                .try_borrow_mut()
                .ok()
                .and_then(|mut guard: RefMut<'_, Option<String>>| guard.take())
        }
    }

    /// Updates `telemetry` with instruction fuel consumed and current linear memory bytes after an exported call.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `u64` - Fuel budget granted to the completed call.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    fn record_call_telemetry(&mut self, fuel_budget: u64) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                store,
                memory,
                telemetry,
                ..
            } = self;
            let remaining: u64 = store.get_fuel().unwrap_or(0);
            let used: u64 = fuel_budget.saturating_sub(remaining);
            let mem_bytes: usize = memory.data_size(store);
            telemetry.last_fuel_used = used;
            telemetry.last_fuel_budget = fuel_budget;
            telemetry.peak_fuel_used = telemetry.peak_fuel_used.max(used);
            telemetry.linear_memory_bytes = mem_bytes;
            telemetry.peak_linear_memory_bytes = telemetry.peak_linear_memory_bytes.max(mem_bytes);
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let Self {
                web_memory,
                telemetry,
                ..
            } = self;
            let mem_bytes: usize = web_memory
                .buffer()
                .dyn_into::<ArrayBuffer>()
                .map(|buf: ArrayBuffer| buf.byte_length() as usize)
                .unwrap_or(telemetry.linear_memory_bytes);
            telemetry.last_fuel_budget = fuel_budget;
            telemetry.linear_memory_bytes = mem_bytes;
            telemetry.peak_linear_memory_bytes = telemetry.peak_linear_memory_bytes.max(mem_bytes);
        }
    }

    /// Returns the guest ABI version reported by `euv_app_abi_version`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    ///
    /// # Returns
    ///
    /// - `Result<u32, GuestRuntimeError>` - Reported ABI version number.
    pub fn abi_version(&mut self) -> Result<u32, GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: &Self = self;
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.clear_error_log();
            let call_res: Result<u32, wasmi::Error> = {
                let Self {
                    config,
                    store,
                    fn_abi_version,
                    ..
                } = self;
                if let Err(err) = store.set_fuel(config.get_event_fuel()) {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_ABI_VERSION,
                        message: err.to_string(),
                    });
                }
                fn_abi_version.call(store, ())
            };
            match call_res {
                Ok(ver) => Ok(ver),
                Err(err) => {
                    let captured: Option<String> = self.take_error_log();
                    Err(Self::classify_wasmi_error(
                        GUEST_EXPORT_ABI_VERSION,
                        err,
                        captured.as_deref(),
                    ))
                }
            }
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            self.clear_error_log();
            let call_res: Result<JsValue, JsValue> = {
                let Self { web_instance, .. } = self;
                let abi_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_ABI_VERSION)?;
                Reflect::apply(&abi_fn, &JsValue::NULL, &Array::new())
            };
            match call_res {
                Ok(val) => Ok(val.as_f64().unwrap_or(0.0) as u32),
                Err(err) => {
                    let captured: Option<String> = self.take_error_log();
                    Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_ABI_VERSION,
                        message: Self::format_trap_message(
                            &format!("{err:?}"),
                            captured.as_deref(),
                        ),
                    })
                }
            }
        }
    }

    /// Allocates guest memory via `euv_app_alloc` and copies `bytes` into guest linear memory.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `&[u8]` - Source bytes to copy into guest memory.
    ///
    /// # Returns
    ///
    /// - `Result<(u32, u32), GuestRuntimeError>` - Guest `(ptr, len)` pair.
    #[cfg(not(target_arch = "wasm32"))]
    fn native_write_guest_bytes(&mut self, bytes: &[u8]) -> Result<(u32, u32), GuestRuntimeError> {
        if bytes.is_empty() {
            return Ok((0, 0));
        }
        let Self {
            store,
            memory,
            fn_alloc,
            ..
        } = self;
        let len: u32 = match u32::try_from(bytes.len()) {
            Ok(value) => value,
            Err(_) => {
                return Err(GuestRuntimeError::MemoryOutOfBounds {
                    ptr: 0,
                    len: u32::MAX,
                });
            }
        };
        let ptr: u32 = match fn_alloc.call(&mut *store, (len, 4)) {
            Ok(addr) => addr,
            Err(err) => {
                let captured: Option<String> = store.data_mut().last_error_log.take();
                return Err(Self::classify_wasmi_error(
                    GUEST_EXPORT_ALLOC,
                    err,
                    captured.as_deref(),
                ));
            }
        };
        let mem: &mut [u8] = memory.data_mut(store);
        let Some((start, end)) = Self::checked_mem_range(mem.len(), ptr, len) else {
            return Err(GuestRuntimeError::MemoryOutOfBounds { ptr, len });
        };
        mem[start..end].copy_from_slice(bytes);
        Ok((ptr, len))
    }

    /// Releases a host-allocated guest linear memory buffer via `euv_app_dealloc`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `u32` - Guest pointer returned by `euv_app_alloc`.
    /// - `u32` - Byte length originally allocated.
    #[cfg(not(target_arch = "wasm32"))]
    fn native_free_guest_bytes(&mut self, ptr: u32, len: u32) {
        let Self {
            store, fn_dealloc, ..
        } = self;
        if len > 0 && ptr != 0 {
            let _: Result<(), wasmi::Error> = fn_dealloc.call(store, (ptr, len, 4));
        }
    }

    /// Reads the `(out_ptr, out_len)` pair written into the reusable 8-byte out-parameter slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime reference.
    ///
    /// # Returns
    ///
    /// - `Result<(u32, u32), GuestRuntimeError>` - Decoded `(ptr, len)` pair.
    #[cfg(not(target_arch = "wasm32"))]
    fn native_read_out_pair(&self) -> Result<(u32, u32), GuestRuntimeError> {
        let Self {
            store,
            memory,
            out_slot_ptr,
            ..
        } = self;
        let mem: &[u8] = memory.data(store);
        let Some((start, end)) =
            Self::checked_mem_range(mem.len(), *out_slot_ptr, GUEST_OUT_PARAMS_BYTES)
        else {
            return Err(GuestRuntimeError::MemoryOutOfBounds {
                ptr: *out_slot_ptr,
                len: GUEST_OUT_PARAMS_BYTES,
            });
        };
        let slot: &[u8] = &mem[start..end];
        let out_ptr: u32 = u32::from_le_bytes([slot[0], slot[1], slot[2], slot[3]]);
        let out_len: u32 = u32::from_le_bytes([slot[4], slot[5], slot[6], slot[7]]);
        Ok((out_ptr, out_len))
    }

    /// Initializes the guest application by passing JSON-encoded `GuestHostInit` to `euv_app_init`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `&GuestHostInit` - Initial host environment metadata.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - `Ok(())` when guest returns status `0`.
    pub fn init(&mut self, host_init: &GuestHostInit) -> Result<(), GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Self, &GuestHostInit) = (self, host_init);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let payload: Vec<u8> = host_init.encode_json()?;
            let budget: u64 = self.get_config().get_init_fuel();
            self.clear_error_log();
            {
                let Self { store, .. } = self;
                if let Err(err) = store.set_fuel(budget) {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_INIT,
                        message: err.to_string(),
                    });
                }
            }
            let (ptr, len): (u32, u32) = match self.native_write_guest_bytes(&payload) {
                Ok(pair) => pair,
                Err(err) => {
                    self.record_call_telemetry(budget);
                    return Err(err);
                }
            };
            let call_res: Result<u32, wasmi::Error> = {
                let Self { store, fn_init, .. } = self;
                fn_init.call(store, (ptr, len))
            };
            let captured: Option<String> = self.take_error_log();
            self.native_free_guest_bytes(ptr, len);
            self.record_call_telemetry(budget);
            let code: u32 = match call_res {
                Ok(status) => status,
                Err(err) => {
                    return Err(Self::classify_wasmi_error(
                        GUEST_EXPORT_INIT,
                        err,
                        captured.as_deref(),
                    ));
                }
            };
            if code != 0 {
                return Err(GuestRuntimeError::GuestErrorCode {
                    function: GUEST_EXPORT_INIT,
                    code,
                });
            }
            Ok(())
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let budget: u64 = self.get_config().get_init_fuel();
            self.clear_error_log();
            let payload: Vec<u8> = host_init.encode_json()?;
            let call_res: Result<JsValue, JsValue> = {
                let Self {
                    web_instance,
                    web_memory,
                    ..
                } = self;
                let alloc_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_ALLOC)?;
                let dealloc_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_DEALLOC)?;
                let init_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_INIT)?;
                let len: u32 = payload.len() as u32;
                let alloc_args: Array = Array::new();
                alloc_args.push(&JsValue::from_f64(f64::from(len)));
                alloc_args.push(&JsValue::from_f64(4.0));
                let ptr: u32 = match Reflect::apply(&alloc_fn, &JsValue::NULL, &alloc_args) {
                    Ok(val) => val.as_f64().unwrap_or(0.0) as u32,
                    Err(err) => {
                        return Err(GuestRuntimeError::Trap {
                            function: GUEST_EXPORT_ALLOC,
                            message: format!("{err:?}"),
                        });
                    }
                };
                Self::web_write_mem(web_memory, ptr, &payload)?;
                let init_args: Array = Array::new();
                init_args.push(&JsValue::from_f64(f64::from(ptr)));
                init_args.push(&JsValue::from_f64(f64::from(len)));
                let res: Result<JsValue, JsValue> =
                    Reflect::apply(&init_fn, &JsValue::NULL, &init_args);
                let free_args: Array = Array::new();
                free_args.push(&JsValue::from_f64(f64::from(ptr)));
                free_args.push(&JsValue::from_f64(f64::from(len)));
                free_args.push(&JsValue::from_f64(4.0));
                let _: Result<JsValue, JsValue> =
                    Reflect::apply(&dealloc_fn, &JsValue::NULL, &free_args);
                res
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            let code: u32 = match call_res {
                Ok(val) => val.as_f64().unwrap_or(1.0) as u32,
                Err(err) => {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_INIT,
                        message: Self::format_trap_message(
                            &format!("{err:?}"),
                            captured.as_deref(),
                        ),
                    });
                }
            };
            if code != 0 {
                return Err(GuestRuntimeError::GuestErrorCode {
                    function: GUEST_EXPORT_INIT,
                    code,
                });
            }
            Ok(())
        }
    }

    /// Encodes and delivers one `GuestHostEvent` to `euv_app_handle_event`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `&GuestHostEvent` - Host event envelope to deliver.
    ///
    /// # Returns
    ///
    /// - `Result<u32, GuestRuntimeError>` - Guest-returned event status/flags word.
    pub fn handle_event(&mut self, event: &GuestHostEvent) -> Result<u32, GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Self, &GuestHostEvent) = (self, event);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let budget: u64 = self.get_config().get_event_fuel();
            self.clear_error_log();
            let payload: Vec<u8> = {
                let Self {
                    event_scratch,
                    store,
                    ..
                } = self;
                GuestHostEventCodec::encode(event, event_scratch)?;
                if let Err(err) = store.set_fuel(budget) {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_HANDLE_EVENT,
                        message: err.to_string(),
                    });
                }
                event_scratch.clone()
            };
            let (ptr, len): (u32, u32) = match self.native_write_guest_bytes(&payload) {
                Ok(pair) => pair,
                Err(err) => {
                    self.record_call_telemetry(budget);
                    return Err(err);
                }
            };
            let call_res: Result<u32, wasmi::Error> = {
                let Self {
                    store,
                    fn_handle_event,
                    ..
                } = self;
                fn_handle_event.call(store, (ptr, len))
            };
            let captured: Option<String> = self.take_error_log();
            self.native_free_guest_bytes(ptr, len);
            self.record_call_telemetry(budget);
            match call_res {
                Ok(flags) => Ok(flags),
                Err(err) => Err(Self::classify_wasmi_error(
                    GUEST_EXPORT_HANDLE_EVENT,
                    err,
                    captured.as_deref(),
                )),
            }
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let budget: u64 = self.get_config().get_event_fuel();
            self.clear_error_log();
            let call_res: Result<JsValue, JsValue> = {
                let Self {
                    event_scratch,
                    web_instance,
                    web_memory,
                    ..
                } = self;
                GuestHostEventCodec::encode(event, event_scratch)?;
                let alloc_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_ALLOC)?;
                let dealloc_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_DEALLOC)?;
                let ev_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_HANDLE_EVENT)?;
                let len: u32 = event_scratch.len() as u32;
                let alloc_args: Array = Array::new();
                alloc_args.push(&JsValue::from_f64(f64::from(len)));
                alloc_args.push(&JsValue::from_f64(4.0));
                let ptr: u32 = match Reflect::apply(&alloc_fn, &JsValue::NULL, &alloc_args) {
                    Ok(val) => val.as_f64().unwrap_or(0.0) as u32,
                    Err(err) => {
                        return Err(GuestRuntimeError::Trap {
                            function: GUEST_EXPORT_ALLOC,
                            message: format!("{err:?}"),
                        });
                    }
                };
                Self::web_write_mem(web_memory, ptr, event_scratch)?;
                let args: Array = Array::new();
                args.push(&JsValue::from_f64(f64::from(ptr)));
                args.push(&JsValue::from_f64(f64::from(len)));
                let res: Result<JsValue, JsValue> = Reflect::apply(&ev_fn, &JsValue::NULL, &args);
                let free_args: Array = Array::new();
                free_args.push(&JsValue::from_f64(f64::from(ptr)));
                free_args.push(&JsValue::from_f64(f64::from(len)));
                free_args.push(&JsValue::from_f64(4.0));
                let _: Result<JsValue, JsValue> =
                    Reflect::apply(&dealloc_fn, &JsValue::NULL, &free_args);
                res
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            match call_res {
                Ok(val) => Ok(val.as_f64().unwrap_or(0.0) as u32),
                Err(err) => Err(GuestRuntimeError::Trap {
                    function: GUEST_EXPORT_HANDLE_EVENT,
                    message: Self::format_trap_message(&format!("{err:?}"), captured.as_deref()),
                }),
            }
        }
    }

    /// Advances guest timers and animations via `euv_app_tick(now_ns, dt_ns)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `u64` - Current monotonic host timestamp in nanoseconds.
    /// - `u64` - Elapsed delta time since previous tick in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `Result<GuestTickOutcome, GuestRuntimeError>` - Unpacked wakeup deadline and render flags.
    pub fn tick(&mut self, now_ns: u64, dt_ns: u64) -> Result<GuestTickOutcome, GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Self, u64, u64) = (self, now_ns, dt_ns);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let budget: u64 = self.get_config().get_tick_fuel();
            self.clear_error_log();
            let call_res: Result<u64, wasmi::Error> = {
                let Self { store, fn_tick, .. } = self;
                if let Err(err) = store.set_fuel(budget) {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_TICK,
                        message: err.to_string(),
                    });
                }
                fn_tick.call(store, (now_ns, dt_ns))
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            match call_res {
                Ok(raw) => Ok(GuestTickOutcome::unpack_u64(raw)),
                Err(err) => Err(Self::classify_wasmi_error(
                    GUEST_EXPORT_TICK,
                    err,
                    captured.as_deref(),
                )),
            }
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let budget: u64 = self.get_config().get_tick_fuel();
            self.clear_error_log();
            let call_res: Result<JsValue, JsValue> = {
                let Self { web_instance, .. } = self;
                let tick_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_TICK)?;
                let args: Array = Array::new();
                args.push(&JsValue::from(now_ns));
                args.push(&JsValue::from(dt_ns));
                Reflect::apply(&tick_fn, &JsValue::NULL, &args)
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            match call_res {
                Ok(val) => {
                    let raw: u64 = u64::try_from(val).unwrap_or(0);
                    Ok(GuestTickOutcome::unpack_u64(raw))
                }
                Err(err) => Err(GuestRuntimeError::Trap {
                    function: GUEST_EXPORT_TICK,
                    message: Self::format_trap_message(&format!("{err:?}"), captured.as_deref()),
                }),
            }
        }
    }

    /// Invokes `euv_app_render` and decodes the guest binary `DisplayList` directly into `out`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `Size` - Target logical viewport dimensions.
    /// - `f32` - Active display DPI scale factor.
    /// - `&mut DisplayList` - Host display list populated zero-copy from linear memory when changed.
    ///
    /// # Returns
    ///
    /// - `Result<bool, GuestRuntimeError>` - `Ok(true)` when a fresh display list was decoded, `Ok(false)` when unchanged.
    pub fn render_into(
        &mut self,
        viewport: Size,
        scale_factor: f32,
        out: &mut DisplayList,
    ) -> Result<bool, GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Self, Size, f32, &mut DisplayList) = (self, viewport, scale_factor, out);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let budget: u64 = self.get_config().get_render_fuel();
            self.clear_error_log();
            let call_res: Result<u32, wasmi::Error> = {
                let Self {
                    store,
                    fn_render,
                    out_slot_ptr,
                    ..
                } = self;
                if let Err(err) = store.set_fuel(budget) {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_RENDER,
                        message: err.to_string(),
                    });
                }
                let out_ptr_addr: u32 = *out_slot_ptr;
                let out_len_addr: u32 = *out_slot_ptr + 4;
                fn_render.call(
                    store,
                    (
                        viewport.get_width(),
                        viewport.get_height(),
                        scale_factor,
                        out_ptr_addr,
                        out_len_addr,
                    ),
                )
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            let status: u32 = match call_res {
                Ok(code) => code,
                Err(err) => {
                    return Err(Self::classify_wasmi_error(
                        GUEST_EXPORT_RENDER,
                        err,
                        captured.as_deref(),
                    ));
                }
            };
            if status == GUEST_RENDER_STATUS_UNCHANGED {
                return Ok(false);
            }
            if status != GUEST_RENDER_STATUS_OK {
                return Err(GuestRuntimeError::GuestErrorCode {
                    function: GUEST_EXPORT_RENDER,
                    code: status,
                });
            }
            let (buf_ptr, buf_len): (u32, u32) = self.native_read_out_pair()?;
            let Self { store, memory, .. } = self;
            let (mem_bytes, state): (&mut [u8], &mut GuestStoreState) =
                memory.data_and_store_mut(store);
            let Some((start, end)) = Self::checked_mem_range(mem_bytes.len(), buf_ptr, buf_len)
            else {
                return Err(GuestRuntimeError::MemoryOutOfBounds {
                    ptr: buf_ptr,
                    len: buf_len,
                });
            };
            let wire_slice: &[u8] = &mem_bytes[start..end];
            DisplayListWireCodec::decode_into_with_resolver(wire_slice, out, |image_id: u64| {
                state.bridge.resolve_image(image_id)
            })?;
            Ok(true)
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let budget: u64 = self.get_config().get_render_fuel();
            self.clear_error_log();
            let call_res: Result<JsValue, JsValue> = {
                let Self {
                    web_instance,
                    web_out_slot_ptr,
                    ..
                } = self;
                let render_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_RENDER)?;
                let args: Array = Array::new();
                args.push(&JsValue::from_f64(f64::from(viewport.get_width())));
                args.push(&JsValue::from_f64(f64::from(viewport.get_height())));
                args.push(&JsValue::from_f64(f64::from(scale_factor)));
                args.push(&JsValue::from_f64(f64::from(*web_out_slot_ptr)));
                args.push(&JsValue::from_f64(f64::from(*web_out_slot_ptr + 4)));
                Reflect::apply(&render_fn, &JsValue::NULL, &args)
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            let status: u32 = match call_res {
                Ok(val) => val.as_f64().unwrap_or(2.0) as u32,
                Err(err) => {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_RENDER,
                        message: Self::format_trap_message(
                            &format!("{err:?}"),
                            captured.as_deref(),
                        ),
                    });
                }
            };
            if status == GUEST_RENDER_STATUS_UNCHANGED {
                return Ok(false);
            }
            if status != GUEST_RENDER_STATUS_OK {
                return Err(GuestRuntimeError::GuestErrorCode {
                    function: GUEST_EXPORT_RENDER,
                    code: status,
                });
            }
            let Self {
                web_memory,
                web_bridge,
                web_out_slot_ptr,
                ..
            } = self;
            let slot: Vec<u8> =
                Self::web_read_mem(web_memory, *web_out_slot_ptr, GUEST_OUT_PARAMS_BYTES)?;
            let buf_ptr: u32 = u32::from_le_bytes([slot[0], slot[1], slot[2], slot[3]]);
            let buf_len: u32 = u32::from_le_bytes([slot[4], slot[5], slot[6], slot[7]]);
            let wire_bytes: Vec<u8> = Self::web_read_mem(web_memory, buf_ptr, buf_len)?;
            let bridge_ref: Ref<'_, Box<dyn GuestHostBridge>> = web_bridge.borrow();
            DisplayListWireCodec::decode_into_with_resolver(&wire_bytes, out, |image_id: u64| {
                bridge_ref.resolve_image(image_id)
            })?;
            Ok(true)
        }
    }

    /// Captures the guest's hot-swap state snapshot via `euv_app_snapshot_state`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    ///
    /// # Returns
    ///
    /// - `Result<GuestSwapEnvelope, GuestRuntimeError>` - Decoded state handoff envelope.
    pub fn snapshot_state(&mut self) -> Result<GuestSwapEnvelope, GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: &Self = self;
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let budget: u64 = self.get_config().get_snapshot_fuel();
            self.clear_error_log();
            let call_res: Result<u32, wasmi::Error> = {
                let Self {
                    store,
                    fn_snapshot_state,
                    out_slot_ptr,
                    ..
                } = self;
                if let Err(err) = store.set_fuel(budget) {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_SNAPSHOT_STATE,
                        message: err.to_string(),
                    });
                }
                let out_ptr_addr: u32 = *out_slot_ptr;
                let out_len_addr: u32 = *out_slot_ptr + 4;
                fn_snapshot_state.call(store, (out_ptr_addr, out_len_addr))
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            let code: u32 = match call_res {
                Ok(status) => status,
                Err(err) => {
                    return Err(Self::classify_wasmi_error(
                        GUEST_EXPORT_SNAPSHOT_STATE,
                        err,
                        captured.as_deref(),
                    ));
                }
            };
            if code != 0 {
                return Err(GuestRuntimeError::GuestErrorCode {
                    function: GUEST_EXPORT_SNAPSHOT_STATE,
                    code,
                });
            }
            let (buf_ptr, buf_len): (u32, u32) = self.native_read_out_pair()?;
            let Self { store, memory, .. } = self;
            let mem: &[u8] = memory.data(store);
            let Some((start, end)) = Self::checked_mem_range(mem.len(), buf_ptr, buf_len) else {
                return Err(GuestRuntimeError::MemoryOutOfBounds {
                    ptr: buf_ptr,
                    len: buf_len,
                });
            };
            let envelope: GuestSwapEnvelope = GuestSwapEnvelope::decode_bytes(&mem[start..end])?;
            Ok(envelope)
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let budget: u64 = self.get_config().get_snapshot_fuel();
            self.clear_error_log();
            let call_res: Result<JsValue, JsValue> = {
                let Self {
                    web_instance,
                    web_out_slot_ptr,
                    ..
                } = self;
                let snap_fn: Function =
                    Self::web_export_fn(web_instance, GUEST_EXPORT_SNAPSHOT_STATE)?;
                let args: Array = Array::new();
                args.push(&JsValue::from_f64(f64::from(*web_out_slot_ptr)));
                args.push(&JsValue::from_f64(f64::from(*web_out_slot_ptr + 4)));
                Reflect::apply(&snap_fn, &JsValue::NULL, &args)
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            let code: u32 = match call_res {
                Ok(val) => val.as_f64().unwrap_or(1.0) as u32,
                Err(err) => {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_SNAPSHOT_STATE,
                        message: Self::format_trap_message(
                            &format!("{err:?}"),
                            captured.as_deref(),
                        ),
                    });
                }
            };
            if code != 0 {
                return Err(GuestRuntimeError::GuestErrorCode {
                    function: GUEST_EXPORT_SNAPSHOT_STATE,
                    code,
                });
            }
            let Self {
                web_memory,
                web_out_slot_ptr,
                ..
            } = self;
            let slot: Vec<u8> =
                Self::web_read_mem(web_memory, *web_out_slot_ptr, GUEST_OUT_PARAMS_BYTES)?;
            let buf_ptr: u32 = u32::from_le_bytes([slot[0], slot[1], slot[2], slot[3]]);
            let buf_len: u32 = u32::from_le_bytes([slot[4], slot[5], slot[6], slot[7]]);
            let bytes: Vec<u8> = Self::web_read_mem(web_memory, buf_ptr, buf_len)?;
            Ok(GuestSwapEnvelope::decode_bytes(&bytes)?)
        }
    }

    /// Restores a previously captured `GuestSwapEnvelope` into this guest instance via `euv_app_restore_state`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `&GuestSwapEnvelope` - State snapshot envelope to restore.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - `Ok(())` when guest returns status `0`.
    pub fn restore_state(&mut self, envelope: &GuestSwapEnvelope) -> Result<(), GuestRuntimeError> {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Self, &GuestSwapEnvelope) = (self, envelope);
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let encoded: Vec<u8> = envelope.encode_bytes()?;
            let budget: u64 = self.get_config().get_init_fuel();
            self.clear_error_log();
            {
                let Self { store, .. } = self;
                if let Err(err) = store.set_fuel(budget) {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_RESTORE_STATE,
                        message: err.to_string(),
                    });
                }
            }
            let (ptr, len): (u32, u32) = match self.native_write_guest_bytes(&encoded) {
                Ok(pair) => pair,
                Err(err) => {
                    self.record_call_telemetry(budget);
                    return Err(err);
                }
            };
            let call_res: Result<u32, wasmi::Error> = {
                let Self {
                    store,
                    fn_restore_state,
                    ..
                } = self;
                fn_restore_state.call(store, (ptr, len))
            };
            let captured: Option<String> = self.take_error_log();
            self.native_free_guest_bytes(ptr, len);
            self.record_call_telemetry(budget);
            let code: u32 = match call_res {
                Ok(status) => status,
                Err(err) => {
                    return Err(Self::classify_wasmi_error(
                        GUEST_EXPORT_RESTORE_STATE,
                        err,
                        captured.as_deref(),
                    ));
                }
            };
            if code != 0 {
                return Err(GuestRuntimeError::GuestErrorCode {
                    function: GUEST_EXPORT_RESTORE_STATE,
                    code,
                });
            }
            Ok(())
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let budget: u64 = self.get_config().get_init_fuel();
            self.clear_error_log();
            let encoded: Vec<u8> = envelope.encode_bytes()?;
            let call_res: Result<JsValue, JsValue> = {
                let Self {
                    web_instance,
                    web_memory,
                    ..
                } = self;
                let alloc_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_ALLOC)?;
                let dealloc_fn: Function = Self::web_export_fn(web_instance, GUEST_EXPORT_DEALLOC)?;
                let restore_fn: Function =
                    Self::web_export_fn(web_instance, GUEST_EXPORT_RESTORE_STATE)?;
                let len: u32 = encoded.len() as u32;
                let alloc_args: Array = Array::new();
                alloc_args.push(&JsValue::from_f64(f64::from(len)));
                alloc_args.push(&JsValue::from_f64(4.0));
                let ptr: u32 = match Reflect::apply(&alloc_fn, &JsValue::NULL, &alloc_args) {
                    Ok(val) => val.as_f64().unwrap_or(0.0) as u32,
                    Err(err) => {
                        return Err(GuestRuntimeError::Trap {
                            function: GUEST_EXPORT_ALLOC,
                            message: format!("{err:?}"),
                        });
                    }
                };
                Self::web_write_mem(web_memory, ptr, &encoded)?;
                let args: Array = Array::new();
                args.push(&JsValue::from_f64(f64::from(ptr)));
                args.push(&JsValue::from_f64(f64::from(len)));
                let res: Result<JsValue, JsValue> =
                    Reflect::apply(&restore_fn, &JsValue::NULL, &args);
                let free_args: Array = Array::new();
                free_args.push(&JsValue::from_f64(f64::from(ptr)));
                free_args.push(&JsValue::from_f64(f64::from(len)));
                free_args.push(&JsValue::from_f64(4.0));
                let _: Result<JsValue, JsValue> =
                    Reflect::apply(&dealloc_fn, &JsValue::NULL, &free_args);
                res
            };
            let captured: Option<String> = self.take_error_log();
            self.record_call_telemetry(budget);
            let code: u32 = match call_res {
                Ok(val) => val.as_f64().unwrap_or(1.0) as u32,
                Err(err) => {
                    return Err(GuestRuntimeError::Trap {
                        function: GUEST_EXPORT_RESTORE_STATE,
                        message: Self::format_trap_message(
                            &format!("{err:?}"),
                            captured.as_deref(),
                        ),
                    });
                }
            };
            if code != 0 {
                return Err(GuestRuntimeError::GuestErrorCode {
                    function: GUEST_EXPORT_RESTORE_STATE,
                    code,
                });
            }
            Ok(())
        }
    }

    /// Invokes best-effort `euv_app_shutdown` cleanup on this guest instance without propagating traps.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    pub fn shutdown(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.clear_error_log();
            let Self {
                config,
                store,
                fn_shutdown,
                ..
            } = self;
            let _: Result<(), wasmi::Error> = store.set_fuel(config.get_snapshot_fuel());
            let _: Result<(), wasmi::Error> = fn_shutdown.call(store, ());
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            self.clear_error_log();
            let Self {
                web_instance,
                web_closures,
                ..
            } = self;
            if let Ok(shutdown_fn) = Self::web_export_fn(web_instance, GUEST_EXPORT_SHUTDOWN) {
                let _: Result<JsValue, JsValue> =
                    Reflect::apply(&shutdown_fn, &JsValue::NULL, &Array::new());
            }
            web_closures.clear();
        }
    }

    /// Executes a read-only closure against the live `GuestHostBridge` attached to this runtime.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime reference.
    /// - `F` - Closure receiving `&dyn GuestHostBridge`.
    ///
    /// # Returns
    ///
    /// - `Option<R>` - Return value of `visit`, or `None` on targets without a host runtime bridge.
    pub(crate) fn with_bridge<R, F>(&self, visit: F) -> Option<R>
    where
        F: FnOnce(&dyn GuestHostBridge) -> R,
    {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { store, .. } = self;
            let bridge: &dyn GuestHostBridge = store.data().bridge.as_ref();
            Some(visit(bridge))
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let Self { web_bridge, .. } = self;
            let guard: Ref<'_, Box<dyn GuestHostBridge>> = web_bridge.try_borrow().ok()?;
            Some(visit(guard.as_ref()))
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Self, F) = (self, visit);
            None
        }
    }

    /// Invokes `visit` with a mutable reference to this runtime's bound `GuestHostBridge`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable runtime reference.
    /// - `F` - Closure receiving `&mut dyn GuestHostBridge`.
    ///
    /// # Returns
    ///
    /// - `Option<R>` - Return value of `visit`, or `None` on targets without a host runtime bridge.
    pub(crate) fn with_bridge_mut<R, F>(&mut self, visit: F) -> Option<R>
    where
        F: FnOnce(&mut dyn GuestHostBridge) -> R,
    {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { store, .. } = self;
            let bridge: &mut dyn GuestHostBridge = store.data_mut().bridge.as_mut();
            Some(visit(bridge))
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let Self { web_bridge, .. } = self;
            let mut guard: RefMut<'_, Box<dyn GuestHostBridge>> =
                web_bridge.try_borrow_mut().ok()?;
            Some(visit(guard.as_mut()))
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&mut Self, F) = (self, visit);
            None
        }
    }
}

/// Atomic hot-swap orchestration, background compilation, warm LKG rollback, and persistence lifecycle for `GuestHotSwapManager`.
impl GuestHotSwapManager {
    /// Creates a new `GuestHotSwapManager` with the given runtime sandbox configuration.
    ///
    /// # Arguments
    ///
    /// - `GuestRuntimeConfig` - Sandbox memory limits, fuel budgets, and event buffer cap.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle hot-swap manager.
    #[must_use]
    pub fn new(config: GuestRuntimeConfig) -> Self {
        let cap: usize = config.event_buffer_cap.max(1);
        Self {
            config,
            active: None,
            lkg_stack: VecDeque::with_capacity(GUEST_WARM_LKG_DEPTH + 1),
            staged: None,
            #[cfg(not(target_arch = "wasm32"))]
            staging_rx: None,
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            web_staging_result: None,
            event_buffer: VecDeque::with_capacity(cap),
            persistence: None,
            signature_key: None,
            quarantined_hashes: HashSet::new(),
            healthy_frames: 0,
            health_confirmed: false,
            state: GuestHotSwapState::Idle,
            last_init: None,
            last_viewport: Size::new(0.0, 0.0),
            last_scale_factor: 1.0,
            last_safe_area: [0.0; 4],
            last_dark_mode: false,
            swap_generation: 0,
            native_state_restore: None,
            last_native_envelope: None,
            version_history: Vec::new(),
            version_blobs: HashMap::new(),
            last_error: None,
            error_seq: 0,
            last_lkg_rollback_error_seq: 0,
        }
    }

    /// Returns the monotonic guest swap generation counter incremented on every activation, swap, rollback, and detach.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Current monotonic guest swap generation.
    #[must_use]
    pub fn swap_generation(&self) -> u64 {
        let Self {
            swap_generation, ..
        } = self;
        *swap_generation
    }

    /// Increments the monotonic guest swap generation counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    pub(crate) fn bump_swap_generation(&mut self) {
        let Self {
            swap_generation, ..
        } = self;
        *swap_generation = swap_generation.saturating_add(1);
    }

    /// Cancels any in-flight background compilation job and discards any staged module awaiting commit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    pub(crate) fn cancel_staging(&mut self) {
        {
            let Self {
                staged,
                #[cfg(not(target_arch = "wasm32"))]
                staging_rx,
                #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
                web_staging_result,
                ..
            } = self;
            let _: Option<StagedGuestModule> = staged.take();
            #[cfg(not(target_arch = "wasm32"))]
            {
                *staging_rx = None;
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            {
                *web_staging_result = None;
            }
        }
        self.sync_active_state();
    }

    /// Registers or clears the native state restore callback invoked when detaching back to built-in native UI.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `Option<NativeStateRestoreHook>` - Optional native restore hook.
    pub(crate) fn set_native_state_restore(&mut self, hook: Option<NativeStateRestoreHook>) {
        let Self {
            native_state_restore,
            ..
        } = self;
        *native_state_restore = hook;
    }

    /// Returns the registered native restore hook paired with the fallback envelope when present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<(NativeStateRestoreHook, Option<GuestSwapEnvelope>)>` - Restore callback and cached fallback envelope.
    #[must_use]
    pub(crate) fn native_state_restore_pair(
        &self,
    ) -> Option<(NativeStateRestoreHook, Option<GuestSwapEnvelope>)> {
        let Self {
            native_state_restore,
            last_native_envelope,
            ..
        } = self;
        native_state_restore
            .clone()
            .map(|cb: NativeStateRestoreHook| (cb, last_native_envelope.clone()))
    }

    /// Signs a SHA-256-verified artifact payload with this manager's configured HMAC key, if one is installed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&[u8]` - Already SHA-256-verified raw WebAssembly payload bytes.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Computed HMAC-SHA256 release signature when `signature_key` is configured.
    #[must_use]
    pub(crate) fn sign_verified_payload_if_keyed(&self, bytes: &[u8]) -> Option<String> {
        let Self { signature_key, .. } = self;
        signature_key
            .as_deref()
            .map(|key: &[u8]| sign_release_payload(bytes, key))
    }

    /// Verifies a proxy `ReleaseManifest` against this manager's HMAC key (if configured) and derives the verified blob signature.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&ReleaseManifest` - Signed release manifest carrying the guest artifact.
    /// - `&[u8]` - Verified guest WebAssembly payload bytes matching the manifest digest.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, GuestRuntimeError>` - Verified blob signature when keyed, `Ok(None)` when unkeyed, or `InvalidSignature` on mismatch.
    pub(crate) fn verify_manifest_and_sign_blob(
        &self,
        manifest: &ReleaseManifest,
        blob_bytes: &[u8],
    ) -> Result<Option<String>, GuestRuntimeError> {
        let Self { signature_key, .. } = self;
        let Some(key) = signature_key.as_deref() else {
            return Ok(None);
        };
        if manifest.verify_signature(key).is_err() {
            return Err(GuestRuntimeError::InvalidSignature);
        }
        Ok(Some(sign_release_payload(blob_bytes, key)))
    }

    /// Attaches an atomic disk persistence store and imports any previously quarantined digests and version history.
    ///
    /// # Arguments
    ///
    /// - `Self` - Manager builder value.
    /// - `GuestPersistenceStore` - Persistence store rooted in the host app data directory.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated manager with persistence attached.
    #[must_use]
    pub fn with_persistence(mut self, store: GuestPersistenceStore) -> Self {
        {
            let Self {
                persistence,
                quarantined_hashes,
                version_history,
                ..
            } = &mut self;
            if let Ok(Some(meta)) = store.load_metadata() {
                for hash in meta.quarantined_sha256s {
                    quarantined_hashes.insert(hash);
                }
            }
            if let Ok(persisted_versions) = store.list_versions() {
                *version_history = persisted_versions;
            }
            *persistence = Some(store);
        }
        self
    }

    /// Configures an HMAC-SHA256 verification key required for all staged and persisted guest bundles.
    ///
    /// # Arguments
    ///
    /// - `Self` - Manager builder value.
    /// - `Vec<u8>` - Trusted verification secret key bytes.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated manager enforcing release signature verification.
    #[must_use]
    pub fn with_signature_key(mut self, key: Vec<u8>) -> Self {
        {
            let Self { signature_key, .. } = &mut self;
            *signature_key = Some(key);
        }
        self
    }

    /// Returns the current observable `GuestHotSwapState`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `&GuestHotSwapState` - Current hot-swap lifecycle state.
    #[must_use]
    pub fn get_state(&self) -> &GuestHotSwapState {
        &self.state
    }

    /// Writes a new failure diagnostic to `last_error` and increments the monotonic `error_seq` counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `String` - Human-readable failure diagnostic message.
    fn write_last_error(&mut self, msg: String) {
        let Self {
            last_error,
            error_seq,
            ..
        } = self;
        *last_error = Some(msg);
        *error_seq = error_seq.saturating_add(1);
    }

    /// Records the latest stage or commit failure diagnostic and synchronizes the manager state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&GuestRuntimeError` - Failure encountered during staging or swap commit.
    fn record_failure(&mut self, err: &GuestRuntimeError) {
        self.write_last_error(err.to_string());
        self.sync_active_state();
    }

    /// Returns the most recent staging or commit failure diagnostic, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Failure message recorded by the latest failed stage or commit attempt.
    #[must_use]
    pub fn last_error(&self) -> Option<&str> {
        let Self { last_error, .. } = self;
        last_error.as_deref()
    }

    /// Returns the monotonic error sequence incremented every time `last_error` is written.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic error sequence number.
    #[must_use]
    pub fn error_seq(&self) -> u64 {
        let Self { error_seq, .. } = self;
        *error_seq
    }

    /// Returns `true` when the latest recorded error triggered an automatic warm LKG rollback, even after a subsequent healthy LKG render transitions `state` back to `Active`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if `error_seq` matches the latest automatic LKG rollback sequence.
    #[must_use]
    pub fn is_last_error_lkg_rollback(&self) -> bool {
        let Self {
            error_seq,
            last_lkg_rollback_error_seq,
            ..
        } = self;
        *error_seq > 0 && *last_lkg_rollback_error_seq == *error_seq
    }

    /// Clears the stored `last_error` diagnostic without altering `error_seq` or active runtime state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    pub fn clear_last_error(&mut self) {
        let Self { last_error, .. } = self;
        *last_error = None;
    }

    /// Returns fuel and linear-memory telemetry for the currently active guest runtime, if loaded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<GuestCallTelemetry>` - Active guest call telemetry snapshot.
    #[must_use]
    pub fn active_telemetry(&self) -> Option<GuestCallTelemetry> {
        let Self { active, .. } = self;
        active.as_ref().map(GuestAppRuntime::telemetry)
    }

    /// Returns the active `GuestRuntimeConfig`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `&GuestRuntimeConfig` - Configuration reference.
    #[must_use]
    pub fn get_config(&self) -> &GuestRuntimeConfig {
        &self.config
    }

    /// Returns `true` once the active guest instance has rendered `GUEST_HEALTH_CONFIRM_FRAMES` clean frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether active guest health is confirmed.
    #[must_use]
    pub const fn is_health_confirmed(&self) -> bool {
        let Self {
            health_confirmed, ..
        } = self;
        *health_confirmed
    }

    /// Returns the number of consecutive healthy rendered frames on the active guest instance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Healthy frame count.
    #[must_use]
    pub const fn healthy_frames(&self) -> u32 {
        let Self { healthy_frames, .. } = self;
        *healthy_frames
    }

    /// Returns a shared reference to the currently active `GuestAppRuntime`, if loaded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<&GuestAppRuntime>` - Active guest runtime handle.
    #[must_use]
    pub fn active_runtime(&self) -> Option<&GuestAppRuntime> {
        let Self { active, .. } = self;
        active.as_ref()
    }

    /// Returns a mutable reference to the currently active `GuestAppRuntime`, if loaded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<&mut GuestAppRuntime>` - Mutable active guest runtime handle.
    pub fn active_runtime_mut(&mut self) -> Option<&mut GuestAppRuntime> {
        let Self { active, .. } = self;
        active.as_mut()
    }

    /// Merges any persisted quarantined SHA-256 digests from the bound `GuestPersistenceStore` into `quarantined_hashes`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    pub(crate) fn merge_persistence_quarantine(&mut self) {
        let Self {
            persistence,
            quarantined_hashes,
            ..
        } = self;
        if let Some(store) = persistence.as_ref()
            && let Ok(Some(meta)) = store.load_metadata()
        {
            for digest in meta.quarantined_sha256s {
                let _: bool = quarantined_hashes.insert(digest);
            }
        }
    }

    /// Updates the active guest host bridge DPI scale factor when a guest runtime is loaded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `f32` - Active host display scale factor.
    pub(crate) fn set_bridge_scale_factor(&mut self, scale_factor: f32) {
        let Self { active, .. } = self;
        if let Some(runtime) = active.as_mut() {
            runtime.with_bridge_mut(|bridge: &mut dyn GuestHostBridge| {
                bridge.set_scale_factor(scale_factor);
            });
        }
    }

    /// Drains any completed asynchronous `GuestHostEvent` entries queued on the active guest host bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestHostEvent>` - FIFO list of host events ready for guest delivery.
    pub(crate) fn drain_bridge_host_events(&mut self) -> Vec<GuestHostEvent> {
        let Self { active, .. } = self;
        active
            .as_mut()
            .and_then(|runtime: &mut GuestAppRuntime| {
                runtime.with_bridge_mut(GuestHostBridge::drain_pending_host_events)
            })
            .unwrap_or_default()
    }

    /// Drains any queued host `WindowCommand` entries emitted by the active guest host bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowCommand>` - FIFO list of window commands ready for host application.
    pub(crate) fn drain_bridge_window_commands(&mut self) -> Vec<WindowCommand> {
        let Self { active, .. } = self;
        active
            .as_mut()
            .and_then(|runtime: &mut GuestAppRuntime| {
                runtime.with_bridge_mut(GuestHostBridge::drain_pending_window_commands)
            })
            .unwrap_or_default()
    }

    /// Drains any queued `GuestUpdaterCommand` entries emitted by the active guest host bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestUpdaterCommand>` - FIFO list of updater commands ready for host execution.
    pub(crate) fn drain_bridge_updater_commands(&mut self) -> Vec<GuestUpdaterCommand> {
        let Self { active, .. } = self;
        active
            .as_mut()
            .and_then(|runtime: &mut GuestAppRuntime| {
                runtime.with_bridge_mut(GuestHostBridge::drain_pending_updater_commands)
            })
            .unwrap_or_default()
    }

    /// Returns `true` when the active guest host bridge has completed asynchronous events awaiting delivery.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether pending host events exist on the active guest bridge.
    #[must_use]
    pub(crate) fn has_pending_bridge_host_events(&self) -> bool {
        let Self { active, .. } = self;
        active
            .as_ref()
            .and_then(|runtime: &GuestAppRuntime| {
                runtime.with_bridge(GuestHostBridge::has_pending_host_events)
            })
            .unwrap_or(false)
    }

    /// Returns the active guest's cached UTF-16 IME context `(text, sel_utf16_start, sel_utf16_len)`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<(String, usize, usize)>` - Cached guest IME context when active.
    #[must_use]
    pub(crate) fn active_bridge_ime_context(&self) -> Option<(String, usize, usize)> {
        let Self { active, .. } = self;
        active
            .as_ref()
            .and_then(|runtime: &GuestAppRuntime| {
                runtime.with_bridge(GuestHostBridge::active_ime_context)
            })
            .flatten()
    }

    /// Returns the active guest's cached logical IME cursor rectangle, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Cached guest IME cursor rectangle when active.
    #[must_use]
    pub(crate) fn active_bridge_ime_cursor_rect(&self) -> Option<Rect> {
        let Self { active, .. } = self;
        active
            .as_ref()
            .and_then(|runtime: &GuestAppRuntime| {
                runtime.with_bridge(GuestHostBridge::active_ime_cursor_rect)
            })
            .flatten()
    }

    /// Drains any pending guest IME context synchronization update from the active guest host bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<Option<(String, usize, usize)>>` - Pending IME context transition, if any.
    pub(crate) fn drain_bridge_ime_context(&mut self) -> Option<Option<(String, usize, usize)>> {
        let Self { active, .. } = self;
        active
            .as_mut()
            .and_then(|runtime: &mut GuestAppRuntime| {
                runtime.with_bridge_mut(GuestHostBridge::drain_pending_ime_context)
            })
            .flatten()
    }

    /// Returns the ordered installed version history (newest first) merged from disk persistence and in-memory history.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Vec<GuestVersionHistoryEntry>` - Ordered installed version history with accurate `active` markers.
    #[must_use]
    pub fn version_history(&self) -> Vec<GuestVersionHistoryEntry> {
        let Self {
            active,
            persistence,
            version_history,
            ..
        } = self;
        let active_sha: &str = active
            .as_ref()
            .map(|rt: &GuestAppRuntime| rt.sha256.as_str())
            .unwrap_or("");
        let mut merged: Vec<GuestVersionHistoryEntry> = persistence
            .as_ref()
            .and_then(|store: &GuestPersistenceStore| store.list_versions().ok())
            .filter(|list: &Vec<GuestVersionHistoryEntry>| !list.is_empty())
            .unwrap_or_else(|| version_history.clone());
        for mem_item in version_history.iter() {
            if !merged
                .iter()
                .any(|item: &GuestVersionHistoryEntry| item.sha256 == mem_item.sha256)
            {
                merged.push(mem_item.clone());
            }
        }
        for item in merged.iter_mut() {
            item.active = !active_sha.is_empty() && item.sha256 == active_sha;
        }
        if merged.len() > GUEST_VERSION_HISTORY_CAP {
            merged.truncate(GUEST_VERSION_HISTORY_CAP);
        }
        merged
    }

    /// Returns the download source tag (`"github"`, `"proxy"`, `"local"`, or empty) of the currently active guest runtime.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active download source tag.
    #[must_use]
    pub fn active_source(&self) -> &str {
        let Self { active, .. } = self;
        active
            .as_ref()
            .map(|rt: &GuestAppRuntime| rt.source.as_str())
            .unwrap_or("")
    }

    /// Returns the SHA-256 hex digest of the currently active guest runtime (or empty string when built-in is running).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active module SHA-256 digest.
    #[must_use]
    pub fn active_sha256(&self) -> &str {
        let Self { active, .. } = self;
        active
            .as_ref()
            .map(|rt: &GuestAppRuntime| rt.sha256.as_str())
            .unwrap_or("")
    }

    /// Records a committed guest module into the in-memory version history and content-addressed blob cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&StagedGuestModule` - Committed staged module descriptor and bytes.
    fn record_history_in_memory(&mut self, staged: &StagedGuestModule) {
        let Self {
            version_history,
            version_blobs,
            ..
        } = self;
        let _: Option<Vec<u8>> =
            version_blobs.insert(staged.sha256.clone(), staged.wasm_bytes.clone());
        let src: String = if staged.source.trim().is_empty() {
            GUEST_SOURCE_LOCAL.to_string()
        } else {
            staged.source.trim().to_string()
        };
        let installed_at_ms: u64 = {
            #[cfg(not(target_arch = "wasm32"))]
            {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|dur: Duration| dur.as_millis() as u64)
                    .unwrap_or(0)
            }
            #[cfg(target_arch = "wasm32")]
            {
                0
            }
        };
        version_history.retain(|item: &GuestVersionHistoryEntry| item.sha256 != staged.sha256);
        for item in version_history.iter_mut() {
            item.active = false;
        }
        let mut entry: GuestVersionHistoryEntry = GuestVersionHistoryEntry::new(
            staged.version.clone(),
            staged.sha256.clone(),
            src,
            staged.source_url.clone(),
            staged.wasm_bytes.len() as u64,
            installed_at_ms,
            true,
        );
        let _: &mut GuestVersionHistoryEntry = entry.set_signature(staged.signature.clone());
        version_history.insert(0, entry);
        if version_history.len() > GUEST_VERSION_HISTORY_CAP {
            let dropped: Vec<GuestVersionHistoryEntry> =
                version_history.drain(GUEST_VERSION_HISTORY_CAP..).collect();
            for item in dropped {
                let _: Option<Vec<u8>> = version_blobs.remove(&item.sha256);
            }
        }
    }

    /// Stages a previously installed historical version by its lowercase SHA-256 digest for immediate frame-boundary hot-swap.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&str` - Lowercase SHA-256 hex digest from `version_history()`.
    ///
    /// # Returns
    ///
    /// - `Result<GuestVersionHistoryEntry, GuestRuntimeError>` - Target historical entry queued for atomic swap.
    pub fn stage_version_by_sha256(
        &mut self,
        sha256: &str,
    ) -> Result<GuestVersionHistoryEntry, GuestRuntimeError> {
        let target_sha: String = sha256.trim().to_string();
        if target_sha.is_empty() {
            return Err(GuestRuntimeError::NoStagedModule);
        }
        let mem_lookup: Option<(GuestVersionHistoryEntry, Vec<u8>)> = {
            let Self {
                version_history,
                version_blobs,
                ..
            } = self;
            version_blobs.get(&target_sha).map(|bytes: &Vec<u8>| {
                let entry: GuestVersionHistoryEntry = version_history
                    .iter()
                    .find(|item: &&GuestVersionHistoryEntry| item.sha256 == target_sha)
                    .cloned()
                    .unwrap_or_else(|| {
                        GuestVersionHistoryEntry::new(
                            String::new(),
                            target_sha.clone(),
                            GUEST_SOURCE_LOCAL.to_string(),
                            String::new(),
                            bytes.len() as u64,
                            0,
                            false,
                        )
                    });
                (entry, bytes.clone())
            })
        };
        let (entry, wasm_bytes): (GuestVersionHistoryEntry, Vec<u8>) = match mem_lookup {
            Some(found) => found,
            None => {
                let disk_lookup: Option<(GuestVersionHistoryEntry, Vec<u8>)> = {
                    let Self { persistence, .. } = self;
                    match persistence.as_ref() {
                        Some(store) => store.load_version_bytes(&target_sha)?,
                        None => None,
                    }
                };
                match disk_lookup {
                    Some(found) => found,
                    None => return Err(GuestRuntimeError::NoStagedModule),
                }
            }
        };
        {
            let Self {
                quarantined_hashes, ..
            } = self;
            let _: bool = quarantined_hashes.remove(&target_sha);
        }
        let ver_label: String = if entry.version.is_empty() {
            format!("0.0.0-{}", SafeSync::utf8_prefix(&target_sha, 8))
        } else {
            entry.version.clone()
        };
        let sig_opt: Option<String> = if !entry.signature.is_empty() {
            Some(entry.signature.clone())
        } else {
            let Self { persistence, .. } = self;
            persistence
                .as_ref()
                .and_then(|store: &GuestPersistenceStore| store.load_metadata().ok().flatten())
                .and_then(|meta: GuestPersistenceMetadata| {
                    if meta.active_sha256 == target_sha && !meta.active_signature.is_empty() {
                        Some(meta.active_signature)
                    } else if meta.lkg_sha256.as_deref() == Some(target_sha.as_str()) {
                        meta.lkg_signature.filter(|sig: &String| !sig.is_empty())
                    } else {
                        None
                    }
                })
        };
        self.stage_wasm_bytes_async_with_source(
            wasm_bytes,
            ver_label,
            Some(target_sha),
            sig_opt,
            entry.source.clone(),
            entry.source_url.clone(),
        )?;
        Ok(entry)
    }

    /// Returns the number of warm last-known-good guest instances currently retained for instant rollback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Warm LKG stack depth (`0..=GUEST_WARM_LKG_DEPTH`).
    #[must_use]
    pub fn lkg_depth(&self) -> usize {
        let Self { lkg_stack, .. } = self;
        lkg_stack.len()
    }

    /// Returns `true` when `sha256` has been quarantined due to a prior crash or trap.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Lowercase SHA-256 hex digest.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the digest is quarantined.
    #[must_use]
    pub fn is_quarantined(&self, sha256: &str) -> bool {
        let Self {
            quarantined_hashes, ..
        } = self;
        quarantined_hashes.contains(sha256)
    }

    /// Returns a sorted list of all lowercase SHA-256 hex digests currently quarantined by this manager.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Sorted quarantined SHA-256 digests.
    #[must_use]
    pub fn quarantined_sha256s(&self) -> Vec<String> {
        let Self {
            quarantined_hashes, ..
        } = self;
        let mut hashes: Vec<String> = quarantined_hashes.iter().cloned().collect();
        hashes.sort();
        hashes
    }

    /// Returns the number of host events currently queued in the bounded swap replay ring buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Buffered event count.
    #[must_use]
    pub fn buffered_event_count(&self) -> usize {
        let Self { event_buffer, .. } = self;
        event_buffer.len()
    }

    /// Returns the most recently applied `GuestHostInit` descriptor, if any guest has been initialized.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Option<&GuestHostInit>` - Cached host init metadata.
    #[must_use]
    pub fn last_init(&self) -> Option<&GuestHostInit> {
        let Self { last_init, .. } = self;
        last_init.as_ref()
    }

    /// Returns the most recently rendered logical viewport size.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Size` - Last rendered viewport dimensions.
    #[must_use]
    pub const fn last_viewport(&self) -> Size {
        let Self { last_viewport, .. } = self;
        *last_viewport
    }

    /// Returns the most recently rendered DPI scale factor.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Last rendered scale factor.
    #[must_use]
    pub const fn last_scale_factor(&self) -> f32 {
        let Self {
            last_scale_factor, ..
        } = self;
        *last_scale_factor
    }

    /// Returns `true` when a verified, pre-compiled `StagedGuestModule` is ready for frame-boundary commit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `commit_staged_swap` can run immediately.
    #[must_use]
    pub fn has_staged_ready(&self) -> bool {
        let Self { staged, .. } = self;
        staged.is_some()
    }

    /// Returns `true` while an off-thread `StagedGuestModule::compile` job is in flight awaiting `poll_staged()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether background compilation is still running.
    #[must_use]
    pub fn is_staging(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                staging_rx, state, ..
            } = self;
            staging_rx.is_some() || matches!(state, GuestHotSwapState::Staging)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { state, .. } = self;
            matches!(state, GuestHotSwapState::Staging)
        }
    }

    /// Records a cleanly presented frame rendered by the active guest (such as the initial `commit_staged_swap` frame) and persists `confirm_healthy()` once `GUEST_HEALTH_CONFIRM_FRAMES` is reached.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    pub fn record_presented_frame(&mut self) {
        let should_sync: bool = {
            let Self {
                active,
                persistence,
                healthy_frames,
                health_confirmed,
                ..
            } = self;
            let Some(active_rt) = active.as_ref() else {
                return;
            };
            *healthy_frames = healthy_frames.saturating_add(1);
            if !*health_confirmed && *healthy_frames >= GUEST_HEALTH_CONFIRM_FRAMES {
                *health_confirmed = true;
                if let Some(store) = persistence {
                    let _: Result<(), GuestRuntimeError> =
                        store.confirm_healthy(active_rt.sha256.as_str());
                }
            }
            true
        };
        if should_sync {
            self.sync_active_state();
        }
    }

    /// Appends a host event to the bounded replay ring buffer (evicting the oldest event when full).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `GuestHostEvent` - Event envelope to retain for post-swap replay.
    pub fn push_event(&mut self, event: GuestHostEvent) {
        self.track_host_env_from_event(&event);
        let Self {
            config,
            event_buffer,
            ..
        } = self;
        let cap: usize = config.get_event_buffer_cap().max(1);
        while event_buffer.len() >= cap {
            let _: Option<GuestHostEvent> = event_buffer.pop_front();
        }
        event_buffer.push_back(event);
    }

    /// Updates cached host viewport, scale, safe-area, and theme values from an incoming `GuestHostEvent` so warm LKG rollbacks receive fresh environment state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&GuestHostEvent` - Incoming host event envelope.
    fn track_host_env_from_event(&mut self, event: &GuestHostEvent) {
        let Self {
            last_viewport,
            last_scale_factor,
            last_safe_area,
            last_dark_mode,
            ..
        } = self;
        match event {
            GuestHostEvent::Window(WindowEvent::Resized(_, phys_w, phys_h, scale)) => {
                let eff_scale: f32 = if scale.is_finite() && *scale > 0.0 {
                    scale.clamp(0.25, 16.0)
                } else if last_scale_factor.is_finite() && *last_scale_factor > 0.0 {
                    last_scale_factor.clamp(0.25, 16.0)
                } else {
                    1.0
                };
                *last_scale_factor = eff_scale;
                if *phys_w > 0 && *phys_h > 0 {
                    *last_viewport =
                        Size::new((*phys_w as f32) / eff_scale, (*phys_h as f32) / eff_scale);
                }
            }
            GuestHostEvent::Window(WindowEvent::SafeAreaChanged(_, insets)) => {
                *last_safe_area = [
                    insets.get_top(),
                    insets.get_right(),
                    insets.get_bottom(),
                    insets.get_left(),
                ];
            }
            GuestHostEvent::Window(WindowEvent::ThemeChanged(_, mode))
            | GuestHostEvent::System(SystemEvent::ThemeChanged(mode)) => {
                *last_dark_mode = *mode == ThemeMode::Dark;
            }
            _ => {}
        }
    }

    /// Restores `self.state` to reflect the currently active guest instance (or `Idle` when none is loaded).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    fn sync_active_state(&mut self) {
        let Self {
            active,
            healthy_frames,
            state,
            ..
        } = self;
        if let Some(active_rt) = active {
            if let GuestHotSwapState::Active {
                version,
                sha256,
                healthy_frames: state_frames,
            } = state
                && *version == active_rt.version
                && *sha256 == active_rt.sha256
            {
                *state_frames = *healthy_frames;
            } else {
                *state = GuestHotSwapState::Active {
                    version: active_rt.version.clone(),
                    sha256: active_rt.sha256.clone(),
                    healthy_frames: *healthy_frames,
                };
            }
        } else {
            *state = GuestHotSwapState::Idle;
        }
    }

    /// Synchronously verifies, compiles, instantiates, and initializes the initial guest application.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `Vec<u8>` - Raw WebAssembly binary bytes.
    /// - `String` - Application version string.
    /// - `Option<&str>` - Optional expected SHA-256 hex digest.
    /// - `Option<&str>` - Optional release HMAC-SHA256 signature.
    /// - `&GuestHostInit` - Initial host environment descriptor.
    /// - `Box<dyn GuestHostBridge>` - Live host capability bridge.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - Initialization result.
    pub fn load_initial(
        &mut self,
        wasm_bytes: Vec<u8>,
        version: String,
        expected_sha256: Option<&str>,
        signature: Option<&str>,
        init: &GuestHostInit,
        bridge: Box<dyn GuestHostBridge>,
    ) -> Result<(), GuestRuntimeError> {
        let staged: StagedGuestModule = {
            let Self {
                config,
                active,
                persistence,
                signature_key,
                quarantined_hashes,
                healthy_frames,
                health_confirmed,
                last_init,
                last_viewport,
                last_scale_factor,
                last_safe_area,
                last_dark_mode,
                swap_generation,
                ..
            } = self;
            let compiled: StagedGuestModule = StagedGuestModule::compile(
                wasm_bytes,
                version,
                expected_sha256,
                signature,
                signature_key.as_deref(),
                quarantined_hashes,
                config,
            )?;
            let mut runtime: GuestAppRuntime =
                GuestAppRuntime::instantiate(&compiled, config.clone(), bridge)?;
            runtime.init(init)?;
            if let Some(store) = persistence {
                let _: GuestPersistenceMetadata = store.record_active_with_source_and_host(
                    &compiled.version,
                    &compiled.sha256,
                    &compiled.signature,
                    (
                        &compiled.source,
                        &compiled.source_url,
                        init.get_host_version(),
                    ),
                    &compiled.wasm_bytes,
                )?;
            }
            *active = Some(runtime);
            *healthy_frames = 0;
            *health_confirmed = false;
            *last_init = Some(init.clone());
            if init.get_viewport_width() > 0.0 && init.get_viewport_height() > 0.0 {
                *last_viewport = Size::new(init.get_viewport_width(), init.get_viewport_height());
            }
            if init.get_scale_factor() > 0.0 {
                *last_scale_factor = init.get_scale_factor();
            }
            *last_safe_area = init.get_safe_area();
            *last_dark_mode = init.get_dark_mode();
            *swap_generation = swap_generation.saturating_add(1);
            compiled
        };
        {
            let Self { last_error, .. } = self;
            *last_error = None;
        }
        self.record_history_in_memory(&staged);
        self.sync_active_state();
        Ok(())
    }

    /// Starts non-blocking verification and eager WASM compilation with explicit download source metadata (`"github"`, `"proxy"`, or `"local"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `Vec<u8>` - Candidate raw WebAssembly binary bytes.
    /// - `String` - Candidate version string.
    /// - `Option<String>` - Optional expected lowercase SHA-256 hex digest.
    /// - `Option<String>` - Optional release HMAC-SHA256 signature.
    /// - `String` - Download source tag (`"github"`, `"proxy"`, or `"local"`).
    /// - `String` - Originating repository slug or update server URL.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - `Ok(())` once background staging has been launched.
    pub fn stage_wasm_bytes_async_with_source(
        &mut self,
        wasm_bytes: Vec<u8>,
        version: String,
        expected_sha256: Option<String>,
        signature: Option<String>,
        source: String,
        source_url: String,
    ) -> Result<(), GuestRuntimeError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self {
                config,
                staging_rx,
                signature_key,
                quarantined_hashes,
                state,
                last_error,
                ..
            } = self;
            if staging_rx.is_some() {
                return Err(GuestRuntimeError::AlreadyStaging);
            }
            if let Some(expected) = expected_sha256.as_deref()
                && quarantined_hashes.contains(expected)
            {
                return Err(GuestRuntimeError::QuarantinedHash(expected.to_string()));
            }
            let actual_sha256: String = sha256_hex(&wasm_bytes);
            if quarantined_hashes.contains(&actual_sha256) {
                return Err(GuestRuntimeError::QuarantinedHash(actual_sha256));
            }
            *last_error = None;
            let (tx, rx): GuestStagingChannel = channel();
            let worker_config: GuestRuntimeConfig = config.clone();
            let verify_key: Option<Vec<u8>> = signature_key.clone();
            let quarantined: HashSet<String> = quarantined_hashes.clone();
            *staging_rx = Some(rx);
            *state = GuestHotSwapState::Staging;
            let _handle: JoinHandle<()> = spawn(move || {
                let result: GuestStagingResult = StagedGuestModule::compile(
                    wasm_bytes,
                    version,
                    expected_sha256.as_deref(),
                    signature.as_deref(),
                    verify_key.as_deref(),
                    &quarantined,
                    &worker_config,
                )
                .map(|compiled: StagedGuestModule| compiled.with_source(source, source_url));
                let _: Result<(), SendError<GuestStagingResult>> = tx.send(result);
                notify_frame_needed();
            });
            Ok(())
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let Self {
                config,
                web_staging_result,
                signature_key,
                quarantined_hashes,
                state,
                last_error,
                ..
            } = self;
            if web_staging_result.is_some() {
                return Err(GuestRuntimeError::AlreadyStaging);
            }
            if let Some(expected) = expected_sha256.as_deref()
                && quarantined_hashes.contains(expected)
            {
                return Err(GuestRuntimeError::QuarantinedHash(expected.to_string()));
            }
            if wasm_bytes.len() > config.max_wasm_bytes {
                return Err(GuestRuntimeError::BinaryTooLarge {
                    actual: wasm_bytes.len(),
                    limit: config.max_wasm_bytes,
                });
            }
            let actual_sha256: String = sha256_hex(&wasm_bytes);
            if let Some(expected) = expected_sha256.as_deref()
                && !constant_time_eq(actual_sha256.as_bytes(), expected.as_bytes())
            {
                return Err(GuestRuntimeError::ChecksumMismatch {
                    expected: expected.to_string(),
                    actual: actual_sha256,
                });
            }
            if quarantined_hashes.contains(&actual_sha256) {
                return Err(GuestRuntimeError::QuarantinedHash(actual_sha256));
            }
            *last_error = None;
            if let Some(key) = signature_key.as_deref() {
                let sig_str: &str = signature.as_deref().unwrap_or("");
                if !verify_release_signature(&wasm_bytes, sig_str, key) {
                    return Err(GuestRuntimeError::InvalidSignature);
                }
            }
            let sig_owned: String = signature.unwrap_or_default();
            let norm_source: String = if source.trim().is_empty() {
                GUEST_SOURCE_LOCAL.to_string()
            } else {
                source.trim().to_string()
            };
            let norm_url: String = source_url.trim().to_string();
            let result_slot: Rc<RefCell<Option<GuestStagingResult>>> = Rc::new(RefCell::new(None));
            let ok_slot: Rc<RefCell<Option<GuestStagingResult>>> = Rc::clone(&result_slot);
            let err_slot: Rc<RefCell<Option<GuestStagingResult>>> = Rc::clone(&result_slot);
            let js_bytes: Uint8Array = Uint8Array::from(wasm_bytes.as_slice());
            let compile_promise: Promise = WebAssembly::compile(&js_bytes.into());
            let on_ok: JsValue = Closure::once_into_js(move |mod_val: JsValue| {
                let outcome: GuestStagingResult = match mod_val.dyn_into::<WebAssembly::Module>() {
                    Ok(web_module) => Ok(StagedGuestModule {
                        version,
                        sha256: actual_sha256,
                        signature: sig_owned,
                        source: norm_source,
                        source_url: norm_url,
                        wasm_bytes,
                        web_module,
                    }),
                    Err(err) => Err(GuestRuntimeError::CompileFailed(format!("{err:?}"))),
                };
                if let Ok(mut guard) = ok_slot.try_borrow_mut() {
                    *guard = Some(outcome);
                }
                notify_frame_needed();
            });
            let on_err: JsValue = Closure::once_into_js(move |err_val: JsValue| {
                if let Ok(mut guard) = err_slot.try_borrow_mut() {
                    *guard = Some(Err(GuestRuntimeError::CompileFailed(format!(
                        "{err_val:?}"
                    ))));
                }
                notify_frame_needed();
            });
            web_attach_promise_then2(&compile_promise, &on_ok, &on_err);
            *web_staging_result = Some(result_slot);
            *state = GuestHotSwapState::Staging;
            notify_frame_needed();
            Ok(())
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (
                Vec<u8>,
                String,
                Option<String>,
                Option<String>,
                String,
                String,
            ) = (
                wasm_bytes,
                version,
                expected_sha256,
                signature,
                source,
                source_url,
            );
            Err(GuestRuntimeError::UnsupportedPlatform)
        }
    }

    /// Starts non-blocking off-thread verification and eager WASM compilation, waking the host frame loop upon completion.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `Vec<u8>` - Candidate raw WebAssembly binary bytes.
    /// - `String` - Candidate version string.
    /// - `Option<String>` - Optional expected lowercase SHA-256 hex digest.
    /// - `Option<String>` - Optional release HMAC-SHA256 signature.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - `Ok(())` once background staging has been launched.
    pub fn stage_wasm_bytes_async(
        &mut self,
        wasm_bytes: Vec<u8>,
        version: String,
        expected_sha256: Option<String>,
        signature: Option<String>,
    ) -> Result<(), GuestRuntimeError> {
        self.stage_wasm_bytes_async_with_source(
            wasm_bytes,
            version,
            expected_sha256,
            signature,
            GUEST_SOURCE_LOCAL.to_string(),
            String::new(),
        )
    }

    /// Polls the background compilation worker without blocking the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    ///
    /// # Returns
    ///
    /// - `Result<bool, GuestRuntimeError>` - `Ok(true)` when a verified staged module is ready to commit, `Ok(false)` while still compiling.
    pub fn poll_staged(&mut self) -> Result<bool, GuestRuntimeError> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let recv_outcome: Option<Result<GuestStagingResult, TryRecvError>> = {
                let Self {
                    staged, staging_rx, ..
                } = self;
                match staging_rx.take() {
                    Some(rx) => match rx.try_recv() {
                        Err(TryRecvError::Empty) => {
                            *staging_rx = Some(rx);
                            return Ok(false);
                        }
                        other => Some(other),
                    },
                    None => return Ok(staged.is_some()),
                }
            };
            match recv_outcome {
                Some(Ok(Ok(compiled))) => {
                    let Self {
                        staged,
                        state,
                        last_error,
                        ..
                    } = self;
                    *state = GuestHotSwapState::ReadyToCommit {
                        version: compiled.version.clone(),
                        sha256: compiled.sha256.clone(),
                    };
                    *staged = Some(compiled);
                    *last_error = None;
                    Ok(true)
                }
                Some(Ok(Err(err))) => {
                    self.record_failure(&err);
                    Err(err)
                }
                Some(Err(_)) | None => {
                    let err: GuestRuntimeError = GuestRuntimeError::CompileFailed(
                        "staging compiler worker disconnected".to_string(),
                    );
                    self.record_failure(&err);
                    Err(err)
                }
            }
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let outcome: Option<GuestStagingResult> = {
                let Self {
                    staged,
                    web_staging_result,
                    ..
                } = self;
                match web_staging_result.as_ref() {
                    Some(slot) => {
                        let ready: Option<GuestStagingResult> =
                            slot.try_borrow_mut().ok().and_then(
                                |mut guard: RefMut<'_, Option<GuestStagingResult>>| guard.take(),
                            );
                        if ready.is_some() {
                            *web_staging_result = None;
                        }
                        ready
                    }
                    None => return Ok(staged.is_some()),
                }
            };
            match outcome {
                Some(Ok(compiled)) => {
                    let Self {
                        staged,
                        state,
                        last_error,
                        ..
                    } = self;
                    *state = GuestHotSwapState::ReadyToCommit {
                        version: compiled.version.clone(),
                        sha256: compiled.sha256.clone(),
                    };
                    *staged = Some(compiled);
                    *last_error = None;
                    Ok(true)
                }
                Some(Err(err)) => {
                    self.record_failure(&err);
                    Err(err)
                }
                None => Ok(false),
            }
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let Self { staged, .. } = self;
            Ok(staged.is_some())
        }
    }

    /// Atomically commits a staged guest module at a frame boundary using an optional initial state snapshot when transitioning from native UI.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&GuestHostInit` - Host environment descriptor passed to `euv_app_init`.
    /// - `Box<dyn GuestHostBridge>` - Host capability bridge for the new guest instance.
    /// - `Option<&GuestSwapEnvelope>` - Optional native-to-guest state envelope restored before event replay and dry-run rendering when no prior guest is active.
    /// - `Size` - Viewport size for the mandatory dry-run render validation.
    /// - `f32` - Scale factor for the mandatory dry-run render validation.
    ///
    /// # Returns
    ///
    /// - `Result<DisplayList, GuestRuntimeError>` - Validated first `DisplayList` rendered by the new guest.
    pub fn commit_staged_swap_with_initial_snapshot(
        &mut self,
        init: &GuestHostInit,
        bridge: Box<dyn GuestHostBridge>,
        initial_snapshot: Option<&GuestSwapEnvelope>,
        dry_run_viewport: Size,
        dry_run_scale: f32,
    ) -> Result<DisplayList, GuestRuntimeError> {
        let staged: StagedGuestModule = {
            let Self { staged, .. } = self;
            match staged.take() {
                Some(module) => module,
                None => return Err(GuestRuntimeError::NoStagedModule),
            }
        };
        let snapshot_res: Result<Option<GuestSwapEnvelope>, GuestRuntimeError> = {
            let Self { active, .. } = self;
            match active.as_mut() {
                Some(old_runtime) => old_runtime.snapshot_state().map(Some),
                None => Ok(initial_snapshot.cloned()),
            }
        };
        let snapshot: Option<GuestSwapEnvelope> = match snapshot_res {
            Ok(env) => env,
            Err(err) => {
                self.record_failure(&err);
                return Err(err);
            }
        };
        let next_config: GuestRuntimeConfig = self.get_config().clone();
        let mut next: GuestAppRuntime =
            match GuestAppRuntime::instantiate(&staged, next_config, bridge) {
                Ok(runtime) => runtime,
                Err(err) => {
                    self.record_failure(&err);
                    return Err(err);
                }
            };
        if let Err(err) = next.init(init) {
            next.shutdown();
            self.record_failure(&err);
            return Err(err);
        }
        if let Some(envelope) = &snapshot
            && let Err(err) = next.restore_state(envelope)
        {
            next.shutdown();
            self.record_failure(&err);
            return Err(err);
        }
        let replay_err: Option<GuestRuntimeError> = {
            let Self { event_buffer, .. } = self;
            let mut first_err: Option<GuestRuntimeError> = None;
            for buffered in event_buffer.iter() {
                if let Err(err) = next.handle_event(buffered) {
                    first_err = Some(err);
                    break;
                }
            }
            first_err
        };
        if let Some(err) = replay_err {
            next.shutdown();
            self.record_failure(&err);
            return Err(err);
        }
        let mut dry_list: DisplayList = DisplayList::default();
        if let Err(err) = next.render_into(dry_run_viewport, dry_run_scale, &mut dry_list) {
            next.shutdown();
            self.record_failure(&err);
            return Err(err);
        }
        let persist_err: Option<GuestRuntimeError> = {
            let Self { persistence, .. } = self;
            if let Some(store) = persistence {
                store
                    .record_active_with_source_and_host(
                        &staged.version,
                        &staged.sha256,
                        &staged.signature,
                        (&staged.source, &staged.source_url, init.get_host_version()),
                        &staged.wasm_bytes,
                    )
                    .err()
            } else {
                None
            }
        };
        if let Some(err) = persist_err {
            next.shutdown();
            self.record_failure(&err);
            return Err(err);
        }
        {
            let Self {
                active,
                lkg_stack,
                event_buffer,
                healthy_frames,
                health_confirmed,
                last_init,
                last_viewport,
                last_scale_factor,
                last_safe_area,
                last_dark_mode,
                swap_generation,
                last_native_envelope,
                last_error,
                ..
            } = self;
            event_buffer.clear();
            if active.is_none() && initial_snapshot.is_some() {
                *last_native_envelope = initial_snapshot.cloned();
            }
            if let Some(old_runtime) = active.replace(next) {
                lkg_stack.push_front(old_runtime);
                while lkg_stack.len() > GUEST_WARM_LKG_DEPTH {
                    if let Some(mut evicted) = lkg_stack.pop_back() {
                        evicted.shutdown();
                    }
                }
            }
            *healthy_frames = 0;
            *health_confirmed = false;
            *last_init = Some(init.clone());
            *last_viewport = dry_run_viewport;
            *last_scale_factor = dry_run_scale;
            *last_safe_area = init.get_safe_area();
            *last_dark_mode = init.get_dark_mode();
            *swap_generation = swap_generation.saturating_add(1);
            *last_error = None;
        }
        self.sync_active_state();
        self.record_history_in_memory(&staged);
        Ok(dry_list)
    }

    /// Atomically commits a staged guest module at a frame boundary with state migration, event replay, and dry-run render validation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&GuestHostInit` - Host environment descriptor passed to `euv_app_init`.
    /// - `Box<dyn GuestHostBridge>` - Host capability bridge for the new guest instance.
    /// - `Size` - Viewport size for the mandatory dry-run render validation.
    /// - `f32` - Scale factor for the mandatory dry-run render validation.
    ///
    /// # Returns
    ///
    /// - `Result<DisplayList, GuestRuntimeError>` - Validated first `DisplayList` rendered by the new guest.
    pub fn commit_staged_swap(
        &mut self,
        init: &GuestHostInit,
        bridge: Box<dyn GuestHostBridge>,
        dry_run_viewport: Size,
        dry_run_scale: f32,
    ) -> Result<DisplayList, GuestRuntimeError> {
        self.commit_staged_swap_with_initial_snapshot(
            init,
            bridge,
            None,
            dry_run_viewport,
            dry_run_scale,
        )
    }

    /// Immediately rolls back to the newest warm LKG instance, optionally quarantining the active digest and preserving live state and host environment.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&str` - Diagnostic reason recorded when fault-triggered.
    /// - `bool` - When `true`, quarantines the replaced active digest and transitions to `RolledBack`; when `false` (user-initiated), leaves hashes unquarantined and transitions cleanly to `Active`.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - `Ok(())` when warm LKG restoration succeeded.
    fn rollback_to_lkg_inner(
        &mut self,
        reason: &str,
        quarantine_faulty: bool,
    ) -> Result<(), GuestRuntimeError> {
        let Self {
            active,
            lkg_stack,
            persistence,
            quarantined_hashes,
            healthy_frames,
            health_confirmed,
            state,
            last_viewport,
            last_scale_factor,
            last_safe_area,
            last_dark_mode,
            swap_generation,
            version_history,
            last_error,
            error_seq,
            last_lkg_rollback_error_seq,
            ..
        } = self;
        let mut lkg: GuestAppRuntime = match lkg_stack.pop_front() {
            Some(prev) => prev,
            None => return Err(GuestRuntimeError::NoLkgAvailable),
        };
        let saved_state: Option<GuestSwapEnvelope> = if let Some(mut faulty) = active.take() {
            let snap: Option<GuestSwapEnvelope> = faulty.snapshot_state().ok();
            let bad_hash: String = faulty.sha256.clone();
            faulty.shutdown();
            if quarantine_faulty {
                quarantined_hashes.insert(bad_hash.clone());
                if let Some(store) = persistence {
                    let _: Result<GuestPersistenceMetadata, GuestRuntimeError> =
                        store.quarantine_and_rollback(&bad_hash);
                }
            } else if let Some(store) = persistence {
                let _: Result<(), GuestRuntimeError> = store.set_active_version_without_quarantine(
                    &lkg.version,
                    &lkg.sha256,
                    &lkg.signature,
                    &lkg.source,
                    &lkg.source_url,
                );
            }
            snap
        } else {
            None
        };
        if let Some(envelope) = saved_state.as_ref() {
            let _: Result<(), GuestRuntimeError> = lkg.restore_state(envelope);
        }
        let scale: f32 = if last_scale_factor.is_finite() && *last_scale_factor > 0.0 {
            last_scale_factor.clamp(0.25, 16.0)
        } else {
            1.0
        };
        let _: Option<()> = lkg.with_bridge_mut(|bridge: &mut dyn GuestHostBridge| {
            bridge.set_scale_factor(scale);
        });
        if last_viewport.get_width() > 0.0 && last_viewport.get_height() > 0.0 {
            let phys_w: u32 = (last_viewport.get_width() * scale).round().max(1.0) as u32;
            let phys_h: u32 = (last_viewport.get_height() * scale).round().max(1.0) as u32;
            let resize_ev: GuestHostEvent = GuestHostEvent::Window(WindowEvent::Resized(
                WindowId::new(1),
                phys_w,
                phys_h,
                scale,
            ));
            let _: Result<u32, GuestRuntimeError> = lkg.handle_event(&resize_ev);
        }
        let safe_ev: GuestHostEvent = GuestHostEvent::Window(WindowEvent::SafeAreaChanged(
            WindowId::new(1),
            SafeAreaInsets::new(
                last_safe_area[0],
                last_safe_area[1],
                last_safe_area[2],
                last_safe_area[3],
            ),
        ));
        let _: Result<u32, GuestRuntimeError> = lkg.handle_event(&safe_ev);
        let theme_ev: GuestHostEvent =
            GuestHostEvent::System(SystemEvent::ThemeChanged(if *last_dark_mode {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            }));
        let _: Result<u32, GuestRuntimeError> = lkg.handle_event(&theme_ev);
        let restored_ver: String = lkg.version.clone();
        let restored_hash: String = lkg.sha256.clone();
        for item in version_history.iter_mut() {
            item.active = !restored_hash.is_empty() && item.sha256 == restored_hash;
        }
        *active = Some(lkg);
        *healthy_frames = GUEST_HEALTH_CONFIRM_FRAMES;
        *health_confirmed = true;
        *swap_generation = swap_generation.saturating_add(1);
        if quarantine_faulty {
            *last_lkg_rollback_error_seq = *error_seq;
            *state = GuestHotSwapState::RolledBack {
                version: restored_ver,
                sha256: restored_hash,
                reason: reason.to_string(),
            };
        } else {
            *last_error = None;
            *last_lkg_rollback_error_seq = 0;
            *state = GuestHotSwapState::Active {
                version: restored_ver,
                sha256: restored_hash,
                healthy_frames: GUEST_HEALTH_CONFIRM_FRAMES,
            };
        }
        Ok(())
    }

    /// Immediately rolls back to the newest warm LKG instance, quarantining the faulty active SHA-256 digest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&str` - Diagnostic reason recorded in `GuestHotSwapState::RolledBack`.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - `Ok(())` when warm LKG restoration succeeded.
    pub fn rollback_to_lkg(&mut self, reason: &str) -> Result<(), GuestRuntimeError> {
        self.rollback_to_lkg_inner(reason, true)
    }

    /// Immediately rolls back to the newest warm LKG instance on user request without quarantining the previous version or recording a failure banner.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestRuntimeError>` - `Ok(())` when warm LKG restoration succeeded.
    pub(crate) fn rollback_to_lkg_user(&mut self) -> Result<(), GuestRuntimeError> {
        self.rollback_to_lkg_inner("", false)
    }

    /// Returns `true` when an execution error indicates a faulty guest that warrants LKG rollback.
    ///
    /// # Arguments
    ///
    /// - `&GuestRuntimeError` - Execution error to inspect.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for traps, fuel exhaustion, OOB memory access, bad guest error codes, or malformed ABI outputs.
    #[must_use]
    fn is_rollback_trigger(err: &GuestRuntimeError) -> bool {
        matches!(
            err,
            GuestRuntimeError::Trap { .. }
                | GuestRuntimeError::OutOfFuel { .. }
                | GuestRuntimeError::GuestErrorCode { .. }
                | GuestRuntimeError::MemoryOutOfBounds { .. }
                | GuestRuntimeError::Abi(_)
        )
    }

    /// Dispatches a `GuestHostEvent` to the active guest, automatically rolling back to warm LKG on trap/OOF.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&GuestHostEvent` - Host event envelope.
    ///
    /// # Returns
    ///
    /// - `Result<u32, GuestRuntimeError>` - Guest status flags, or error (after automatic LKG rollback if available).
    pub fn handle_event(&mut self, event: &GuestHostEvent) -> Result<u32, GuestRuntimeError> {
        self.track_host_env_from_event(event);
        let result: Result<u32, GuestRuntimeError> = {
            let Self { active, .. } = self;
            let Some(active_rt) = active.as_mut() else {
                return Err(GuestRuntimeError::NoActiveGuest);
            };
            active_rt.handle_event(event)
        };
        match result {
            Ok(flags) => Ok(flags),
            Err(err) => {
                if Self::is_rollback_trigger(&err) {
                    let err_msg: String = err.to_string();
                    self.write_last_error(err_msg.clone());
                    if self.lkg_depth() > 0 {
                        let _: Result<(), GuestRuntimeError> = self.rollback_to_lkg(&err_msg);
                    }
                }
                Err(err)
            }
        }
    }

    /// Executes `euv_app_tick` on the active guest, automatically rolling back to warm LKG on trap/OOF.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `u64` - Current monotonic timestamp in nanoseconds.
    /// - `u64` - Elapsed delta time in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `Result<GuestTickOutcome, GuestRuntimeError>` - Tick scheduling outcome, or error.
    pub fn tick(&mut self, now_ns: u64, dt_ns: u64) -> Result<GuestTickOutcome, GuestRuntimeError> {
        let result: Result<GuestTickOutcome, GuestRuntimeError> = {
            let Self { active, .. } = self;
            let Some(active_rt) = active.as_mut() else {
                return Err(GuestRuntimeError::NoActiveGuest);
            };
            active_rt.tick(now_ns, dt_ns)
        };
        match result {
            Ok(outcome) => Ok(outcome),
            Err(err) => {
                if Self::is_rollback_trigger(&err) {
                    let err_msg: String = err.to_string();
                    self.write_last_error(err_msg.clone());
                    if self.lkg_depth() > 0 {
                        let _: Result<(), GuestRuntimeError> = self.rollback_to_lkg(&err_msg);
                    }
                }
                Err(err)
            }
        }
    }

    /// Renders a frame into `out`, confirming health after `GUEST_HEALTH_CONFIRM_FRAMES` clean frames or rolling back to LKG on fault.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `Size` - Target logical viewport dimensions.
    /// - `f32` - Active DPI scale factor.
    /// - `&mut DisplayList` - Host display list destination.
    ///
    /// # Returns
    ///
    /// - `Result<bool, GuestRuntimeError>` - `Ok(true)` when updated, `Ok(false)` when unchanged, or error after auto-rollback.
    pub fn render_into(
        &mut self,
        viewport: Size,
        scale_factor: f32,
        out: &mut DisplayList,
    ) -> Result<bool, GuestRuntimeError> {
        let (active_sha256, render_res): (String, Result<bool, GuestRuntimeError>) = {
            let Self { active, .. } = self;
            let Some(active_rt) = active.as_mut() else {
                return Err(GuestRuntimeError::NoActiveGuest);
            };
            let sha: String = active_rt.sha256.clone();
            let res: Result<bool, GuestRuntimeError> =
                active_rt.render_into(viewport, scale_factor, out);
            (sha, res)
        };
        match render_res {
            Ok(changed) => {
                {
                    let Self {
                        persistence,
                        healthy_frames,
                        health_confirmed,
                        last_viewport,
                        last_scale_factor,
                        ..
                    } = self;
                    *last_viewport = viewport;
                    *last_scale_factor = scale_factor;
                    *healthy_frames = healthy_frames.saturating_add(1);
                    if !*health_confirmed && *healthy_frames >= GUEST_HEALTH_CONFIRM_FRAMES {
                        *health_confirmed = true;
                        if let Some(store) = persistence {
                            let _: Result<(), GuestRuntimeError> =
                                store.confirm_healthy(&active_sha256);
                        }
                    }
                }
                self.sync_active_state();
                Ok(changed)
            }
            Err(err) => {
                if Self::is_rollback_trigger(&err) {
                    let err_msg: String = err.to_string();
                    self.write_last_error(err_msg.clone());
                    if self.lkg_depth() > 0 {
                        let _: Result<(), GuestRuntimeError> = self.rollback_to_lkg(&err_msg);
                    }
                }
                Err(err)
            }
        }
    }

    /// Boots from persisted `<dir>/hot_app/` state, handling semver retirement, crash-loop quarantine, and LKG recovery.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable manager reference.
    /// - `&str` - Built-in application version string.
    /// - `&GuestHostInit` - Initial host environment descriptor.
    /// - `F` - Factory producing a fresh `Box<dyn GuestHostBridge>` for each boot attempt.
    ///
    /// # Returns
    ///
    /// - `Result<GuestBootDecision, GuestRuntimeError>` - Final boot outcome after any automatic fallback.
    pub fn boot_from_persistence<F>(
        &mut self,
        builtin_version: &str,
        init: &GuestHostInit,
        mut bridge_factory: F,
    ) -> Result<GuestBootDecision, GuestRuntimeError>
    where
        F: FnMut() -> Box<dyn GuestHostBridge>,
    {
        let auto_rollback: bool = self.get_config().get_auto_rollback();
        let (store, verify_key, decision): (
            GuestPersistenceStore,
            Option<Vec<u8>>,
            GuestBootDecision,
        ) = {
            let Self {
                persistence,
                signature_key,
                ..
            } = self;
            let Some(store_ref) = persistence.clone() else {
                return Ok(GuestBootDecision::UseBuiltin);
            };
            let key_clone: Option<Vec<u8>> = signature_key.clone();
            let boot_dec: GuestBootDecision = store_ref.prepare_cold_start_with_policy(
                builtin_version,
                key_clone.as_deref(),
                auto_rollback,
            )?;
            (store_ref, key_clone, boot_dec)
        };
        match decision {
            GuestBootDecision::UseBuiltin => Ok(GuestBootDecision::UseBuiltin),
            GuestBootDecision::LoadActive {
                version,
                sha256,
                signature,
                wasm_bytes,
            } => {
                let boot_result: Result<GuestAppRuntime, GuestRuntimeError> = {
                    let Self {
                        config,
                        quarantined_hashes,
                        ..
                    } = self;
                    let compiled: Result<StagedGuestModule, GuestRuntimeError> =
                        StagedGuestModule::compile(
                            wasm_bytes.clone(),
                            version.clone(),
                            Some(&sha256),
                            (!signature.is_empty()).then_some(signature.as_str()),
                            verify_key.as_deref(),
                            quarantined_hashes,
                            config,
                        );
                    match compiled {
                        Ok(staged) => {
                            match GuestAppRuntime::instantiate(
                                &staged,
                                config.clone(),
                                bridge_factory(),
                            ) {
                                Ok(mut runtime) => match runtime.init(init) {
                                    Ok(()) => Ok(runtime),
                                    Err(err) => Err(err),
                                },
                                Err(err) => Err(err),
                            }
                        }
                        Err(err) => Err(err),
                    }
                };
                match boot_result {
                    Ok(runtime) => {
                        {
                            let Self {
                                active,
                                healthy_frames,
                                health_confirmed,
                                last_init,
                                last_viewport,
                                last_scale_factor,
                                last_safe_area,
                                last_dark_mode,
                                swap_generation,
                                last_error,
                                ..
                            } = self;
                            *active = Some(runtime);
                            *healthy_frames = 0;
                            *health_confirmed = false;
                            *last_init = Some(init.clone());
                            if init.get_viewport_width() > 0.0 && init.get_viewport_height() > 0.0 {
                                *last_viewport = Size::new(
                                    init.get_viewport_width(),
                                    init.get_viewport_height(),
                                );
                            }
                            if init.get_scale_factor() > 0.0 {
                                *last_scale_factor = init.get_scale_factor();
                            }
                            *last_safe_area = init.get_safe_area();
                            *last_dark_mode = init.get_dark_mode();
                            *swap_generation = swap_generation.saturating_add(1);
                            *last_error = None;
                        }
                        self.sync_active_state();
                        Ok(GuestBootDecision::LoadActive {
                            version,
                            sha256,
                            signature,
                            wasm_bytes,
                        })
                    }
                    Err(err) => {
                        {
                            let Self {
                                quarantined_hashes,
                                last_error,
                                error_seq,
                                ..
                            } = self;
                            *last_error = Some(err.to_string());
                            *error_seq = error_seq.saturating_add(1);
                            quarantined_hashes.insert(sha256.clone());
                        }
                        let _: Result<GuestPersistenceMetadata, GuestRuntimeError> =
                            store.quarantine_and_rollback(&sha256);
                        let fallback: GuestBootDecision = store.prepare_cold_start_with_policy(
                            builtin_version,
                            verify_key.as_deref(),
                            true,
                        )?;
                        if let GuestBootDecision::LoadActive {
                            version: lkg_ver,
                            sha256: lkg_hash,
                            signature: lkg_sig,
                            wasm_bytes: lkg_bytes,
                        } = fallback
                        {
                            let lkg_boot: Result<GuestAppRuntime, GuestRuntimeError> = {
                                let Self {
                                    config,
                                    quarantined_hashes,
                                    ..
                                } = self;
                                StagedGuestModule::compile(
                                    lkg_bytes.clone(),
                                    lkg_ver.clone(),
                                    Some(&lkg_hash),
                                    (!lkg_sig.is_empty()).then_some(lkg_sig.as_str()),
                                    verify_key.as_deref(),
                                    quarantined_hashes,
                                    config,
                                )
                                .and_then(
                                    |staged: StagedGuestModule| {
                                        let mut runtime: GuestAppRuntime =
                                            GuestAppRuntime::instantiate(
                                                &staged,
                                                config.clone(),
                                                bridge_factory(),
                                            )?;
                                        runtime.init(init)?;
                                        Ok(runtime)
                                    },
                                )
                            };
                            match lkg_boot {
                                Ok(runtime) => {
                                    {
                                        let Self {
                                            active,
                                            healthy_frames,
                                            health_confirmed,
                                            last_init,
                                            last_viewport,
                                            last_scale_factor,
                                            last_safe_area,
                                            last_dark_mode,
                                            swap_generation,
                                            ..
                                        } = self;
                                        *active = Some(runtime);
                                        *healthy_frames = GUEST_HEALTH_CONFIRM_FRAMES;
                                        *health_confirmed = true;
                                        *last_init = Some(init.clone());
                                        if init.get_viewport_width() > 0.0
                                            && init.get_viewport_height() > 0.0
                                        {
                                            *last_viewport = Size::new(
                                                init.get_viewport_width(),
                                                init.get_viewport_height(),
                                            );
                                        }
                                        if init.get_scale_factor() > 0.0 {
                                            *last_scale_factor = init.get_scale_factor();
                                        }
                                        *last_safe_area = init.get_safe_area();
                                        *last_dark_mode = init.get_dark_mode();
                                        *swap_generation = swap_generation.saturating_add(1);
                                    }
                                    self.sync_active_state();
                                    return Ok(GuestBootDecision::LoadLkg {
                                        version: lkg_ver,
                                        sha256: lkg_hash,
                                        signature: lkg_sig,
                                        wasm_bytes: lkg_bytes,
                                        quarantined_sha256: Some(sha256),
                                    });
                                }
                                Err(lkg_err) => {
                                    {
                                        let Self {
                                            quarantined_hashes,
                                            last_error,
                                            error_seq,
                                            ..
                                        } = self;
                                        *last_error = Some(lkg_err.to_string());
                                        *error_seq = error_seq.saturating_add(1);
                                        quarantined_hashes.insert(lkg_hash.clone());
                                    }
                                    let _: Result<GuestPersistenceMetadata, GuestRuntimeError> =
                                        store.quarantine_and_rollback(&lkg_hash);
                                }
                            }
                        }
                        self.sync_active_state();
                        Ok(GuestBootDecision::UseBuiltin)
                    }
                }
            }
            GuestBootDecision::LoadLkg {
                version,
                sha256,
                signature,
                wasm_bytes,
                quarantined_sha256,
            } => {
                let lkg_boot: Result<GuestAppRuntime, GuestRuntimeError> = {
                    let Self {
                        config,
                        quarantined_hashes,
                        ..
                    } = self;
                    if let Some(bad_hash) = &quarantined_sha256 {
                        quarantined_hashes.insert(bad_hash.clone());
                    }
                    StagedGuestModule::compile(
                        wasm_bytes.clone(),
                        version.clone(),
                        Some(&sha256),
                        (!signature.is_empty()).then_some(signature.as_str()),
                        verify_key.as_deref(),
                        quarantined_hashes,
                        config,
                    )
                    .and_then(|staged: StagedGuestModule| {
                        let mut runtime: GuestAppRuntime = GuestAppRuntime::instantiate(
                            &staged,
                            config.clone(),
                            bridge_factory(),
                        )?;
                        runtime.init(init)?;
                        Ok(runtime)
                    })
                };
                match lkg_boot {
                    Ok(runtime) => {
                        {
                            let Self {
                                active,
                                healthy_frames,
                                health_confirmed,
                                last_init,
                                last_viewport,
                                last_scale_factor,
                                last_safe_area,
                                last_dark_mode,
                                swap_generation,
                                ..
                            } = self;
                            *active = Some(runtime);
                            *healthy_frames = GUEST_HEALTH_CONFIRM_FRAMES;
                            *health_confirmed = true;
                            *last_init = Some(init.clone());
                            if init.get_viewport_width() > 0.0 && init.get_viewport_height() > 0.0 {
                                *last_viewport = Size::new(
                                    init.get_viewport_width(),
                                    init.get_viewport_height(),
                                );
                            }
                            if init.get_scale_factor() > 0.0 {
                                *last_scale_factor = init.get_scale_factor();
                            }
                            *last_safe_area = init.get_safe_area();
                            *last_dark_mode = init.get_dark_mode();
                            *swap_generation = swap_generation.saturating_add(1);
                        }
                        self.sync_active_state();
                        Ok(GuestBootDecision::LoadLkg {
                            version,
                            sha256,
                            signature,
                            wasm_bytes,
                            quarantined_sha256,
                        })
                    }
                    Err(lkg_err) => {
                        {
                            let Self {
                                quarantined_hashes,
                                last_error,
                                error_seq,
                                ..
                            } = self;
                            *last_error = Some(lkg_err.to_string());
                            *error_seq = error_seq.saturating_add(1);
                            quarantined_hashes.insert(sha256.clone());
                        }
                        let _: Result<GuestPersistenceMetadata, GuestRuntimeError> =
                            store.quarantine_and_rollback(&sha256);
                        self.sync_active_state();
                        Ok(GuestBootDecision::UseBuiltin)
                    }
                }
            }
        }
    }
}
