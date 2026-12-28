/// Initial preallocated capacity for reactive arena slots (slimmed to ~12 KiB cold-start footprint).
pub(crate) const INITIAL_ARENA_CAPACITY: usize = 32;

/// Initial capacity for the reusable dirty-propagation scratch queue.
pub(crate) const INITIAL_DIRTY_QUEUE_CAPACITY: usize = 4;

/// Maximum flush iterations before breaking a cyclic reactive loop safely.
pub(crate) const MAX_FLUSH_ITERATIONS: usize = 1024;

/// Sentinel edge index indicating the end of an intrusive doubly-linked edge list or an unlinked slot.
pub(crate) const EDGE_NONE: u32 = u32::MAX;

/// High tag bit distinguishing memo sources from signals and effect subscribers from memos in packed edge tags.
pub(crate) const EDGE_KIND_BIT: u32 = 1u32 << 31;

/// Index mask stripping `EDGE_KIND_BIT` from a packed source or subscriber tag.
pub(crate) const EDGE_INDEX_MASK: u32 = !EDGE_KIND_BIT;

/// Dependency count threshold above which a subscriber's edges are indexed in `ReactiveRuntime::edge_index` for O(1) lookup.
pub(crate) const EDGE_INDEX_THRESHOLD: u32 = 16;

/// Empty-slot sentinel key for `ReactiveEdgeIndex` open-addressed hash slots.
pub(crate) const EDGE_INDEX_EMPTY: u64 = u64::MAX;

/// Tombstone sentinel key marking deleted slots in `ReactiveEdgeIndex`.
pub(crate) const EDGE_INDEX_TOMBSTONE: u64 = u64::MAX - 1;

/// Initial power-of-two slot capacity allocated when `ReactiveEdgeIndex` receives its first entry.
pub(crate) const EDGE_INDEX_INITIAL_CAP: usize = 64;

/// Golden-ratio 64-bit Fibonacci hashing multiplier for zero-SipHash open-addressed integer tables.
pub(crate) const EDGE_INDEX_HASH_MUL: u64 = 0x517C_C1B7_2722_0A95;

/// Maximum effect batch length sorted in-place with zero-allocation insertion sort in `flush_effects`.
pub(crate) const FLUSH_INSERTION_SORT_MAX: usize = 24;

/// Fallback message recorded when a scope cleanup callback panics with a non-string payload.
pub(crate) const REACTIVE_UNKNOWN_PANIC_PAYLOAD: &str = "unknown panic payload";
