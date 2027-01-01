use super::*;

/// Sandbox safety, memory, fuel, timeout, retry, and caching configuration for dynamic WASM execution.
#[derive(Clone, Copy, Data, Debug, Eq, Hash, PartialEq)]
pub struct WasmSandboxConfig {
    /// Maximum allowed `.wasm` payload size in bytes.
    #[get(type(copy))]
    pub(crate) max_binary_bytes: usize,
    /// Maximum allowed linear memory allocation in bytes.
    #[get(type(copy))]
    pub(crate) max_memory_bytes: usize,
    /// Maximum instructions executed per WASM call before terminating with `OutOfFuel`.
    #[get(type(copy))]
    pub(crate) max_fuel: u64,
    /// Download timeout ceiling in milliseconds.
    #[get(type(copy))]
    pub(crate) timeout_ms: u64,
    /// Automatic retry count for transient transport failures (`Timeout` / `HttpStatus >= 500`).
    #[get(type(copy))]
    pub(crate) max_retries: u32,
    /// Whether verified cached `.wasm` entries may be served when the network is offline.
    #[get(type(copy))]
    pub(crate) allow_offline_cache: bool,
    /// Whether non-empty `expected_signature` verification is mandatory.
    #[get(type(copy))]
    pub(crate) require_signature: bool,
}

/// Declarative request descriptor for downloading and executing a dynamic `.wasm` module.
#[derive(Clone, Data, Debug, Eq, Hash, New, PartialEq)]
pub struct WasmDownloadRequest {
    /// Source URL (`https://`, `http://`, `euv-cdn://`, or `file://`).
    pub(crate) url: String,
    /// Execution scope (`Partial { slot_id }` or `Global`).
    pub(crate) scope: WasmDynamicScope,
    /// Monotonic release version (`>= 1`).
    #[get(type(copy))]
    pub(crate) version: u64,
    /// Optional expected FNV-1a checksum (`0` disables checksum comparison).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) expected_checksum: u64,
    /// Optional expected signature tag (verified with `compute_wasm_signature`).
    #[new(skip)]
    pub(crate) expected_signature: String,
    /// Whether this request may install a version `<=` the currently mounted version.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) allow_downgrade: bool,
    /// Optional cache key override (defaults to `url`).
    #[new(skip)]
    pub(crate) cache_key: String,
}

/// Raw downloaded `.wasm` payload returned by a `WasmFetcher` implementation.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct WasmFetchedPayload {
    /// Raw WebAssembly binary bytes.
    pub(crate) bytes: Vec<u8>,
    /// Optional ETag / content revision identifier.
    #[new(skip)]
    pub(crate) etag: String,
    /// Whether this payload originated from cache.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) from_cache: bool,
}

/// Parsed WebAssembly function signature `(param_count, result_count)`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct WasmFuncSignature {
    /// Number of `i32` parameters.
    #[get(type(copy))]
    pub(crate) param_count: usize,
    /// Number of `i32` results (`0` or `1`).
    #[get(type(copy))]
    pub(crate) result_count: usize,
}

/// Parsed WebAssembly host import declaration.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct WasmImportEntry {
    /// Imported module namespace (e.g. `"env"`).
    pub(crate) module: String,
    /// Imported function name (e.g. `"euv_emit_ui"`).
    pub(crate) name: String,
    /// Type index inside the module's type table.
    #[get(type(copy))]
    pub(crate) type_index: u32,
}

/// Parsed WebAssembly global variable declaration (`i32`, mutable or immutable).
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct WasmGlobalEntry {
    /// WebAssembly value type byte (e.g. `0x7F` for `i32`).
    #[get(type(copy))]
    pub(crate) value_type: u8,
    /// Whether this global allows `global.set` mutations (e.g. Rust `__stack_pointer`).
    #[get(type(copy))]
    pub(crate) mutable: bool,
    /// Initial constant `i32` value decoded from the global's init expression.
    #[get(type(copy))]
    pub(crate) init_i32: i32,
}

/// Parsed WebAssembly active linear memory data segment.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct WasmDataSegment {
    /// Linear memory byte offset where `bytes` are initialized.
    #[get(type(copy))]
    pub(crate) offset: u32,
    /// Raw data segment payload bytes.
    pub(crate) bytes: Vec<u8>,
}

