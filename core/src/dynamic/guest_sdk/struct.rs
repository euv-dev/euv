use super::*;

/// Cache key combining text content hash, text length, packed typography style, and wrap constraint.
#[derive(Clone, Copy, Debug, Eq, Hash, New, PartialEq)]
pub(crate) struct GuestTextMeasureKey {
    /// Deterministic 64-bit FNV-1a hash of the UTF-8 text string.
    pub(crate) text_hash: u64,
    /// UTF-8 byte length guarding against hash collisions across differing lengths.
    pub(crate) text_len: usize,
    /// Deterministic 64-bit hash of the encoded `TextStyle` wire bytes.
    pub(crate) style_hash: u64,
    /// Quantized bit pattern of the maximum wrap width constraint (`f32::to_bits`).
    pub(crate) max_width_bits: u32,
}

/// Bounded FIFO/LRU-style cache avoiding redundant `"euv_host::measure_text"` calls across frames.
#[derive(Clone, Debug)]
pub struct GuestTextMeasureCache {
    /// Cached logical `(width, height)` results keyed by text, style, and wrap width.
    pub(crate) entries: HashMap<GuestTextMeasureKey, Size>,
    /// Insertion-order eviction queue bounding total memory footprint.
    pub(crate) order: VecDeque<GuestTextMeasureKey>,
    /// Maximum entry count before oldest entries are evicted.
    pub(crate) capacity: usize,
    /// Cumulative cache hits for telemetry and verification.
    pub(crate) hits: u64,
    /// Cumulative cache misses forwarded to the host measurement import.
    pub(crate) misses: u64,
}

/// Safe native byte-arena emulating 32-bit WebAssembly linear memory offsets for host-side unit testing.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub(crate) struct GuestNativeArena {
    /// Contiguous byte backing buffer indexed by non-zero 32-bit offsets.
    pub(crate) bytes: Vec<u8>,
    /// Active allocation map recording `offset -> allocated_len`.
    pub(crate) live: HashMap<u32, usize>,
}

/// Thread-local execution state owned by `GuestSdkHost` inside a guest WebAssembly module.
#[derive(CustomDebug)]
pub(crate) struct GuestSdkHarnessState {
    /// Mounted type-erased `GuestApp` instance (`None` before `init_app` or after `shutdown`).
    #[debug(skip)]
    pub(crate) app: Option<Box<dyn Any>>,
    /// Reusable `DisplayList` populated by `GuestApp::render` with zero per-frame `Vec` reallocation.
    pub(crate) display_list: DisplayList,
    /// Reusable encoded `DisplayList` wire buffer exposed directly to the host linear-memory reader.
    pub(crate) render_buf: Vec<u8>,
    /// Reusable encoded `GuestSwapEnvelope` wire buffer exposed directly to the host snapshot reader.
    pub(crate) snapshot_buf: Vec<u8>,
    /// Safe linear-memory emulation arena used when executing `GuestSdkHost` on 64-bit native targets.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) native_arena: GuestNativeArena,
    /// Active 8-byte-aligned linear-memory allocations tracked on 32-bit `wasm32` targets.
    #[cfg(target_arch = "wasm32")]
    pub(crate) wasm_allocs: HashMap<u32, Vec<u64>>,
}

/// Zero-size namespace exposing the complete Guest ABI v2 guest-side SDK harness and host-import wrappers.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct GuestSdkHost;

/// Thread-local guest storage mirror correlating `euv_host::storage_op` handles with `GuestHostEvent::StorageResult` responses.
#[derive(Clone, Debug, Default)]
pub(crate) struct GuestStorageCache {
    /// Cached key-value entries keyed by full namespaced key (`"{namespace}:{key}"`), where `None` marks a host-confirmed miss.
    pub(crate) values: HashMap<String, Option<String>>,
    /// In-flight host `GET` operation IDs mapped to their full namespaced key.
    pub(crate) pending_gets: HashMap<u64, String>,
    /// Full namespaced keys currently awaiting an in-flight `GET` completion to deduplicate repeated IPC calls.
    pub(crate) in_flight_keys: HashSet<String>,
}
