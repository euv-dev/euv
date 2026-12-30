use super::*;

/// Single downloadable file attached to a GitHub release.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ReleaseAsset {
    /// Asset filename (for example `EuvShowcase-0.73.25-macos-arm64.dmg`).
    pub(crate) name: String,
    /// Direct HTTPS download URL (`browser_download_url`).
    pub(crate) download_url: String,
    /// Declared byte size from GitHub release metadata.
    #[get(type(copy))]
    pub(crate) size_bytes: u64,
    /// Declared MIME content type.
    pub(crate) content_type: String,
}

/// Parsed metadata for a GitHub release.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ReleaseInfo {
    /// Git tag name (for example `v0.73.25`).
    pub(crate) tag_name: String,
    /// Normalized semantic version without leading `v`.
    pub(crate) version: String,
    /// Release display title.
    pub(crate) title: String,
    /// Markdown release notes body.
    pub(crate) notes: String,
    /// Public GitHub release HTML URL.
    pub(crate) html_url: String,
    /// ISO-8601 publication timestamp string.
    pub(crate) published_at: String,
    /// Whether the release is marked as a draft.
    #[get(type(copy))]
    pub(crate) draft: bool,
    /// Whether the release is marked as a prerelease.
    #[get(type(copy))]
    pub(crate) prerelease: bool,
    /// Ordered list of attached downloadable assets.
    pub(crate) assets: Vec<ReleaseAsset>,
}

/// Target operating system and CPU architecture used to pick the right release installer.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct ReleaseTarget {
    /// Active platform family.
    #[get(type(copy))]
    pub(crate) platform: PlatformKind,
    /// Normalized CPU architecture string (`aarch64`, `x86_64`, `arm`, `wasm32`).
    pub(crate) arch: String,
    /// `true` when running inside an iOS/iPadOS simulator.
    #[get(type(copy))]
    pub(crate) is_simulator: bool,
}

/// Matched installer, dynamic WASM, and checksum assets selected for a `ReleaseTarget`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ReleaseAssetSelection {
    /// Best-matching native installer or package for the active platform and architecture.
    #[get(skip)]
    pub(crate) installer: Option<ReleaseAsset>,
    /// Best-matching dynamic `.wasm` or `-web-wasm.tar.gz` asset.
    #[get(skip)]
    pub(crate) wasm: Option<ReleaseAsset>,
    /// Optional `SHA256SUMS.txt` checksum manifest.
    #[get(skip)]
    pub(crate) checksums: Option<ReleaseAsset>,
}

/// Immutable UI-facing snapshot of `ReleaseUpdateController` state.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ReleaseUpdateSnapshot {
    /// Current updater lifecycle phase.
    #[get(type(copy))]
    pub(crate) phase: ReleaseUpdatePhase,
    /// Currently installed application version.
    pub(crate) current_version: String,
    /// Latest discovered release version, if checked.
    pub(crate) latest_version: String,
    /// Latest parsed release metadata, if checked.
    #[get(skip)]
    pub(crate) release: Option<ReleaseInfo>,
    /// Matched assets for the active target platform.
    pub(crate) selection: ReleaseAssetSelection,
    /// Artifact kind of the active or most recent transfer.
    #[get(skip)]
    pub(crate) active_kind: Option<ReleaseUpdateKind>,
    /// Filename of the active or most recent asset.
    pub(crate) asset_name: String,
    /// Bytes downloaded so far during an active transfer.
    #[get(type(copy))]
    pub(crate) downloaded_bytes: u64,
    /// Total expected bytes (`0` when unknown).
    #[get(type(copy))]
    pub(crate) total_bytes: u64,
    /// Local filesystem path of the downloaded installer or staged `.wasm` file.
    pub(crate) local_path: String,
    /// Whether SHA-256 verification passed against `SHA256SUMS.txt`.
    #[get(type(copy))]
    pub(crate) sha256_verified: bool,
    /// Monotonic numeric version of the applied dynamic WASM patch (`0` when none).
    #[get(type(copy))]
    pub(crate) wasm_version: u64,
    /// Installed semantic version string of the currently running dynamic/full-app WASM (empty when running built-in).
    #[serde(default)]
    pub(crate) active_wasm_version: String,
    /// `true` when an ABI v2 Full-App Dynamic WASM hot update is staged or actively driving the host shell.
    #[get(type(copy))]
    pub(crate) full_app_wasm_active: bool,
    /// Download source tag of the active Full-App WASM (`"github"`, `"proxy"`, `"local"`, or empty).
    #[serde(default)]
    pub(crate) active_source: String,
    /// Verified lowercase SHA-256 hex digest of the active Full-App WASM (empty when built-in is running).
    #[serde(default)]
    pub(crate) active_sha256: String,
    /// Ordered history of installed Full-App WASM versions available for manual rollback/switching.
    #[serde(default)]
    pub(crate) version_history: Vec<GuestVersionHistoryEntry>,
    /// Sorted lowercase SHA-256 hex digests quarantined after cold-start crash loops or runtime traps.
    #[serde(default)]
    pub(crate) quarantined_sha256s: Vec<String>,
    /// `true` when an actual warm LKG or unquarantined historical rollback target exists for the active guest.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) has_lkg_target: bool,
    /// Human-readable status summary.
    pub(crate) detail: String,
    /// Human-readable error message when `phase == Failed`.
    pub(crate) error: String,
}

