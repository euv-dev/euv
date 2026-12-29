use super::*;

/// Configuration for the read-only Hyperlane HTTP + SSE update server (never holds signing keys).
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct UpdateServerConfig {
    /// Local filesystem store root containing `staging/`, `blobs/`, `releases/`, `channels/`, and `state/`.
    pub(crate) store_root: PathBuf,
    /// Bind host address (default `127.0.0.1`).
    pub(crate) host: String,
    /// Bind TCP port (`0` selects an ephemeral port).
    #[get(type(copy))]
    pub(crate) port: u16,
    /// Maximum consecutive ports probed when `port > 0` is occupied (`0` uses `DEFAULT_PORT_SCAN_LIMIT`).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) max_port_scan: u16,
    /// Optional external reverse-proxy base URL (e.g. `https://ota.example.com/euv`).
    #[serde(default)]
    pub(crate) proxy_base: String,
    /// Optional default 3-tier update scope used when clients omit `?scope=` and `?abi=`.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) default_scope: Option<UpdateScopeArg>,
    /// SSE keep-alive heartbeat interval in milliseconds.
    #[get(type(copy))]
    pub(crate) heartbeat_ms: u64,
    /// SSE client reconnect retry hint in milliseconds.
    #[get(type(copy))]
    pub(crate) retry_ms: u64,
    /// Bounded per-topic SSE `Last-Event-ID` replay buffer size.
    #[get(type(copy))]
    pub(crate) replay_capacity: usize,
    /// Filesystem pointer watcher polling interval in milliseconds.
    #[get(type(copy))]
    pub(crate) watch_poll_ms: u64,
    /// Maximum allowed artifact byte size enforced during staging and publishing.
    #[get(type(copy))]
    pub(crate) max_artifact_bytes: u64,
    /// When `true`, initializes the store, validates bind readiness, and exits immediately.
    #[get(type(copy))]
    pub(crate) once: bool,
}

/// Atomically swapped active release pointer persisted in `channels/<project>/<channel>/active.json`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ChannelPointer {
    /// Logical project identifier.
    pub(crate) project: String,
    /// Release channel name.
    pub(crate) channel: String,
    /// Compatibility track label.
    pub(crate) track: String,
    /// Strictly monotonic active release sequence number.
    #[get(type(copy))]
    pub(crate) active_release_seq: u64,
    /// SHA-256 hex digest of the active signed `ReleaseManifest`.
    pub(crate) manifest_sha256: String,
    /// UNIX epoch timestamp in seconds of the atomic pointer swap.
    #[get(type(copy))]
    pub(crate) updated_at_unix: u64,
}

/// Persisted bounded event record written to `state/events/<project>/<channel>.jsonl`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct StoredReleaseEvent {
    /// Monotonic event identifier matching `event.to_release`.
    #[get(type(copy))]
    pub(crate) event_id: u64,
    /// Minimal `release.activated` metadata frame.
    pub(crate) event: ReleaseActivatedEvent,
}

/// Local filesystem update store managing `staging/`, `blobs/sha256/`, `releases/`, `channels/`, and `state/`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct UpdateStore {
    /// Root filesystem directory of the update store.
    pub(crate) root: PathBuf,
    /// Maximum allowed byte size for any single artifact (`0` disables cap).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) max_artifact_bytes: u64,
}

/// RAII writer lock guard owning `state/writer.lock` across multi-process CLI publish/rollback operations.
#[derive(Debug)]
pub(crate) struct UpdateWriterLockGuard {
    /// Lockfile path removed automatically on drop.
    pub(crate) lock_path: PathBuf,
    /// Unique owner token verified before unlinking on drop.
    pub(crate) owner_token: String,
}

/// Summary report emitted by `euv update stage`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct StageReport {
    /// Stage identifier inside `staging/`.
    pub(crate) stage_id: String,
    /// Logical project identifier.
    pub(crate) project: String,
    /// Target release channel.
    pub(crate) channel: String,
    /// Number of verified blobs staged.
    #[get(type(copy))]
    pub(crate) blob_count: usize,
    /// Total verified staged bytes.
    #[get(type(copy))]
    pub(crate) total_bytes: u64,
}

