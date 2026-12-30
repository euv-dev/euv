use super::*;

/// Sandboxing, fuel metering, and buffer limit configuration for `GuestAppRuntime` and `GuestHotSwapManager`.
#[derive(Clone, Data, Debug, Eq, PartialEq)]
pub struct GuestRuntimeConfig {
    /// Maximum accepted raw `.wasm` binary size in bytes.
    #[get(type(copy))]
    pub(crate) max_wasm_bytes: usize,
    /// Maximum linear memory growth limit per guest instance in bytes.
    #[get(type(copy))]
    pub(crate) memory_limit_bytes: usize,
    /// Fuel budget granted to `euv_app_init` and `euv_app_restore_state`.
    #[get(type(copy))]
    pub(crate) init_fuel: u64,
    /// Fuel budget granted to each `euv_app_handle_event` call.
    #[get(type(copy))]
    pub(crate) event_fuel: u64,
    /// Fuel budget granted to each `euv_app_tick` call.
    #[get(type(copy))]
    pub(crate) tick_fuel: u64,
    /// Fuel budget granted to each `euv_app_render` call.
    #[get(type(copy))]
    pub(crate) render_fuel: u64,
    /// Fuel budget granted to `euv_app_snapshot_state` and `euv_app_shutdown`.
    #[get(type(copy))]
    pub(crate) snapshot_fuel: u64,
    /// Maximum queued host events retained in the hot-swap ring buffer.
    #[get(type(copy))]
    pub(crate) event_buffer_cap: usize,
    /// Whether runtime traps or cold-start boot counters automatically roll back to an older version (defaults to `false`).
    #[get(type(copy))]
    pub(crate) auto_rollback: bool,
}

/// Per-call instruction fuel and linear-memory telemetry captured for a live `GuestAppRuntime`.
#[derive(Clone, Copy, Debug, Default, Eq, Getter, PartialEq)]
pub struct GuestCallTelemetry {
    /// Instruction fuel consumed by the most recent exported guest call.
    #[get(type(copy))]
    pub(crate) last_fuel_used: u64,
    /// Instruction fuel budget assigned to the most recent exported guest call.
    #[get(type(copy))]
    pub(crate) last_fuel_budget: u64,
    /// Peak instruction fuel consumed by any single exported guest call since creation or reset.
    #[get(type(copy))]
    pub(crate) peak_fuel_used: u64,
    /// Current guest linear memory footprint in bytes.
    #[get(type(copy))]
    pub(crate) linear_memory_bytes: usize,
    /// Peak guest linear memory footprint in bytes observed since creation or reset.
    #[get(type(copy))]
    pub(crate) peak_linear_memory_bytes: usize,
    /// Configured sandbox linear memory growth limit in bytes.
    #[get(type(copy))]
    pub(crate) memory_limit_bytes: usize,
}

/// Default in-memory `GuestHostBridge` supporting image registration, deterministic PRNG, and monotonic clocks.
#[derive(Clone, Debug)]
pub struct NoopGuestHostBridge {
    /// Monotonic handle allocator for registered RGBA8 images.
    pub(crate) next_image_id: u64,
    /// Registered zero-copy `ImageBuffer` table keyed by handle ID.
    pub(crate) images: HashMap<u64, ImageBuffer>,
    /// Deterministic PRNG state for `random_fill`.
    pub(crate) prng_state: u64,
    /// Monotonic nanosecond counter returned by `now_monotonic_ns`.
    pub(crate) monotonic_ns: u64,
    /// Wall-clock millisecond timestamp returned by `now_unix_ms`.
    pub(crate) unix_ms: u64,
}

/// Installed Full-App Dynamic WASM version record stored in history for manual inspection and rollback.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct GuestVersionHistoryEntry {
    /// Semantic or release version label (for example `"0.75.4"` or `"0.0.12"`).
    pub(crate) version: String,
    /// Verified lowercase SHA-256 hex digest of the stored `.wasm` binary.
    pub(crate) sha256: String,
    /// Download source tag (`"github"`, `"proxy"`, or `"local"`).
    #[serde(default)]
    pub(crate) source: String,
    /// Originating repository slug or update server URL.
    #[serde(default)]
    pub(crate) source_url: String,
    /// Binary payload size in bytes.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) size_bytes: u64,
    /// Installation wall-clock timestamp in Unix milliseconds (`0` when unknown).
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) installed_at_ms: u64,
    /// Whether this entry is currently active.
    #[serde(default)]
    #[get(type(copy))]
    pub(crate) active: bool,
    /// Optional verified HMAC-SHA256 release signature preserved for historical version switching.
    #[new(skip)]
    #[serde(default)]
    pub(crate) signature: String,
}