/// Non-blocking GitHub Release updater managing version checks, streaming downloads, SHA-256 checks, WASM hot updates, OS notifications, and installer launch.
#[derive(CustomDebug)]
pub struct ReleaseUpdateController {
    /// GitHub repository slug (`"owner/repo"`).
    pub(crate) repo_slug: String,
    /// Currently installed version string.
    pub(crate) current_version: String,
    /// GitHub REST API base URL (defaults to `https://api.github.com`).
    pub(crate) api_base_url: String,
    /// Directory storing downloaded installers and staged `.wasm` payloads.
    pub(crate) download_dir: PathBuf,
    /// Target platform descriptor used for asset matching.
    pub(crate) target: ReleaseTarget,
    /// Automatically launches the native installer immediately after verification when `true`.
    pub(crate) auto_install: bool,
    /// Stable OS notification identifier for in-place progress updates.
    pub(crate) notification_id: String,
    /// Optional deep-link URI opened when the user taps an update progress notification.
    pub(crate) notification_target: String,
    /// Latest immutable snapshot reflected into UI signals.
    pub(crate) snapshot: ReleaseUpdateSnapshot,
    /// Native background worker receiver (`None` when idle).
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) rx: Option<Receiver<ReleaseUpdateEvent>>,
    /// Handle to the active or most recently cancelled native download worker thread for serialized `.part` access.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) download_worker: Option<JoinHandle<()>>,
    /// Web browser async fetch event queue.
    #[cfg(target_arch = "wasm32")]
    #[debug(skip)]
    pub(crate) web_queue: WebUpdateEventQueue,
    /// Shared cooperative cancellation flag for the active transfer.
    pub(crate) cancel_flag: Arc<AtomicBool>,
    /// Last emitted OS notification percentage for throttling.
    pub(crate) last_notify_pct: Option<u8>,
    /// Last emitted OS notification wall-clock timestamp in milliseconds.
    pub(crate) last_notify_ms: u64,
    /// Monotonic transfer generation counter ignoring stale callbacks across foreground resumes.
    pub(crate) download_generation: u64,
    /// Monotonic wall-clock timestamp in milliseconds when download progress was last observed.
    pub(crate) last_progress_ms: i64,
    /// Active download kind recorded when the host application entered the background so foreground return resumes stalled or dropped transfers cleanly.
    pub(crate) backgrounded_download: Option<ReleaseUpdateKind>,
    /// Optional bound Full-App Dynamic WASM hot-swap orchestrator receiving ABI v2 payloads.
    #[debug(skip)]
    pub(crate) guest_hot_swap: Option<Rc<RefCell<GuestHotSwapManager>>>,
    /// Pending OS notification body emitted once background ABI v2 guest compile and commit succeed.
    pub(crate) pending_guest_ready_notify: Option<String>,
    /// Highest `GuestHotSwapManager::error_seq()` already surfaced or dismissed by this controller.
    pub(crate) acknowledged_error_seq: u64,
    /// Most recent `GuestHotSwapManager::last_error()` message already surfaced or dismissed.
    pub(crate) acknowledged_error_text: Option<String>,
    /// Highest `GuestHotSwapManager::swap_generation()` whose `RolledBack` state was already handled.
    pub(crate) acknowledged_rollback_generation: u64,
    /// Most recent `(has_active_lkg, reason)` rollback signature already handled by this controller.
    pub(crate) acknowledged_rollback_sig: Option<(bool, String)>,
}

/// Persisted metadata for an active dynamic `.wasm` hot update stored in `active_wasm.json`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, Default, Deserialize, Eq, Getter, New, PartialEq, Serialize)]
pub(crate) struct PersistedWasmRecord {
    /// Normalized semantic version of the applied dynamic `.wasm` update.
    pub(crate) version: String,
    /// Packed monotonic numeric version code (`semver_to_u64`).
    #[get(type(copy))]
    pub(crate) ver_u64: u64,
    /// Release asset filename that delivered the `.wasm` payload.
    pub(crate) asset_name: String,
    /// Local filesystem path of the staged verified `.wasm` binary.
    pub(crate) wasm_path: String,
    /// Lowercase SHA-256 hex digest of the staged `.wasm` bytes.
    pub(crate) sha256: String,
    /// Whether the upstream download matched `SHA256SUMS.txt`.
    #[get(type(copy))]
    pub(crate) sha256_verified: bool,
}