/// Summary report emitted by `euv update publish` and `euv update rollback`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct PublishReport {
    /// Logical project identifier.
    pub(crate) project: String,
    /// Release channel name.
    pub(crate) channel: String,
    /// Compatibility track name.
    pub(crate) track: String,
    /// Previous active release sequence (`0` if initial release).
    #[get(type(copy))]
    pub(crate) from_release: u64,
    /// Newly activated strictly monotonic release sequence.
    #[get(type(copy))]
    pub(crate) to_release: u64,
    /// Optional historical release sequence targeted when this publish is a rollback.
    #[new(skip)]
    #[get(skip)]
    pub(crate) rollback_of: Option<u64>,
    /// SHA-256 hex digest of the sealed signed manifest.
    pub(crate) manifest_sha256: String,
    /// Routes whose pinned dependency graphs changed.
    #[new(skip)]
    pub(crate) affected_routes: Vec<String>,
    /// Number of new blobs written into `blobs/sha256/`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) blobs_written: usize,
    /// Resolved 3-tier update scope label (`"component"`, `"page"`, or `"app"`).
    #[new(skip)]
    #[serde(default)]
    pub(crate) scope: String,
    /// Negotiated host ABI version for the published release (`1` for component/page, `2` for full app).
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) host_abi: u32,
}

/// Status summary for a single project/channel inside `UpdateStoreStatus`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ChannelStatusEntry {
    /// Logical project identifier.
    pub(crate) project: String,
    /// Channel name.
    pub(crate) channel: String,
    /// Current active channel pointer.
    pub(crate) pointer: ChannelPointer,
    /// Number of immutable release manifests stored under this channel.
    #[get(type(copy))]
    pub(crate) release_count: usize,
    /// Number of retained event log records under `state/events/`.
    #[get(type(copy))]
    pub(crate) event_count: usize,
}

/// Complete status snapshot emitted by `euv update status`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct UpdateStoreStatus {
    /// Store root path string.
    pub(crate) store_root: String,
    /// Total immutable blobs currently stored in `blobs/sha256/`.
    #[get(type(copy))]
    pub(crate) blob_count: usize,
    /// Total disk bytes occupied by immutable blobs.
    #[get(type(copy))]
    pub(crate) blob_total_bytes: u64,
    /// Active channel summaries.
    pub(crate) channels: Vec<ChannelStatusEntry>,
}

/// Machine-readable report emitted by `euv update serve`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct UpdateServerReport {
    /// Store root directory served.
    pub(crate) store_root: String,
    /// Bound HTTP base URL (e.g. `http://127.0.0.1:8787`).
    pub(crate) url: String,
    /// Manifest endpoint route template.
    pub(crate) manifest_route: String,
    /// Blob endpoint route template.
    pub(crate) blob_route: String,
    /// SSE events endpoint route template.
    pub(crate) events_route: String,
    /// Whether the server exited immediately after readiness validation (`--once`).
    #[get(type(copy))]
    pub(crate) once: bool,
    /// Originally requested TCP port before automatic occupied-port fallback.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) requested_port: u16,
    /// Actual bound TCP port selected by the OS or occupied-port fallback.
    #[new(skip)]
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) bound_port: u16,
    /// All advertised HTTP/HTTPS base URLs served by this update server instance.
    #[new(skip)]
    #[serde(default)]
    pub(crate) advertised_urls: Vec<String>,
}