/// Atomic JSON metadata persisted in `<dir>/hot_app/active-app.json` for cold-start boot and version history.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct GuestPersistenceMetadata {
    /// Active persisted application version string.
    pub(crate) active_version: String,
    /// Lowercase SHA-256 hex digest of `active-app.wasm`.
    pub(crate) active_sha256: String,
    /// Optional release HMAC-SHA256 signature of `active-app.wasm`.
    pub(crate) active_signature: String,
    /// Download source tag of `active-app.wasm` (`"github"`, `"proxy"`, or `"local"`).
    #[serde(default)]
    pub(crate) active_source: String,
    /// Originating repository slug or proxy server URL for `active-app.wasm`.
    #[serde(default)]
    pub(crate) active_source_url: String,
    /// Native host binary version that installed `active-app.wasm` (used to retire proxy sequence builds on native upgrades).
    #[serde(default)]
    pub(crate) installed_host_version: String,
    /// Consecutive unconfirmed cold-start boot attempts against `active-app.wasm`.
    #[get(type(copy))]
    pub(crate) boot_attempts: u32,
    /// Whether `active-app.wasm` completed `GUEST_HEALTH_CONFIRM_FRAMES` consecutive healthy frames.
    #[get(type(copy))]
    pub(crate) health_confirmed: bool,
    /// Optional last-known-good application version string.
    pub(crate) lkg_version: Option<String>,
    /// Optional lowercase SHA-256 hex digest of `lkg-app.wasm`.
    pub(crate) lkg_sha256: Option<String>,
    /// Optional release HMAC-SHA256 signature of `lkg-app.wasm`.
    pub(crate) lkg_signature: Option<String>,
    /// SHA-256 digests permanently quarantined after cold-start crash loops or runtime traps.
    pub(crate) quarantined_sha256s: Vec<String>,
    /// Ordered history of installed versions (newest first, capped at `GUEST_VERSION_HISTORY_CAP`).
    #[serde(default)]
    pub(crate) history: Vec<GuestVersionHistoryEntry>,
}

/// Atomic disk persistence store managing `<root_dir>/hot_app/{active-app.wasm,lkg-app.wasm,active-app.json}`.
#[derive(Clone, Debug, Getter)]
pub struct GuestPersistenceStore {
    /// Base application data directory containing the `hot_app/` subdirectory.
    pub(crate) root_dir: PathBuf,
}

/// Verified, eagerly pre-compiled candidate guest WebAssembly module ready for sub-millisecond frame-boundary swap.
#[derive(CustomDebug)]
pub struct StagedGuestModule {
    /// Candidate application version string.
    pub(crate) version: String,
    /// Verified lowercase SHA-256 hex digest of `wasm_bytes`.
    pub(crate) sha256: String,
    /// Optional verified release HMAC-SHA256 signature string.
    pub(crate) signature: String,
    /// Download source tag (`"github"`, `"proxy"`, or `"local"`).
    pub(crate) source: String,
    /// Originating repository slug or update server URL.
    pub(crate) source_url: String,
    /// Verified raw WebAssembly binary bytes preserved for atomic persistence on commit.
    #[debug(skip)]
    pub(crate) wasm_bytes: Vec<u8>,
    /// Eagerly compiled native `wasmi` engine handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) engine: wasmi::Engine,
    /// Eagerly compiled native `wasmi` module handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) module: wasmi::Module,
    /// Compiled browser `WebAssembly.Module` handle on Web host builds.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[debug(skip)]
    pub(crate) web_module: WebAssembly::Module,
}