/// Parsed WebAssembly function body ready for sandbox interpretation.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct WasmParsedFunction {
    /// Type index inside the module's type table.
    #[get(type(copy))]
    pub(crate) type_index: u32,
    /// Count of additional `i32` local variables declared in the body header.
    #[get(type(copy))]
    pub(crate) extra_locals: usize,
    /// Raw WebAssembly bytecode instructions ending with `0x0B`.
    pub(crate) body: Vec<u8>,
    /// Precomputed flag set to `true` when `body` contains zero memory instructions and zero function calls.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) pure_no_memory: bool,
}

/// Validated in-memory representation of a decoded `.wasm` binary module.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct WasmParsedModule {
    /// Declared function signatures from the Type section.
    pub(crate) types: Vec<WasmFuncSignature>,
    /// Imported host functions from the Import section.
    pub(crate) imports: Vec<WasmImportEntry>,
    /// Defined function bodies paired with type indices.
    pub(crate) functions: Vec<WasmParsedFunction>,
    /// Exported function name -> absolute function index map.
    pub(crate) exports: HashMap<String, u32>,
    /// Minimum linear memory pages declared (`1 page = 64 KiB`).
    #[get(type(copy))]
    pub(crate) memory_min_pages: u32,
    /// Declared global variables from the Global section (including Rust `__stack_pointer`).
    pub(crate) globals: Vec<WasmGlobalEntry>,
    /// Initialized linear memory data segments.
    pub(crate) data_segments: Vec<WasmDataSegment>,
    /// Custom sections keyed by section name.
    pub(crate) custom_sections: HashMap<String, Vec<u8>>,
}

/// Output produced by executing an exported function inside the WASM sandbox.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct WasmExecutionOutput {
    /// Optional `i32` return value from the invoked WASM function.
    #[get(type(copy))]
    pub(crate) return_value: i32,
    /// Total instructions metered during execution.
    #[get(type(copy))]
    pub(crate) fuel_used: u64,
    /// Native UI subtree emitted via `env::euv_emit_ui` (if any).
    #[get(skip)]
    pub(crate) emitted_spec: Option<DynamicNodeSpec>,
    /// Native global app bundle emitted via `env::euv_emit_bundle` (if any).
    #[get(skip)]
    pub(crate) emitted_bundle: Option<DynamicUpdateBundle>,
    /// Diagnostic messages emitted via `env::euv_log`.
    pub(crate) logs: Vec<String>,
}

/// Verified `.wasm` binary and parsed module cached locally for instant reload, hot-swap, and offline fallback.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct WasmCachedEntry {
    /// Source URL.
    pub(crate) url: String,
    /// Verified release version.
    #[get(type(copy))]
    pub(crate) version: u64,
    /// Verified FNV-1a checksum.
    #[get(type(copy))]
    pub(crate) checksum: u64,
    /// Shared verified raw `.wasm` binary bytes avoiding per-lookup clones.
    pub(crate) bytes: Rc<Vec<u8>>,
    /// Shared validated parsed `.wasm` module skipping re-parsing on hot-swap and rollback.
    pub(crate) parsed: Rc<WasmParsedModule>,
    /// Server ETag / content identifier.
    pub(crate) etag: String,
}

/// Verified mounted WASM revision snapshot stored on a partial slot or global rollback stack.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct WasmMountedSnapshot {
    /// Active release version.
    #[get(type(copy))]
    pub(crate) version: u64,
    /// Source URL.
    pub(crate) url: String,
    /// Verified checksum.
    #[get(type(copy))]
    pub(crate) checksum: u64,
    /// Shared parsed validated `.wasm` module kept ready for live `euv_on_event` callbacks.
    pub(crate) module: Rc<WasmParsedModule>,
    /// Current integer state value passed into `euv_render(state)` / updated by `euv_on_event`.
    #[get(type(copy))]
    pub(crate) state_value: i32,
    /// Optional emitted partial spec snapshot.
    #[get(skip)]
    pub(crate) spec: Option<DynamicNodeSpec>,
    /// Optional emitted global bundle snapshot.
    #[get(skip)]
    pub(crate) bundle: Option<DynamicUpdateBundle>,
}