/// Shared state mounted into Hyperlane routes for read-only manifest, blob, and SSE delivery.
#[cfg(feature = "update-server")]
#[derive(Clone)]
pub struct UpdateServerState {
    /// Backing atomic local filesystem update store.
    pub(crate) store: UpdateStore,
    /// Shared Hyperlane SSE pub/sub hub with bounded `Last-Event-ID` replay.
    pub(crate) sse_hub: SseHub,
    /// SSE stream heartbeat and reconnect configuration.
    pub(crate) sse_config: SseConfig,
    /// Optional configured reverse-proxy base URL advertised to clients.
    pub(crate) proxy_base: String,
    /// Optional default 3-tier update scope applied when clients omit `?scope=` and `?abi=`.
    pub(crate) default_scope: Option<UpdateScopeArg>,
    /// Last release sequence dispatched per `(project, channel)` to ensure exactly-once SSE fan-out per sequence.
    pub(crate) dispatched_seqs: Arc<RwLock<HashMap<(String, String), u64>>>,
    /// Primary canonical HTTP base URL announced to matching hot-update clients.
    pub(crate) server_url: Arc<RwLock<String>>,
    /// All advertised base URLs (localhost, LAN, proxy) served by this instance.
    pub(crate) advertised_urls: Arc<RwLock<Vec<String>>>,
    /// Cooperative running flag shared with the background pointer watcher.
    pub(crate) running: Arc<AtomicBool>,
    /// Broadcast shutdown watch channel terminating live SSE streams before runtime teardown.
    pub(crate) shutdown_tx: Arc<Sender<bool>>,
}

/// Running handle to a live Hyperlane HTTP + SSE update server with clean programmatic shutdown.
#[cfg(feature = "update-server")]
pub struct UpdateServerHandle {
    /// Originally requested TCP port before occupied-port auto-increment.
    pub(crate) requested_port: u16,
    /// Bound socket address (`ip:port`).
    pub(crate) address: SocketAddr,
    /// Shared update server state (store + SSE hub).
    pub(crate) state: Arc<UpdateServerState>,
    /// Hyperlane shutdown control hook.
    pub(crate) control: Option<ServerControlHook>,
    /// Dedicated Tokio runtime hosting the Hyperlane server and pointer watcher.
    pub(crate) runtime: Option<runtime::Runtime>,
}

/// Hyperlane `ServerHook` serving `GET /v1/projects/{project}/channels/{channel}/manifest`.
#[cfg(feature = "update-server")]
pub struct ManifestRouteHook;

/// Hyperlane `ServerHook` serving `GET /v1/blobs/{sha256}` with Range resume support.
#[cfg(feature = "update-server")]
pub struct BlobRouteHook;

/// Hyperlane `ServerHook` streaming `GET /v1/projects/{project}/channels/{channel}/events` via `hyperlane-plugin-sse`.
#[cfg(feature = "update-server")]
pub struct EventsRouteHook;

/// Hyperlane `ServerHook` serving `GET /healthz` JSON health and update store diagnostics.
#[cfg(feature = "update-server")]
pub struct HealthRouteHook;

/// JSON health and store status payload emitted by `GET /healthz`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct UpdateHealthResponse {
    /// Health status indicator (`"ok"`).
    pub(crate) status: String,
    /// Backing update store root directory path.
    pub(crate) store_root: String,
    /// Total content-addressed blobs currently stored in `blobs/sha256/`.
    #[get(type(copy))]
    pub(crate) blob_count: usize,
    /// Total disk bytes occupied by immutable blobs.
    #[get(type(copy))]
    pub(crate) blob_total_bytes: u64,
    /// Total active project/channel pointers discovered.
    #[get(type(copy))]
    pub(crate) channel_count: usize,
    /// Active channel status entries.
    pub(crate) channels: Vec<ChannelStatusEntry>,
    /// Whether the update server background watcher is running.
    #[get(type(copy))]
    pub(crate) running: bool,
    /// Current UNIX epoch timestamp in seconds.
    #[get(type(copy))]
    pub(crate) timestamp_unix: u64,
    /// Primary canonical HTTP base URL announced by this server.
    #[serde(default)]
    pub(crate) server_url: String,
    /// All advertised HTTP/HTTPS base URLs reachable for this server.
    #[serde(default)]
    pub(crate) advertised_urls: Vec<String>,
}

