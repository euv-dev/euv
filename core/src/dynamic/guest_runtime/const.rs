/// Default maximum accepted guest WebAssembly module size in bytes (64 MiB).
pub const GUEST_DEFAULT_MAX_WASM_BYTES: usize = 64 * 1024 * 1024;

/// Default maximum linear memory growth cap per guest instance in bytes (512 MiB).
pub const GUEST_DEFAULT_MEMORY_LIMIT_BYTES: usize = 512 * 1024 * 1024;

/// Default instruction fuel budget for guest `euv_app_init` and `euv_app_restore_state`.
pub const GUEST_DEFAULT_INIT_FUEL: u64 = 4_000_000_000;

/// Default instruction fuel budget for a single `euv_app_handle_event` invocation.
pub const GUEST_DEFAULT_EVENT_FUEL: u64 = 1_000_000_000;

/// Default instruction fuel budget for a single `euv_app_tick` invocation.
pub const GUEST_DEFAULT_TICK_FUEL: u64 = 1_000_000_000;

/// Default instruction fuel budget for a single `euv_app_render` invocation.
pub const GUEST_DEFAULT_RENDER_FUEL: u64 = 2_000_000_000;

/// Default instruction fuel budget for `euv_app_snapshot_state` and `euv_app_shutdown`.
pub const GUEST_DEFAULT_SNAPSHOT_FUEL: u64 = 1_000_000_000;

/// Default bounded capacity of the pre-commit host event ring buffer.
pub const GUEST_DEFAULT_EVENT_BUFFER_CAP: usize = 1_024;

/// Consecutive healthy rendered frames required before confirming a newly swapped guest version.
pub const GUEST_HEALTH_CONFIRM_FRAMES: u32 = 3;

/// Maximum unconfirmed cold-start boot attempts before quarantining an active WASM module.
pub const GUEST_MAX_BOOT_ATTEMPTS: u32 = 2;

/// Maximum warm last-known-good (LKG) guest instances kept ready for instant rollback.
pub const GUEST_WARM_LKG_DEPTH: usize = 2;

/// Subdirectory under the host application data directory storing persisted hot-swap WASM bundles.
pub const GUEST_PERSISTENCE_SUBDIR: &str = "hot_app";

/// Filename of the active persisted guest WebAssembly binary.
pub const GUEST_ACTIVE_WASM_FILE: &str = "active-app.wasm";

/// Filename of the last-known-good fallback guest WebAssembly binary.
pub const GUEST_LKG_WASM_FILE: &str = "lkg-app.wasm";

/// Filename of the atomic persistence metadata JSON document.
pub const GUEST_METADATA_FILE: &str = "active-app.json";

/// Subdirectory under `<root_dir>/hot_app/` storing historical content-addressed `.wasm` versions.
pub const GUEST_VERSIONS_SUBDIR: &str = "versions";

/// Maximum number of installed guest WASM versions retained in the history list.
pub const GUEST_VERSION_HISTORY_CAP: usize = 20;

/// Canonical download source tag for GitHub Releases dynamic WASM updates.
pub const GUEST_SOURCE_GITHUB: &str = "github";

/// Canonical download source tag for proxy / `euv update serve` dynamic WASM updates.
pub const GUEST_SOURCE_PROXY: &str = "proxy";

/// Canonical download source tag for locally loaded or test dynamic WASM bundles.
pub const GUEST_SOURCE_LOCAL: &str = "local";

/// Size in bytes of the reusable guest linear-memory out-parameter slot `(ptr: u32, len: u32)`.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const GUEST_OUT_PARAMS_BYTES: u32 = 8;

/// Alignment in bytes of the reusable guest linear-memory out-parameter slot.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const GUEST_OUT_PARAMS_ALIGN: u32 = 4;

/// Maximum table count permitted per sandboxed guest `wasmi` store.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GUEST_MAX_TABLES: usize = 16;

/// Maximum instance count permitted per sandboxed guest `wasmi` store.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GUEST_MAX_INSTANCES: usize = 4;

/// Minimum guest `host_log` severity level captured as error or panic diagnostics.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const GUEST_LOG_LEVEL_ERROR: u32 = 4;

/// Maximum UTF-8 byte prefix preserved from a captured guest panic diagnostic line inside `GuestRuntimeError::Trap`.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const GUEST_PANIC_DIAG_MAX_BYTES: usize = 2_048;

/// JSON field name for panic message inside fallback panic forensics parsing.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const GUEST_PANIC_JSON_KEY_MESSAGE: &str = "message";

/// JSON field name for panic source file inside fallback panic forensics parsing.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const GUEST_PANIC_JSON_KEY_FILE: &str = "location_file";

/// JSON field name for panic source line inside fallback panic forensics parsing.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const GUEST_PANIC_JSON_KEY_LINE: &str = "location_line";

/// JSON field name for panic source column inside fallback panic forensics parsing.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) const GUEST_PANIC_JSON_KEY_COL: &str = "location_col";
