/// Minimum configurable single-page texture dimension in pixels for multi-page glyph atlases.
pub const GLYPH_ATLAS_MIN_PAGE_DIM: u32 = 128;

/// Default maximum single-page texture dimension (`2048 x 2048`) for multi-page shelf glyph atlases.
pub const GLYPH_ATLAS_DEFAULT_PAGE_DIM: u32 = 2048;

/// Default maximum resident page count before LRU page eviction activates during multi-page packing.
pub const GLYPH_ATLAS_DEFAULT_MAX_PAGES: usize = 8;

/// Number of recent DPI snapshots retained for hysteresis when moving windows across 1x/2x/3x displays.
pub const GLYPH_ATLAS_DPI_HYSTERESIS_SLOTS: usize = 2;

/// Empty-slot sentinel inside `GlyphAtlas::glyph_index` (`u64::MAX` can never match a packed key).
pub(crate) const GLYPH_INDEX_EMPTY: u64 = u64::MAX;

/// 41-bit mask isolating the lossless packed `GlyphKey` payload inside a `glyph_index` slot.
pub(crate) const GLYPH_INDEX_KEY_MASK: u64 = (1_u64 << 41) - 1;

/// Bit offset of the 23-bit `entries` arena slot index inside a `glyph_index` slot.
pub(crate) const GLYPH_INDEX_SLOT_SHIFT: u32 = 41;

/// Initial power-of-two capacity of the open-addressed `GlyphAtlas::glyph_index` table.
pub(crate) const GLYPH_INDEX_INIT_CAP: usize = 128;

/// Initial reservation capacity of `GlyphAtlas::entries` on first insertion.
pub(crate) const GLYPH_ENTRIES_INIT_CAP: usize = 64;

/// Multiplicative avalanche constant for single-probe `GlyphKey` hashing.
pub(crate) const GLYPH_INDEX_HASH_MULT: u64 = 0x517C_C1B7_2722_0A95;

/// Minimum width and height in pixels for a packed GPU RGBA8 glyph texture atlas.
pub(crate) const ATLAS_MIN_DIM: u32 = 16;

/// Maximum glyph count whose shelf placements stay on the stack during `pack_rgba_atlas`.
pub(crate) const ATLAS_STACK_PLACEMENTS: usize = 32;

/// Default resident memory budget for `GlyphAtlas` (8 MiB) before LRU eviction activates.
pub(crate) const GLYPH_ATLAS_DEFAULT_BUDGET_BYTES: usize = 8 * 1024 * 1024;

/// Minimum configurable resident memory budget for `GlyphAtlas` (1 KiB).
pub(crate) const GLYPH_ATLAS_MIN_BUDGET_BYTES: usize = 1024;

/// Fixed per-entry metadata overhead (struct fields, index slot, and LRU tick) counted toward `GlyphAtlas::resident_bytes`.
pub(crate) const GLYPH_ENTRY_OVERHEAD_BYTES: usize = 64;

/// Lowest ASCII decimal digit byte (`0`) prewarmed in a single batch when any digit glyph is requested.
pub(crate) const ASCII_DIGIT_ZERO: u8 = b'0';

/// Highest ASCII decimal digit byte (`9`) prewarmed in a single batch when any digit glyph is requested.
pub(crate) const ASCII_DIGIT_NINE: u8 = b'9';

/// Tag bit distinguishing multi-codepoint grapheme cluster arena slots from single-scalar `entries` slots.
pub(crate) const CLUSTER_GLYPH_SLOT_BIT: u32 = 0x4000_0000;

/// Maximum number of concurrently resident multi-codepoint grapheme cluster slots before retired-LRU eviction activates.
pub(crate) const GLYPH_ATLAS_MAX_CLUSTERS: usize = 4096;

/// Default resident memory budget for `GlyphAtlas::cluster_entries` (`16 MiB`) when `budget_bytes` is unset.
pub(crate) const GLYPH_ATLAS_CLUSTER_DEFAULT_BUDGET_BYTES: usize = 16 * 1024 * 1024;

/// Sentinel `style_sig` marking an evicted, reusable slot inside `GlyphAtlas::cluster_entries`.
pub(crate) const CLUSTER_SLOT_FREE_SIG: u32 = u32::MAX;

/// Empty-slot sentinel inside the flat open-addressed `GlyphAtlas::cluster_index` table.
pub(crate) const CLUSTER_INDEX_EMPTY: u64 = u64::MAX;

/// Tombstone sentinel inside the flat open-addressed `GlyphAtlas::cluster_index` table.
pub(crate) const CLUSTER_INDEX_TOMBSTONE: u64 = u64::MAX - 1;

/// Upper 32-bit mask extracting the 31-bit hash fingerprint from a packed `cluster_index` entry.
pub(crate) const CLUSTER_INDEX_TAG_MASK: u64 = 0xFFFF_FFFF_0000_0000;

/// Initial power-of-two capacity of the flat open-addressed `GlyphAtlas::cluster_index` table.
pub(crate) const CLUSTER_INDEX_INIT_CAP: usize = 64;