/// Generated HMAC-SHA256 signing secret summary emitted by `euv update keygen`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct KeygenReport {
    /// 64-character lowercase hexadecimal 256-bit signing secret.
    pub(crate) signing_key: String,
    /// Target environment variable name (`EUV_UPDATE_SIGNING_KEY`).
    pub(crate) env_var: String,
    /// Ready-to-run shell export snippet.
    pub(crate) export_hint: String,
    /// Entropy bit length of the generated secret (`256`).
    #[get(type(copy))]
    pub(crate) bit_length: usize,
}

/// Persisted project OTA configuration written to `euv-ota.json` (never stores raw signing secrets).
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct OtaProjectConfig {
    /// Configuration schema version (`1`).
    #[get(type(copy))]
    pub(crate) schema_version: u32,
    /// Logical project identifier.
    pub(crate) project: String,
    /// Default release channel name.
    pub(crate) channel: String,
    /// Relative or absolute local update store root path.
    pub(crate) store_root: String,
    /// Default update server HTTP base URL.
    pub(crate) server_url: String,
    /// Environment variable name holding the offline signing secret.
    pub(crate) signing_key_env: String,
}

/// Configuration for initializing an update store and optional `euv-ota.json` project config.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OtaInitConfig {
    /// Local update store root directory (default `.euv-updates`).
    pub(crate) store_root: PathBuf,
    /// Logical project identifier.
    pub(crate) project: String,
    /// Default release channel name.
    pub(crate) channel: String,
    /// Optional path where `euv-ota.json` should be written.
    pub(crate) config_path: Option<PathBuf>,
    /// Optional explicit signing secret (auto-generated when `None`).
    pub(crate) signing_key: Option<String>,
    /// Default update server URL written into `euv-ota.json`.
    pub(crate) server_url: String,
}

/// Summary report emitted by `euv update init`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct OtaInitReport {
    /// Initialized update store root directory path.
    pub(crate) store_root: String,
    /// Logical project identifier.
    pub(crate) project: String,
    /// Default release channel name.
    pub(crate) channel: String,
    /// Path to generated `euv-ota.json`, or empty when omitted.
    pub(crate) config_file: String,
    /// Generated or provided 256-bit HMAC-SHA256 signing secret.
    pub(crate) signing_key: String,
    /// Environment variable name for the signing secret.
    pub(crate) signing_key_env: String,
    /// Subdirectories created or ensured under `store_root`.
    pub(crate) created_dirs: Vec<String>,
}

/// Sandbox and ABI verification summary for a dynamic `.wasm` widget binary.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DynamicWasmValidation {
    /// Verified `euv_abi_version` return value.
    #[get(type(copy))]
    pub(crate) abi_version: u32,
    /// Sorted list of exported WASM function/memory names.
    pub(crate) exports: Vec<String>,
    /// Lowercase SHA-256 hex digest of the `.wasm` bytes.
    pub(crate) sha256: String,
    /// Byte length of the verified `.wasm` binary.
    #[get(type(copy))]
    pub(crate) size_bytes: u64,
}

/// Configuration for compiling, validating, and optionally pushing a Rust dynamic WASM widget crate.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OtaBuildConfig {
    /// Crate or workspace root directory containing `Cargo.toml`.
    pub(crate) manifest_dir: PathBuf,
    /// Optional Cargo package name to build (`--package`).
    pub(crate) package: Option<String>,
    /// Optional output file path for the validated `.wasm` artifact.
    pub(crate) out_path: Option<PathBuf>,
    /// Whether to compile with `--release` optimization profile.
    #[get(type(copy))]
    pub(crate) release: bool,
    /// Whether to immediately sign and publish the built `.wasm` into `store_root`.
    #[get(type(copy))]
    pub(crate) push: bool,
    /// Local update store root directory used when `push` is enabled.
    pub(crate) store_root: PathBuf,
    /// Logical project identifier used when `push` is enabled.
    pub(crate) project: String,
    /// Release channel name used when `push` is enabled.
    pub(crate) channel: String,
    /// Optional target route path updated when `push` is enabled.
    pub(crate) route: Option<String>,
    /// Optional target component slot identifier updated when `push` is enabled.
    pub(crate) slot: Option<String>,
    /// Optional explicit 3-tier hot-update scope (`component`, `page`, or `app`).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) scope: Option<UpdateScopeArg>,
    /// Optional signing secret used when `push` is enabled.
    pub(crate) signing_key: Option<String>,
}