/// Internal `wasmi` store state holding resource limits, host bridge, and cached linear memory handle.
#[cfg(not(target_arch = "wasm32"))]
#[derive(CustomDebug)]
pub(crate) struct GuestStoreState {
    /// Enforced linear-memory, table, and instance growth limits.
    #[debug(skip)]
    pub(crate) limits: wasmi::StoreLimits,
    /// Live host platform capability bridge serving `"euv_host"` imports.
    #[debug(skip)]
    pub(crate) bridge: Box<dyn GuestHostBridge>,
    /// Cached linear memory handle populated immediately after instantiation.
    #[debug(skip)]
    pub(crate) memory: Option<wasmi::Memory>,
    /// Most recent guest error or panic forensics log line captured during the active export call.
    pub(crate) last_error_log: Option<String>,
}

/// Live sandboxed Full-App WebAssembly guest instance executing ABI v2 lifecycle and rendering entrypoints.
#[derive(CustomDebug)]
pub struct GuestAppRuntime {
    /// Logical guest application version string.
    pub(crate) version: String,
    /// Verified lowercase SHA-256 hex digest of the running module.
    pub(crate) sha256: String,
    /// Optional verified release HMAC-SHA256 signature preserved for warm LKG persistence.
    pub(crate) signature: String,
    /// Download source tag (`"github"`, `"proxy"`, or `"local"`).
    pub(crate) source: String,
    /// Originating repository slug or update server URL.
    pub(crate) source_url: String,
    /// Active runtime sandboxing and fuel configuration.
    pub(crate) config: GuestRuntimeConfig,
    /// Cumulative fuel and linear-memory telemetry recorded across exported guest calls.
    pub(crate) telemetry: GuestCallTelemetry,
    /// Reusable host-side scratch buffer for encoding `GuestHostEvent` wire payloads.
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[debug(skip)]
    pub(crate) event_scratch: Vec<u8>,
    /// Sandboxed native `wasmi` store owning guest state and fuel counter.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) store: wasmi::Store<GuestStoreState>,
    /// Exported guest linear memory handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) memory: wasmi::Memory,
    /// Typed `euv_app_abi_version` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_abi_version: wasmi::TypedFunc<(), u32>,
    /// Typed `euv_app_alloc` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_alloc: wasmi::TypedFunc<(u32, u32), u32>,
    /// Typed `euv_app_dealloc` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_dealloc: wasmi::TypedFunc<(u32, u32, u32), ()>,
    /// Typed `euv_app_init` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_init: wasmi::TypedFunc<(u32, u32), u32>,
    /// Typed `euv_app_handle_event` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_handle_event: wasmi::TypedFunc<(u32, u32), u32>,
    /// Typed `euv_app_tick` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_tick: wasmi::TypedFunc<(u64, u64), u64>,
    /// Typed `euv_app_render` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_render: wasmi::TypedFunc<(f32, f32, f32, u32, u32), u32>,
    /// Typed `euv_app_snapshot_state` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_snapshot_state: wasmi::TypedFunc<(u32, u32), u32>,
    /// Typed `euv_app_restore_state` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_restore_state: wasmi::TypedFunc<(u32, u32), u32>,
    /// Typed `euv_app_shutdown` export handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) fn_shutdown: wasmi::TypedFunc<(), ()>,
    /// Reusable 8-byte guest linear-memory out-parameter slot `(out_ptr: u32, out_len: u32)`.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) out_slot_ptr: u32,
    /// Browser `WebAssembly.Instance` handle on Web host builds.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[debug(skip)]
    pub(crate) web_instance: WebAssembly::Instance,
    /// Browser `WebAssembly.Memory` handle on Web host builds.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[debug(skip)]
    pub(crate) web_memory: WebAssembly::Memory,
    /// Shared host bridge cell accessed by JS `"euv_host"` import closures on Web host builds.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[debug(skip)]
    pub(crate) web_bridge: Rc<RefCell<Box<dyn GuestHostBridge>>>,
    /// Retained JS import closures dropped cleanly alongside this runtime on Web host builds.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[debug(skip)]
    pub(crate) web_closures: Vec<Box<dyn Any>>,
    /// Reusable 8-byte guest linear-memory out-parameter slot on Web host builds.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    pub(crate) web_out_slot_ptr: u32,
    /// Shared error or panic forensics log slot captured by JS `euv_host::log` imports on Web host builds.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[debug(skip)]
    pub(crate) web_last_error_log: Rc<RefCell<Option<String>>>,
}

