use super::*;

/// Structured health check payload emitted off-thread by `GET /ai/health`.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, Serialize)]
pub(crate) struct DevBridgeHealthPayload {
    /// Health status string (`"ok"`).
    pub(crate) status: String,
    /// Total requests served since bridge startup.
    pub(crate) requests_served: u64,
    /// Total requests rejected due to bounded queue saturation.
    pub(crate) backpressure_rejected: u64,
    /// Total requests rejected due to read-only or expired session policy.
    pub(crate) auth_rejected: u64,
    /// Total intermediate observation frames dropped via latest-frame coalescing.
    pub(crate) dropped_observations: u64,
    /// Latest published observation sequence number.
    pub(crate) observation_seq: u64,
    /// Whether action endpoints require an explicit `ReadAndAct` session token.
    pub(crate) read_only_default: bool,
    /// Current approximate pending UI command queue depth.
    pub(crate) queue_depth: usize,
    /// Default AI Schema protocol identifier.
    pub(crate) protocol: String,
    /// All supported AI Schema protocol identifiers.
    pub(crate) supported_protocols: Vec<String>,
}

/// Shared latest-frame coalescing mailbox isolating observation reads completely off the UI thread.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Default)]
pub(crate) struct DevBridgeObservationSlot {
    /// Most recently published observation frame.
    pub(crate) latest: Option<AiObservationFrame>,
    /// Monotonic counter of published frames.
    pub(crate) published_seq: u64,
    /// Highest observation sequence consumed by a reader.
    pub(crate) last_read_seq: u64,
    /// Cumulative count of coalesced frames dropped before being read.
    pub(crate) dropped_total: u64,
    /// Bounded compact ref and semantic-diff tracker synchronized with published observation sequences.
    pub(crate) compact_tracker: AiCompactTracker,
}

/// Shared security and short-lived session capability registry evaluated off-thread by the HTTP worker.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct DevBridgeSecurityState {
    /// When `true`, action endpoints require an active unexpired `ReadAndAct` session token.
    pub(crate) read_only_default: bool,
    /// Scoped target application identifier bound to issued sessions.
    pub(crate) app_scope: String,
    /// Registered short-lived capability sessions.
    pub(crate) sessions: Vec<DevBridgeSession>,
    /// Optional injectable millisecond clock for deterministic expiration tests.
    pub(crate) clock_ms: Option<Arc<AtomicU64>>,
}

/// Bounded UI-thread command dispatched from the resident background HTTP worker thread.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct BridgeUiCommand {
    /// Decoded AI Schema request to execute on the UI thread.
    pub(crate) request: AiSchemaRequest,
    /// One-shot bounded reply channel back to the background HTTP worker.
    pub(crate) reply_tx: SyncSender<AiSchemaResponse>,
}

/// Parsed HTTP request metadata used to enforce loopback Host and Origin policy before routing.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct BridgeParsedRequest {
    /// HTTP method from the request line.
    pub(crate) method: String,
    /// Normalized request path without its query string.
    pub(crate) path: String,
    /// Raw query string without the leading separator.
    pub(crate) query: String,
    /// Decoded request body bounded by the parsed Content-Length.
    pub(crate) body: String,
    /// Optional bearer or session capability token.
    pub(crate) token: Option<String>,
    /// Optional Origin header supplied by browser clients.
    pub(crate) origin: Option<String>,
    /// Required Host authority supplied by HTTP clients.
    pub(crate) host: Option<String>,
    /// Whether the Host header appeared more than once in the request headers.
    pub(crate) duplicate_host: bool,
    /// Whether the Origin header appeared more than once in the request headers.
    pub(crate) duplicate_origin: bool,
}

/// Non-blocking incoming HTTP client socket currently accumulating headers and body bytes on the worker thread.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct PendingClientRead {
    /// Connected non-blocking client TCP socket.
    pub(crate) stream: TcpStream,
    /// Accumulated raw HTTP request bytes.
    pub(crate) raw_bytes: Vec<u8>,
    /// Byte index immediately after `\r\n\r\n` once headers are complete.
    pub(crate) header_end: Option<usize>,
    /// Parsed `Content-Length` byte count.
    pub(crate) content_length: usize,
    /// Absolute deadline to abandon incomplete reads.
    pub(crate) deadline: Instant,
}

/// Accepted HTTP client socket waiting asynchronously for the UI thread to finish its command.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct WaitingClientReply {
    /// Connected client TCP socket awaiting HTTP response bytes.
    pub(crate) stream: TcpStream,
    /// One-shot reply receiver fulfilled by `DevAutomationBridge::poll_budgeted`.
    pub(crate) reply_rx: Receiver<AiSchemaResponse>,
    /// Validated loopback Origin to reflect in CORS response headers.
    pub(crate) allowed_origin: Option<String>,
    /// Absolute deadline to emit `504 Gateway Timeout` if UI stops polling.
    pub(crate) deadline: Instant,
}