/// Summary report emitted by `euv update build`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct OtaBuildReport {
    /// Output filesystem path of the verified `.wasm` widget artifact.
    pub(crate) wasm_path: String,
    /// SHA-256 hex digest of the compiled `.wasm` binary.
    pub(crate) sha256: String,
    /// Byte length of the compiled `.wasm` binary.
    #[get(type(copy))]
    pub(crate) size_bytes: u64,
    /// Verified host ABI version reported by `euv_abi_version`.
    #[get(type(copy))]
    pub(crate) abi_version: u32,
    /// Sorted list of WASM module exports.
    pub(crate) exports: Vec<String>,
    /// Optional publish report when `--push` was enabled.
    #[new(skip)]
    pub(crate) pushed: Option<PublishReport>,
}

/// Configuration for the unified single-command `euv update dev` serve-and-watch loop.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OtaDevConfig {
    /// Local update store root directory.
    pub(crate) store_root: PathBuf,
    /// Host bind address (`127.0.0.1` or `0.0.0.0`).
    pub(crate) host: String,
    /// TCP listen port (`0` selects an ephemeral port).
    #[get(type(copy))]
    pub(crate) port: u16,
    /// Optional external reverse-proxy base URL.
    pub(crate) proxy_base: String,
    /// Logical project identifier.
    pub(crate) project: String,
    /// Release channel name (default `"dev"`).
    pub(crate) channel: String,
    /// Optional target route path for watched artifacts.
    pub(crate) route: Option<String>,
    /// Optional target component slot identifier for watched artifacts.
    pub(crate) slot: Option<String>,
    /// Optional explicit 3-tier hot-update scope (`component`, `page`, or `app`).
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) scope: Option<UpdateScopeArg>,
    /// Optional watched `.json`, `.wasm`, or Rust widget crate directory path.
    pub(crate) watch_path: Option<PathBuf>,
    /// Optional Cargo package name when watching a Rust dynamic widget crate.
    pub(crate) package: Option<String>,
    /// Signing secret used for live pushes (auto-generated when empty).
    pub(crate) signing_key: String,
    /// SSE keep-alive heartbeat interval in milliseconds.
    #[get(type(copy))]
    pub(crate) heartbeat_ms: u64,
    /// Watcher poll interval in milliseconds.
    #[get(type(copy))]
    pub(crate) poll_ms: u64,
    /// When `true`, performs initial startup/push readiness verification and exits immediately.
    #[get(type(copy))]
    pub(crate) once: bool,
}

/// Machine-readable report emitted by `euv update dev`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct OtaDevReport {
    /// Backing update store root directory.
    pub(crate) store_root: String,
    /// Bound localhost HTTP URL.
    pub(crate) local_url: String,
    /// Detected LAN HTTP manifest URLs reachable from mobile devices and emulators.
    pub(crate) lan_urls: Vec<String>,
    /// Full manifest URL for the configured project and channel.
    pub(crate) manifest_url: String,
    /// Full SSE events URL for the configured project and channel.
    pub(crate) events_url: String,
    /// Health endpoint URL (`/healthz`).
    pub(crate) health_url: String,
    /// Configured logical project identifier.
    pub(crate) project: String,
    /// Configured release channel name.
    pub(crate) channel: String,
    /// Optional initial release published from `watch_path`.
    pub(crate) initial_release: Option<PublishReport>,
    /// Whether `--once` smoke mode exited immediately.
    #[get(type(copy))]
    pub(crate) once: bool,
    /// Originally requested TCP port before automatic occupied-port fallback.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) requested_port: u16,
    /// Actual bound TCP port selected by the OS or occupied-port fallback.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) bound_port: u16,
}