/// Cumulative reactive telemetry counters for dynamic WASM loading, caching, sandboxing, and rollbacks.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, PartialEq)]
pub struct WasmDynamicTelemetry {
    /// Total download attempts initiated.
    #[get(type(copy))]
    pub(crate) downloads_started: u64,
    /// Total successful downloads + mounts.
    #[get(type(copy))]
    pub(crate) downloads_succeeded: u64,
    /// Total verified offline/local cache hits.
    #[get(type(copy))]
    pub(crate) cache_hits: u64,
    /// Total automatic transport retries executed.
    #[get(type(copy))]
    pub(crate) retries_performed: u64,
    /// Total automatic or manual rollbacks executed.
    #[get(type(copy))]
    pub(crate) rollbacks_executed: u64,
    /// Total WASM runtime traps isolated without harming host UI.
    #[get(type(copy))]
    pub(crate) sandbox_traps_caught: u64,
    /// Total infinite-loop fuel exhaustions terminated cleanly.
    #[get(type(copy))]
    pub(crate) fuel_exhaustions_caught: u64,
    /// Total checksum, signature, binary, or ABI rejections.
    #[get(type(copy))]
    pub(crate) integrity_rejections: u64,
    /// Total interactive events dispatched into mounted WASM modules.
    #[get(type(copy))]
    pub(crate) events_handled: u64,
}

/// Registered entry inside `RegistryWasmFetcher` for deterministic cross-platform CDN and fault simulation.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct RegistryWasmRecord {
    /// Raw `.wasm` bytes served for this URL.
    pub(crate) bytes: Vec<u8>,
    /// ETag label returned with the payload.
    pub(crate) etag: String,
    /// Optional injected fault scenario.
    #[get(type(copy))]
    pub(crate) fault: WasmFaultKind,
}

/// Cross-platform in-memory WASM CDN registry and deterministic fault-injection fetcher.
#[derive(Clone, Debug, Default)]
pub struct RegistryWasmFetcher {
    /// URL -> `.wasm` record registry.
    pub(crate) records: Rc<RefCell<HashMap<String, RegistryWasmRecord>>>,
    /// Global offline toggle simulating airplane mode across all URLs.
    pub(crate) offline: Rc<RefCell<bool>>,
}

/// Native pure-std HTTP (`http://`) and local filesystem (`file://`) WASM fetcher with timeout and progress streaming.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, PartialEq)]
pub struct HttpWasmFetcher {
    /// Socket connect/read timeout in milliseconds.
    #[get(type(copy))]
    pub(crate) timeout_ms: u64,
}

/// Internal interior-mutable state owned by `WasmDynamicManager`.
#[derive(CustomDebug)]
pub(crate) struct WasmDynamicManagerState {
    /// Active `DynamicUpdateHub` receiving compiled native scene updates.
    pub(crate) hub: DynamicUpdateHub,
    /// Pluggable transport fetcher (`HttpWasmFetcher`, `RegistryWasmFetcher`, or custom CDN).
    #[debug(skip)]
    pub(crate) fetcher: Rc<dyn WasmFetcher>,
    /// Sandbox fuel, memory, binary size, timeout, retry, and caching limits.
    pub(crate) config: WasmSandboxConfig,
    /// Monotonic request generation counter for cancellation and stale-response protection.
    pub(crate) next_request_id: u64,
    /// Active latest request generation per scope key.
    pub(crate) active_request_ids: HashMap<String, u64>,
    /// Verified `.wasm` binary cache keyed by cache key / URL.
    pub(crate) cache: HashMap<String, WasmCachedEntry>,
    /// Parsed validated module cache keyed by URL with `(checksum, module)` buckets so hot-swaps and rollbacks skip binary parsing without key allocation.
    pub(crate) parsed_cache: HashMap<String, Vec<(u64, Rc<WasmParsedModule>)>>,
    /// Mounted revision stacks per partial component slot ID.
    pub(crate) partial_stacks: HashMap<String, Vec<WasmMountedSnapshot>>,
    /// Mounted revision stacks per page route path.
    pub(crate) page_stacks: HashMap<String, Vec<WasmMountedSnapshot>>,
    /// Mounted revision stack for global full-app WASM takeovers.
    pub(crate) global_stack: Vec<WasmMountedSnapshot>,
    /// Per-scope imperative `WasmLoadState` values.
    pub(crate) load_states: HashMap<String, WasmLoadState>,
    /// Active global WASM version (`0` = built-in native shell).
    pub(crate) global_version: u64,
    /// Cumulative WASM dynamic telemetry snapshot.
    pub(crate) telemetry: WasmDynamicTelemetry,
    /// Last diagnostic log entries emitted by executed WASM modules.
    pub(crate) last_logs: Vec<String>,
    /// Monotonic identifier allocator for `on_change` listeners.
    pub(crate) next_change_listener_id: u64,
    /// Registered imperative change listeners.
    #[debug(skip)]
    pub(crate) change_listeners: Vec<(u64, WasmManagerChangeCallback)>,
}

