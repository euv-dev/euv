use super::*;

/// Lock-free atomic activity bitmask and monotonic generation counter allowing the UI thread to inspect background resource/media status in O(1) without locks or syscalls.
#[derive(Clone, Debug)]
pub struct ResourceActivityFlag {
    /// Bitmask of active `RESOURCE_ACTIVITY_*` flags (`0` when idle).
    pub(crate) bits: Arc<AtomicU8>,
    /// Monotonic transition counter incremented whenever `bits` changes or an explicit refresh is requested.
    pub(crate) generation: Arc<AtomicU64>,
}

/// Deterministic main-thread frame-loop polling governor preventing active audio/media playback from hammering status checks every 120Hz/240Hz frame.
#[derive(Clone, Copy, Debug, Eq, Getter, Hash, PartialEq)]
pub struct FramePollPacer {
    /// Minimum steady-state polling interval in milliseconds when no generation transition occurred.
    #[get(type(copy))]
    pub(crate) interval_ms: u64,
    /// Timestamp in milliseconds of the last completed poll.
    #[get(type(copy))]
    pub(crate) last_poll_ms: u64,
    /// Last observed resource generation token.
    #[get(type(copy))]
    pub(crate) last_generation: u64,
    /// Whether at least one poll has executed.
    #[get(type(copy))]
    pub(crate) initialized: bool,
}

/// Telemetry receipt returned by [`BudgetedEventChannel::drain_within_budget`].
#[derive(Clone, Copy, Debug, Default, Eq, Getter, Hash, New, PartialEq)]
pub struct ResourceDrainReceipt {
    /// Number of queued completions delivered to the UI thread during this frame slice.
    #[get(type(copy))]
    pub(crate) drained_count: usize,
    /// Whether draining stopped early because `max_items` or `budget_us` was reached and more events may remain queued.
    #[get(type(copy))]
    pub(crate) deferred_by_budget: bool,
}

/// Cloneable non-blocking producer handle returned by [`BudgetedEventChannel::sender`] across native and WebAssembly targets.
#[derive(Debug)]
pub struct ResourceEventSender<T> {
    /// Non-blocking native MPSC sender handle.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) sender: Sender<T>,
    /// Single-threaded shared queue handle on WebAssembly targets.
    #[cfg(target_arch = "wasm32")]
    pub(crate) queue: Rc<RefCell<VecDeque<T>>>,
}

/// Frame-budgeted non-blocking event channel delivering off-thread resource completions to the UI thread without stalling vsync.
#[derive(Debug)]
pub struct BudgetedEventChannel<T> {
    /// Non-blocking sender half cloned by off-thread resource workers.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) sender: Sender<T>,
    /// Receiver half drained exclusively on the UI thread within frame time budgets.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) receiver: Receiver<T>,
    /// Single-threaded queue used on WebAssembly targets.
    #[cfg(target_arch = "wasm32")]
    pub(crate) queue: Rc<RefCell<VecDeque<T>>>,
}

/// Internal prioritized task queue shared between callers and low-priority [`ResourceIsolationPool`] workers.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
pub(crate) struct ResourceQueueState {
    /// High-priority interactive off-thread jobs drained first.
    pub(crate) interactive: VecDeque<ResourceJob>,
    /// Media/audio/asset jobs drained after interactive work.
    pub(crate) media: VecDeque<ResourceJob>,
    /// Bulk background indexing and disk-scan jobs drained last.
    pub(crate) background: VecDeque<ResourceJob>,
    /// Parked worker thread entries `(allow_background, thread)` woken selectively upon task submission.
    pub(crate) parked_workers: Vec<(bool, Thread)>,
}

/// Shared atomic telemetry and prioritized queue backing a [`ResourceIsolationPool`].
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct ResourcePoolShared {
    /// Prioritized FIFO queues protected by Tokio async `Mutex` (never `std::sync::Mutex`).
    pub(crate) queues: Mutex<ResourceQueueState>,
    /// Shutdown signal set when the pool is dropped.
    pub(crate) shutdown: AtomicBool,
    /// Total jobs accepted by this pool.
    pub(crate) submitted: AtomicU64,
    /// Total jobs finished by this pool.
    pub(crate) completed: AtomicU64,
    /// Current number of queued or executing jobs.
    pub(crate) in_flight: AtomicUsize,
}

/// Bounded low-priority OS worker pool isolating heavy media, audio, model, and file I/O workloads from the UI render thread.
pub struct ResourceIsolationPool {
    /// Configured background worker count (`0` on WebAssembly inline mode).
    pub(crate) worker_count: usize,
    /// Shared queue and counters on native targets.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) shared: Arc<ResourcePoolShared>,
    /// Joined worker thread handles on native targets.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) workers: Vec<JoinHandle<()>>,
    /// Total jobs submitted on WebAssembly inline mode.
    #[cfg(target_arch = "wasm32")]
    pub(crate) submitted: AtomicU64,
    /// Total jobs completed on WebAssembly inline mode.
    #[cfg(target_arch = "wasm32")]
    pub(crate) completed: AtomicU64,
}

/// Internal timestamped value stored inside [`CachedResourceSnapshot`].
#[derive(Clone, Debug)]
pub(crate) struct CachedResourceEntry<T> {
    /// Last loaded resource snapshot payload.
    pub(crate) value: Option<T>,
    /// Timestamp in milliseconds when `value` was stored.
    pub(crate) updated_at_ms: u64,
}

/// Non-blocking TTL and generation-invalidated resource metadata cache that NEVER blocks or performs disk I/O on the UI thread.
#[derive(Clone)]
pub struct CachedResourceSnapshot<T> {
    /// Cached payload protected by `tokio::sync::RwLock` and accessed strictly via `try_read` on the UI thread.
    pub(crate) inner: Arc<RwLock<CachedResourceEntry<T>>>,
    /// Minimum refresh interval in milliseconds before the snapshot is considered stale.
    pub(crate) ttl_ms: u64,
    /// Monotonic version counter incremented on every background update.
    pub(crate) version: Arc<AtomicU64>,
    /// Dirty flag set by `invalidate()` to force the next background refresh regardless of TTL.
    pub(crate) dirty: Arc<AtomicBool>,
    /// Guard preventing duplicate concurrent background refresh jobs.
    pub(crate) refreshing: Arc<AtomicBool>,
}

/// Internal interior-mutable state owned by [`AssetLoader`].
#[derive(Debug, Default)]
pub(crate) struct AssetLoaderState {
    /// Embedded in-memory assets registered via `register_embedded` keyed by normalized path.
    pub(crate) embedded: HashMap<String, Vec<u8>>,
    /// Mounted `.euvpak` virtual filesystem archives searched in reverse mount order.
    pub(crate) paks: Vec<Arc<EuvPakArchive>>,
    /// Optional native filesystem root directory for bundle/local asset lookups.
    pub(crate) asset_root: Option<PathBuf>,
    /// Optional Web/CDN base URL prefix for remote asset resolution.
    pub(crate) base_url: Option<String>,
}

/// Unified cross-platform asset loader resolving transparently across embedded bytes, `.euvpak` VFS archives, native filesystem bundles, Web cache/base URLs, and `guest-wasm` host bridges.
#[derive(Clone, Debug, Default)]
pub struct AssetLoader {
    /// Shared asset registry and root configuration guarded by Tokio `RwLock`.
    pub(crate) state: Arc<RwLock<AssetLoaderState>>,
}