/// Configuration controlling offline cryptographic and blob integrity verification (`euv update verify`).
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OtaVerifyConfig {
    /// Local update store root directory to audit.
    pub(crate) store_root: PathBuf,
    /// Optional project filter.
    pub(crate) project: Option<String>,
    /// Optional channel filter.
    pub(crate) channel: Option<String>,
    /// Optional HMAC-SHA256 signing secret enabling full cryptographic signature verification.
    pub(crate) signing_key: Option<String>,
    /// When `true`, audits every historical release manifest in addition to active pointers.
    #[get(type(copy))]
    pub(crate) all_releases: bool,
    /// Optional explicit release sequence number to audit instead of active/all releases.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) release_seq: Option<u64>,
}

/// Individual integrity finding recorded during `euv update verify`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct OtaVerifyIssue {
    /// Severity level (`"error"` or `"warning"`).
    pub(crate) severity: String,
    /// Affected channel, release sequence, or blob identifier.
    pub(crate) scope: String,
    /// Human-readable diagnostic description.
    pub(crate) message: String,
}

/// Complete offline integrity audit report emitted by `euv update verify`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct OtaVerifyReport {
    /// Audited update store root path.
    pub(crate) store_root: String,
    /// `true` when zero `"error"` issues were found.
    #[get(type(copy))]
    pub(crate) valid: bool,
    /// Number of channel pointers audited.
    #[get(type(copy))]
    pub(crate) channels_checked: usize,
    /// Number of release manifests audited.
    #[get(type(copy))]
    pub(crate) releases_checked: usize,
    /// Number of manifests cryptographically verified via HMAC-SHA256.
    #[get(type(copy))]
    pub(crate) signatures_verified: usize,
    /// Number of unique content-addressed blobs verified via SHA-256.
    #[get(type(copy))]
    pub(crate) blobs_verified: usize,
    /// Recorded errors and warnings.
    pub(crate) issues: Vec<OtaVerifyIssue>,
}

/// Per-artifact comparison entry inside `OtaReleaseDiff`.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct OtaArtifactDiff {
    /// Canonical artifact key (`"module_id@version"`).
    pub(crate) artifact_key: String,
    /// Classification (`"added"`, `"removed"`, `"changed"`, or `"unchanged"`).
    pub(crate) status: String,
    /// SHA-256 digest in the base release, if present.
    pub(crate) from_sha256: Option<String>,
    /// SHA-256 digest in the target release, if present.
    pub(crate) to_sha256: Option<String>,
    /// Byte size in the base release (`0` if added).
    #[get(type(copy))]
    pub(crate) from_bytes: u64,
    /// Byte size in the target release (`0` if removed).
    #[get(type(copy))]
    pub(crate) to_bytes: u64,
    /// Signed byte size difference (`to_bytes - from_bytes`).
    #[get(type(copy))]
    pub(crate) size_delta_bytes: i64,
}