/// Shared cross-platform manager orchestrating partial and global dynamic `.wasm` download, verification, execution, and native rendering.
#[derive(Clone, CustomDebug)]
pub struct WasmDynamicManager {
    /// Interior-mutable manager state shared across slots, pages, and host shell.
    pub(crate) inner: Rc<RefCell<WasmDynamicManagerState>>,
    /// Typed per-manager extension storage enabling lazy bridge attachment without borrowing `inner`.
    #[debug(skip)]
    pub(crate) extensions: Rc<RefCell<HashMap<TypeId, Rc<dyn Any>>>>,
}

/// Spec-compliant `.wasm` binary encoder producing genuine executable WebAssembly modules for euv native rendering.
#[derive(Clone, Data, Debug, Default)]
pub struct WasmModuleBuilder {
    /// ABI version returned by `euv_abi_version`.
    #[get(type(copy))]
    pub(crate) abi_version: u32,
    /// Whether to export `euv_render`.
    #[get(type(copy))]
    pub(crate) export_render: bool,
    /// Whether `euv_render` emits a global `DynamicUpdateBundle` instead of a partial `DynamicNodeSpec`.
    #[get(type(copy))]
    pub(crate) is_global_bundle: bool,
    /// UTF-8 JSON UI payload placed in linear memory and emitted via host import.
    pub(crate) ui_payload_json: String,
    /// Optional second variant JSON payload emitted when interactive state is odd (`state & 1 != 0`).
    pub(crate) alt_ui_payload_json: String,
    /// Optional diagnostic log line emitted during `euv_render`.
    pub(crate) log_message: String,
    /// Optional fault behavior compiled directly into `euv_render` bytecode (`InfiniteLoopOutOfFuel` / `ExecutionTrap`).
    #[get(type(copy))]
    pub(crate) fault: WasmFaultKind,
    /// Optional custom metadata section bytes.
    pub(crate) custom_meta: Vec<u8>,
}

/// Mutable execution context threaded through sandboxed WASM interpreter invocations.
pub(crate) struct WasmExecContext<'a> {
    /// Active WASM linear memory buffer (supports `memory.grow` up to `memory_max_bytes`).
    pub(crate) memory: &'a mut Vec<u8>,
    /// Current logical byte length of active linear memory inside `memory`.
    pub(crate) memory_len: usize,
    /// Hard sandbox linear memory ceiling in bytes.
    pub(crate) memory_max_bytes: usize,
    /// Active mutable global variable values initialized from `WasmParsedModule::globals`.
    pub(crate) globals: &'a mut [i32],
    /// Accumulated host import outputs and logs.
    pub(crate) out: &'a mut WasmExecutionOutput,
    /// Running instruction fuel counter.
    pub(crate) fuel_used: u64,
    /// Hard instruction fuel limit.
    pub(crate) max_fuel: u64,
    /// Current recursion call depth.
    pub(crate) depth: usize,
    /// Exclusive high-water linear memory byte index written during execution for surgical re-zeroing.
    pub(crate) dirty_end: usize,
}

/// Reusable thread-local linear memory backing store kept zeroed at rest between WASM invocations.
#[derive(Debug, Default)]
pub(crate) struct WasmMemoryPool {
    /// Contiguous zeroed linear memory bytes reused across `execute_wasm_export` calls.
    pub(crate) buffer: Vec<u8>,
}

/// Shared fetched or offline-cached `.wasm` payload bundle avoiding byte-vector copies.
pub(crate) struct WasmFetchedShare {
    /// Shared raw `.wasm` binary bytes.
    pub(crate) bytes: Rc<Vec<u8>>,
    /// Server ETag / content revision label.
    pub(crate) etag: String,
    /// Whether this payload originated from the verified offline cache.
    pub(crate) from_cache: bool,
}