/// Resident background worker state isolating TCP accept, HTTP parsing, auth enforcement, observation coalescing, and JSON serialization off the UI thread.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct BridgeWorkerState {
    /// Non-blocking loopback TCP listener owned exclusively by the worker thread.
    pub(crate) listener: TcpListener,
    /// Bounded control channel sender pushing decoded commands to the UI thread without blocking.
    pub(crate) ui_tx: SyncSender<BridgeUiCommand>,
    /// Cooperative shutdown signal set by `DevAutomationBridge::drop`.
    pub(crate) shutdown: Arc<AtomicBool>,
    /// Atomic count of completed requests.
    pub(crate) requests_served: Arc<AtomicU64>,
    /// Atomic count of requests rejected with HTTP `429` / `BACKPRESSURE`.
    pub(crate) backpressure_rejected: Arc<AtomicU64>,
    /// Atomic count of requests rejected due to capability/session policy (`401`/`403`).
    pub(crate) auth_rejected: Arc<AtomicU64>,
    /// Approximate depth of pending commands waiting in the bounded UI channel.
    pub(crate) pending_count: Arc<AtomicUsize>,
    /// Shared security policy and capability session registry.
    pub(crate) security: Arc<RwLock<DevBridgeSecurityState>>,
    /// Shared coalesced latest-frame observation mailbox.
    pub(crate) observation_slot: Arc<RwLock<DevBridgeObservationSlot>>,
    /// Non-blocking client sockets currently reading HTTP request payloads.
    pub(crate) reading: Vec<PendingClientRead>,
    /// Non-blocking client sockets awaiting UI-thread responses.
    pub(crate) waiting: Vec<WaitingClientReply>,
}

/// Short-lived capability session scoped to a specific application and capability tier.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct DevBridgeSession {
    /// Unique session identifier.
    pub(crate) session_id: String,
    /// Secret bearer/header token presented by the client.
    pub(crate) token: String,
    /// Capability tier (`ReadOnly` or `ReadAndAct`).
    #[get(type(copy))]
    pub(crate) capability: DevBridgeCapability,
    /// Target application scope identifier.
    pub(crate) app_scope: String,
    /// Expiration timestamp in epoch milliseconds (`0` means non-expiring in tests).
    #[get(type(copy))]
    pub(crate) expires_at_ms: u64,
    /// Whether this session has been explicitly revoked.
    #[get(type(copy))]
    pub(crate) revoked: bool,
}

/// Coalesced latest-frame observation published from the UI thread with explicit dropped/gap markers.
#[derive(Clone, Data, Debug, Deserialize, PartialEq, Serialize)]
pub struct AiObservationFrame {
    /// Monotonic published observation sequence number.
    #[get(type(copy))]
    pub(crate) observation_seq: u64,
    /// Captured frame identifier.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Captured scene revision.
    #[get(type(copy))]
    pub(crate) scene_revision: u64,
    /// Whether pixels and scene revision are synchronized on this frame.
    #[get(type(copy))]
    pub(crate) synced: bool,
    /// Number of intermediate published frames coalesced/dropped since the previous observation read.
    #[get(type(copy))]
    pub(crate) dropped_since_last_read: u64,
    /// True when one or more published frames were dropped before this read.
    #[get(type(copy))]
    pub(crate) gap_detected: bool,
    /// Auditable count of sensitive fields redacted in this observation.
    #[get(type(copy))]
    pub(crate) redacted_field_count: usize,
    /// Pixel capture source classification.
    #[get(type(copy))]
    pub(crate) capture_source: AiCaptureSource,
    /// Latest coalesced AI Schema v2 snapshot (without requiring a UI-thread round-trip on read).
    #[get(skip)]
    pub(crate) snapshot: Option<AiRuntimeSnapshot>,
}

/// Dev-only live non-blocking AI Schema v1/v2 loopback inspector bridge; compiles to a zero-sized no-op in release builds.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
#[derive(CustomDebug, Data)]
pub struct DevAutomationBridge {
    /// Bound socket address string.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) bound_addr: String,
    /// Fixed bounded control queue capacity.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) queue_capacity: usize,
    /// Whether the resident background TCP worker is active.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) active: bool,
    /// Shared atomic count of total served requests.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) requests_served: Arc<AtomicU64>,
    /// Shared atomic count of requests rejected due to bounded queue saturation.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) backpressure_rejected: Arc<AtomicU64>,
    /// Shared atomic count of requests rejected due to capability/session policy.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) auth_rejected: Arc<AtomicU64>,
    /// Shared approximate pending queue depth.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) pending_count: Arc<AtomicUsize>,
    /// Shared security policy and capability session registry.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) security: Arc<RwLock<DevBridgeSecurityState>>,
    /// Shared coalesced latest-frame observation mailbox.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) observation_slot: Arc<RwLock<DevBridgeObservationSlot>>,
    /// Per-bridge incremental revision delta tracker owned by the UI thread.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) delta_tracker: AiDeltaTracker,
    /// Cooperative shutdown flag stopping the background worker cleanly on drop.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) shutdown: Arc<AtomicBool>,
    /// Non-blocking UI-thread command receiver drained strictly within frame budgets.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) ui_rx: Option<Receiver<BridgeUiCommand>>,
    /// Resident background network/JSON worker thread handle.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) worker: Option<JoinHandle<()>>,
    /// Optional host-application telemetry and control hooks.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    pub(crate) hooks: Option<AiAppHooks>,
}

/// Zero-sized release stub for `DevAutomationBridge` guaranteeing zero memory or CPU overhead in release builds.
#[cfg(any(
    target_arch = "wasm32",
    not(any(debug_assertions, feature = "devtools"))
))]
#[derive(Clone, Copy, Debug, Default)]
pub struct DevAutomationBridge;