/// Structured comparison between two release sequences (`from_seq` -> `to_seq`) emitted by `euv update diff`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct OtaReleaseDiff {
    /// Logical project identifier.
    pub(crate) project: String,
    /// Release channel name.
    pub(crate) channel: String,
    /// Base release sequence number.
    #[get(type(copy))]
    pub(crate) from_seq: u64,
    /// Target release sequence number.
    #[get(type(copy))]
    pub(crate) to_seq: u64,
    /// Compatibility track label of `from_seq`.
    pub(crate) from_track: String,
    /// Compatibility track label of `to_seq`.
    pub(crate) to_track: String,
    /// Whether the compatibility track changed between releases.
    #[get(type(copy))]
    pub(crate) track_changed: bool,
    /// Delivery channel mode label of `from_seq`.
    pub(crate) from_delivery_mode: String,
    /// Delivery channel mode label of `to_seq`.
    pub(crate) to_delivery_mode: String,
    /// SHA-256 digest of the base release manifest.
    pub(crate) from_manifest_sha256: String,
    /// SHA-256 digest of the target release manifest.
    pub(crate) to_manifest_sha256: String,
    /// Optional rollback origin recorded on `to_seq`.
    #[get(type(copy))]
    pub(crate) rollback_of: Option<u64>,
    /// Routes whose transitive dependency graph changed.
    pub(crate) affected_routes: Vec<String>,
    /// Routes newly introduced in `to_seq`.
    pub(crate) added_routes: Vec<String>,
    /// Routes removed in `to_seq`.
    pub(crate) removed_routes: Vec<String>,
    /// Per-artifact SHA-256 and byte-size deltas.
    pub(crate) artifact_diffs: Vec<OtaArtifactDiff>,
    /// Total artifact bytes in `from_seq`.
    #[get(type(copy))]
    pub(crate) total_from_bytes: u64,
    /// Total artifact bytes in `to_seq`.
    #[get(type(copy))]
    pub(crate) total_to_bytes: u64,
    /// Signed total byte delta (`total_to_bytes - total_from_bytes`).
    #[get(type(copy))]
    pub(crate) total_size_delta_bytes: i64,
}

/// Configuration controlling safe update store garbage collection (`euv update gc`).
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OtaGcConfig {
    /// Local update store root directory.
    pub(crate) store_root: PathBuf,
    /// Number of newest releases per channel to keep (active, track, and rollback targets are always preserved).
    #[get(type(copy))]
    pub(crate) keep_releases: usize,
    /// When `true`, computes removals without deleting files on disk.
    #[get(type(copy))]
    pub(crate) dry_run: bool,
    /// When `true`, removes stale directories under `staging/`.
    #[get(type(copy))]
    pub(crate) prune_staging: bool,
}

/// Summary report emitted by `euv update gc`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct OtaGcReport {
    /// Garbage-collected update store root path.
    pub(crate) store_root: String,
    /// Whether `--dry-run` prevented on-disk deletions.
    #[get(type(copy))]
    pub(crate) dry_run: bool,
    /// Number of release manifests retained across all channels.
    #[get(type(copy))]
    pub(crate) releases_kept: usize,
    /// Number of unreferenced old release manifests removed.
    #[get(type(copy))]
    pub(crate) releases_removed: usize,
    /// Number of referenced content-addressed blobs retained.
    #[get(type(copy))]
    pub(crate) blobs_kept: usize,
    /// Number of orphan blobs removed.
    #[get(type(copy))]
    pub(crate) blobs_removed: usize,
    /// Number of stale staging directories removed.
    #[get(type(copy))]
    pub(crate) staging_dirs_removed: usize,
    /// Total disk bytes reclaimed (or reclaimable in dry-run mode).
    #[get(type(copy))]
    pub(crate) bytes_reclaimed: u64,
    /// Sorted list of removed (or candidate) filesystem paths.
    pub(crate) removed_paths: Vec<String>,
}

/// Protocol-level HTTP response returned by the embeddable v1 OTA request handler mounted inside `euv dev`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EmbeddedOtaResponse {
    /// Numeric HTTP status code (`200`, `204`, `206`, `304`, `400`, `404`, `405`, `409`, `416`).
    #[get(type(copy))]
    pub(crate) status_code: u16,
    /// HTTP status reason phrase (`"OK"`, `"Not Modified"`, etc.).
    #[get(type(copy))]
    pub(crate) status_text: &'static str,
    /// Response `Content-Type` header value.
    #[get(type(copy))]
    pub(crate) content_type: &'static str,
    /// Additional HTTP response header `(name, value)` pairs.
    pub(crate) headers: Vec<(String, String)>,
    /// Raw HTTP response body bytes.
    pub(crate) body: Vec<u8>,
}