/// Orchestrator managing background compilation, atomic frame-boundary hot-swap, warm LKG rollback, and cold-start persistence.
#[derive(CustomDebug)]
pub struct GuestHotSwapManager {
    /// Active runtime sandboxing and fuel configuration.
    pub(crate) config: GuestRuntimeConfig,
    /// Currently active guest application runtime instance.
    pub(crate) active: Option<GuestAppRuntime>,
    /// Warm last-known-good guest runtime stack (newest first, capped at `GUEST_WARM_LKG_DEPTH`).
    pub(crate) lkg_stack: VecDeque<GuestAppRuntime>,
    /// Verified and pre-compiled candidate guest module awaiting atomic commit.
    pub(crate) staged: Option<StagedGuestModule>,
    /// Background thread completion channel delivering off-thread compiled `StagedGuestModule`.
    #[cfg(not(target_arch = "wasm32"))]
    #[debug(skip)]
    pub(crate) staging_rx: Option<Receiver<GuestStagingResult>>,
    /// Async browser `WebAssembly.compile` completion slot polled on Web host builds.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[debug(skip)]
    pub(crate) web_staging_result: Option<Rc<RefCell<Option<GuestStagingResult>>>>,
    /// Bounded ring buffer of host events captured while staging or awaiting replay after swap.
    #[debug(skip)]
    pub(crate) event_buffer: VecDeque<GuestHostEvent>,
    /// Optional atomic disk persistence store for cold-start recovery and quarantine.
    pub(crate) persistence: Option<GuestPersistenceStore>,
    /// Optional HMAC-SHA256 verification key for candidate guest release signatures.
    #[debug(skip)]
    pub(crate) signature_key: Option<Vec<u8>>,
    /// In-memory set of quarantined SHA-256 digests synchronized with `persistence`.
    pub(crate) quarantined_hashes: HashSet<String>,
    /// Consecutive healthy rendered frames observed on the currently active guest instance.
    pub(crate) healthy_frames: u32,
    /// Whether the currently active guest instance has confirmed `GUEST_HEALTH_CONFIRM_FRAMES`.
    pub(crate) health_confirmed: bool,
    /// Current observable hot-swap lifecycle state.
    pub(crate) state: GuestHotSwapState,
    /// Most recent `GuestHostInit` descriptor cached for rollback diagnostics.
    pub(crate) last_init: Option<GuestHostInit>,
    /// Most recent logical viewport size rendered.
    pub(crate) last_viewport: Size,
    /// Most recent DPI scale factor rendered.
    pub(crate) last_scale_factor: f32,
    /// Most recent logical safe-area insets `[top, right, bottom, left]` observed by the host.
    pub(crate) last_safe_area: [f32; 4],
    /// Most recent host dark-mode preference observed by the host.
    pub(crate) last_dark_mode: bool,
    /// Monotonic generation counter incremented on every guest activation, swap, rollback, and detach.
    pub(crate) swap_generation: u64,
    /// Optional native host state restore callback synchronized from `App::set_native_state_hooks`.
    #[debug(skip)]
    pub(crate) native_state_restore: Option<NativeStateRestoreHook>,
    /// Fallback state envelope captured when transitioning from native UI into a guest module.
    #[debug(skip)]
    pub(crate) last_native_envelope: Option<GuestSwapEnvelope>,
    /// In-memory ordered history of installed versions (newest first, synced with `persistence`).
    pub(crate) version_history: Vec<GuestVersionHistoryEntry>,
    /// In-memory content-addressed WASM blob cache keyed by lowercase SHA-256 for zero-disk switching (e.g. Web).
    #[debug(skip)]
    pub(crate) version_blobs: HashMap<String, Vec<u8>>,
    /// Most recent staging or frame-boundary commit failure diagnostic surfaced to host updaters.
    pub(crate) last_error: Option<String>,
    /// Monotonic counter incremented every time `last_error` is written with a new failure diagnostic.
    pub(crate) error_seq: u64,
    /// `error_seq` recorded when an automatic trap rollback restored a warm LKG module, surviving subsequent `render_into()` state transitions.
    pub(crate) last_lkg_rollback_error_seq: u64,
}
