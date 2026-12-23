/// Default resident memory budget for `TextShapingCache` (4 MiB) before LRU eviction activates.
pub const TEXT_SHAPING_DEFAULT_BUDGET_BYTES: usize = 4 * 1024 * 1024;

/// Minimum configurable resident memory budget for `TextShapingCache` (4 KiB).
pub const TEXT_SHAPING_MIN_BUDGET_BYTES: usize = 4 * 1024;

/// Fixed per-entry metadata overhead counted toward `TextShapingCache::resident_bytes`.
pub(crate) const TEXT_SHAPING_ENTRY_OVERHEAD_BYTES: usize = 96;

/// Primary 64-bit FNV-1a offset basis for shaping key hashing.
pub(crate) const SHAPING_FNV_OFFSET_A: u64 = 0xcbf2_9ce4_8422_2325;

/// Secondary 64-bit hash seed for 128-bit collision-resistant shaping keys.
pub(crate) const SHAPING_FNV_OFFSET_B: u64 = 0x8422_2325_cbf2_9ce4;

/// 64-bit FNV-1a prime multiplier.
pub(crate) const SHAPING_FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// 64-bit FxHash multiplicative avalanche constant for single-probe table lookups.
pub(crate) const SHAPING_FX_MULT: u64 = 0x517C_C1B7_2722_0A95;

/// Empty-slot sentinel inside open-addressed shaping index tables (bit 63 set).
pub(crate) const SHAPING_INDEX_EMPTY: u64 = u64::MAX;

/// Tombstone sentinel marking an evicted slot reusable on subsequent inserts (bit 63 set).
pub(crate) const SHAPING_INDEX_TOMBSTONE: u64 = u64::MAX - 1;

/// Sentinel LRU handle indicating the head/tail boundary of the intrusive O(1) LRU list.
pub(crate) const SHAPING_NODE_NONE: u32 = u32::MAX;

/// High-bit tag distinguishing line-break LRU handles from shaping-run LRU handles.
pub(crate) const SHAPING_LRU_LINE_BREAK_BIT: u32 = 1 << 31;

/// Mask extracting the 31-bit arena slot index from a tagged LRU handle.
pub(crate) const SHAPING_LRU_INDEX_MASK: u32 = 0x7FFF_FFFF;

/// Initial power-of-two capacity for each open-addressed index table allocated lazily on first miss.
pub(crate) const SHAPING_INDEX_INIT_CAP: usize = 64;

/// UAX #9 BiDi class: Left-to-Right (`L`).
pub(crate) const BIDI_L: u8 = 0;

/// UAX #9 BiDi class: Right-to-Left (`R`).
pub(crate) const BIDI_R: u8 = 1;

/// UAX #9 BiDi class: Arabic Letter (`AL`).
pub(crate) const BIDI_AL: u8 = 2;

/// UAX #9 BiDi class: European Number (`EN`).
pub(crate) const BIDI_EN: u8 = 3;

/// UAX #9 BiDi class: European Separator (`ES`).
pub(crate) const BIDI_ES: u8 = 4;

/// UAX #9 BiDi class: European Terminator (`ET`).
pub(crate) const BIDI_ET: u8 = 5;

/// UAX #9 BiDi class: Arabic Number (`AN`).
pub(crate) const BIDI_AN: u8 = 6;

/// UAX #9 BiDi class: Common Separator (`CS`).
pub(crate) const BIDI_CS: u8 = 7;

/// UAX #9 BiDi class: Nonspacing Mark (`NSM`).
pub(crate) const BIDI_NSM: u8 = 8;

/// UAX #9 BiDi class: Boundary Neutral (`BN`).
pub(crate) const BIDI_BN: u8 = 9;

/// UAX #9 BiDi class: Paragraph Separator (`B`).
pub(crate) const BIDI_B: u8 = 10;

/// UAX #9 BiDi class: Segment Separator (`S`).
pub(crate) const BIDI_S: u8 = 11;

/// UAX #9 BiDi class: White Space (`WS`).
pub(crate) const BIDI_WS: u8 = 12;

/// UAX #9 BiDi class: Other Neutral (`ON`).
pub(crate) const BIDI_ON: u8 = 13;

/// UAX #9 BiDi class: Left-to-Right Embedding (`LRE`).
pub(crate) const BIDI_LRE: u8 = 14;

/// UAX #9 BiDi class: Left-to-Right Override (`LRO`).
pub(crate) const BIDI_LRO: u8 = 15;

/// UAX #9 BiDi class: Right-to-Left Embedding (`RLE`).
pub(crate) const BIDI_RLE: u8 = 16;

/// UAX #9 BiDi class: Right-to-Left Override (`RLO`).
pub(crate) const BIDI_RLO: u8 = 17;

/// UAX #9 BiDi class: Pop Directional Format (`PDF`).
pub(crate) const BIDI_PDF: u8 = 18;

/// UAX #9 BiDi class: Left-to-Right Isolate (`LRI`).
pub(crate) const BIDI_LRI: u8 = 19;

/// UAX #9 BiDi class: Right-to-Left Isolate (`RLI`).
pub(crate) const BIDI_RLI: u8 = 20;

/// UAX #9 BiDi class: First Strong Isolate (`FSI`).
pub(crate) const BIDI_FSI: u8 = 21;

/// UAX #9 BiDi class: Pop Directional Isolate (`PDI`).
pub(crate) const BIDI_PDI: u8 = 22;

/// Maximum explicit embedding level permitted by UAX #9 (`max_depth = 125`).
pub(crate) const BIDI_MAX_DEPTH: u8 = 125;

/// Maximum paired bracket stack depth specified by UAX #9 BD16 (`63`).
pub(crate) const BIDI_MAX_BRACKET_STACK: usize = 63;

/// Fixed power-of-two slot capacity for the thread-local direct-mapped BiDi level cache.
pub(crate) const BIDI_LEVEL_CACHE_CAPACITY: usize = 256;

/// Maximum UTF-8 byte length eligible for insertion into the thread-local BiDi level cache.
pub(crate) const BIDI_LEVEL_CACHE_MAX_BYTES: usize = 512;

/// Direct 128-entry ASCII `Bidi_Class` lookup table eliminating branch chains on ASCII text.
pub(crate) const BIDI_ASCII_CLASS: [u8; 128] = [
    BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_S,
    BIDI_B, BIDI_S, BIDI_WS, BIDI_B, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN,
    BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_BN, BIDI_B, BIDI_B, BIDI_B, BIDI_S,
    BIDI_WS, BIDI_ON, BIDI_ON, BIDI_ET, BIDI_ET, BIDI_ET, BIDI_ON, BIDI_ON, BIDI_ON, BIDI_ON,
    BIDI_ON, BIDI_ES, BIDI_CS, BIDI_ES, BIDI_CS, BIDI_CS, BIDI_EN, BIDI_EN, BIDI_EN, BIDI_EN,
    BIDI_EN, BIDI_EN, BIDI_EN, BIDI_EN, BIDI_EN, BIDI_EN, BIDI_CS, BIDI_ON, BIDI_ON, BIDI_ON,
    BIDI_ON, BIDI_ON, BIDI_ON, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L,
    BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L,
    BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_ON, BIDI_ON, BIDI_ON, BIDI_ON, BIDI_ON,
    BIDI_ON, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L,
    BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_L,
    BIDI_L, BIDI_L, BIDI_L, BIDI_L, BIDI_ON, BIDI_ON, BIDI_ON, BIDI_ON, BIDI_BN,
];

/// Sorted non-overlapping non-ASCII Unicode `Bidi_Class` ranges `(start_cp, end_cp, bidi_class)` defaulting unmatched scalars to `BIDI_L`.
pub(crate) const BIDI_CLASS_RANGES: &[(u32, u32, u8)] = &[
    (0x0080, 0x0084, BIDI_BN),
    (0x0085, 0x0085, BIDI_B),
    (0x0086, 0x009F, BIDI_BN),
    (0x00A0, 0x00A0, BIDI_CS),
    (0x00A1, 0x00A1, BIDI_ON),
    (0x00A2, 0x00A5, BIDI_ET),
    (0x00A6, 0x00A9, BIDI_ON),
    (0x00AB, 0x00AC, BIDI_ON),
    (0x00AD, 0x00AD, BIDI_BN),
    (0x00AE, 0x00AF, BIDI_ON),
    (0x00B0, 0x00B1, BIDI_ET),
    (0x00B2, 0x00B3, BIDI_EN),
    (0x00B4, 0x00B4, BIDI_ON),
    (0x00B6, 0x00B8, BIDI_ON),
    (0x00B9, 0x00B9, BIDI_EN),
    (0x00BB, 0x00BF, BIDI_ON),
    (0x00D7, 0x00D7, BIDI_ON),
    (0x00F7, 0x00F7, BIDI_ON),
    (0x0300, 0x036F, BIDI_NSM),
    (0x0483, 0x0489, BIDI_NSM),
    (0x0590, 0x0590, BIDI_R),
    (0x0591, 0x05BD, BIDI_NSM),
    (0x05BE, 0x05BE, BIDI_R),
    (0x05BF, 0x05BF, BIDI_NSM),
    (0x05C0, 0x05C0, BIDI_R),
    (0x05C1, 0x05C2, BIDI_NSM),
    (0x05C3, 0x05C3, BIDI_R),
    (0x05C4, 0x05C5, BIDI_NSM),
    (0x05C6, 0x05C6, BIDI_R),
    (0x05C7, 0x05C7, BIDI_NSM),
    (0x05C8, 0x05FF, BIDI_R),
    (0x0600, 0x0605, BIDI_AN),
    (0x0606, 0x0607, BIDI_ON),
    (0x0608, 0x0608, BIDI_AL),
    (0x0609, 0x060A, BIDI_ET),
    (0x060B, 0x060B, BIDI_AL),
    (0x060C, 0x060C, BIDI_CS),
    (0x060D, 0x060D, BIDI_AL),
    (0x060E, 0x060F, BIDI_ON),
    (0x0610, 0x061A, BIDI_NSM),
    (0x061B, 0x064A, BIDI_AL),
    (0x064B, 0x065F, BIDI_NSM),
    (0x0660, 0x0669, BIDI_AN),
    (0x066A, 0x066A, BIDI_ET),
    (0x066B, 0x066C, BIDI_AN),
    (0x066D, 0x066F, BIDI_AL),
    (0x0670, 0x0670, BIDI_NSM),
    (0x0671, 0x06D5, BIDI_AL),
    (0x06D6, 0x06DC, BIDI_NSM),
    (0x06DD, 0x06DD, BIDI_AN),
    (0x06DE, 0x06DE, BIDI_ON),
    (0x06DF, 0x06E4, BIDI_NSM),
    (0x06E5, 0x06E6, BIDI_AL),
    (0x06E7, 0x06E8, BIDI_NSM),
    (0x06E9, 0x06E9, BIDI_ON),
    (0x06EA, 0x06ED, BIDI_NSM),
    (0x06EE, 0x06EF, BIDI_AL),
    (0x06F0, 0x06F9, BIDI_EN),
    (0x06FA, 0x0710, BIDI_AL),
    (0x0711, 0x0711, BIDI_NSM),
    (0x0712, 0x072F, BIDI_AL),
    (0x0730, 0x074A, BIDI_NSM),
    (0x074D, 0x07A5, BIDI_AL),
    (0x07A6, 0x07B0, BIDI_NSM),
    (0x07B1, 0x07BF, BIDI_AL),
    (0x07C0, 0x07EA, BIDI_R),
    (0x07EB, 0x07F3, BIDI_NSM),
    (0x07F4, 0x07F5, BIDI_R),
    (0x07F6, 0x07F9, BIDI_ON),
    (0x07FA, 0x0815, BIDI_R),
    (0x0816, 0x082D, BIDI_NSM),
    (0x082E, 0x085F, BIDI_R),
    (0x0860, 0x088F, BIDI_AL),
    (0x0890, 0x0891, BIDI_AN),
    (0x0897, 0x08E1, BIDI_NSM),
    (0x08E2, 0x08E2, BIDI_AN),
    (0x08E3, 0x08FF, BIDI_NSM),
    (0x0901, 0x0902, BIDI_NSM),
    (0x093C, 0x093C, BIDI_NSM),
    (0x0941, 0x0948, BIDI_NSM),
    (0x094D, 0x094D, BIDI_NSM),
    (0x0951, 0x0957, BIDI_NSM),
    (0x0E31, 0x0E31, BIDI_NSM),
    (0x0E34, 0x0E3A, BIDI_NSM),
    (0x0E47, 0x0E4E, BIDI_NSM),
    (0x0EB1, 0x0EB1, BIDI_NSM),
    (0x0EB4, 0x0EBC, BIDI_NSM),
    (0x0EC8, 0x0ECD, BIDI_NSM),
    (0x0F71, 0x0F7E, BIDI_NSM),
    (0x0F80, 0x0F84, BIDI_NSM),
    (0x1680, 0x1680, BIDI_WS),
    (0x17B7, 0x17BD, BIDI_NSM),
    (0x17C6, 0x17C6, BIDI_NSM),
    (0x17C9, 0x17D3, BIDI_NSM),
    (0x1AB0, 0x1AFF, BIDI_NSM),
    (0x1DC0, 0x1DFF, BIDI_NSM),
    (0x2000, 0x200A, BIDI_WS),
    (0x200B, 0x200D, BIDI_BN),
    (0x200E, 0x200E, BIDI_L),
    (0x200F, 0x200F, BIDI_R),
    (0x2010, 0x2027, BIDI_ON),
    (0x2028, 0x2028, BIDI_WS),
    (0x2029, 0x2029, BIDI_B),
    (0x202A, 0x202A, BIDI_LRE),
    (0x202B, 0x202B, BIDI_RLE),
    (0x202C, 0x202C, BIDI_PDF),
    (0x202D, 0x202D, BIDI_LRO),
    (0x202E, 0x202E, BIDI_RLO),
    (0x202F, 0x202F, BIDI_CS),
    (0x2030, 0x2034, BIDI_ET),
    (0x2035, 0x2043, BIDI_ON),
    (0x2044, 0x2044, BIDI_CS),
    (0x2045, 0x205E, BIDI_ON),
    (0x205F, 0x205F, BIDI_WS),
    (0x2060, 0x2064, BIDI_BN),
    (0x2066, 0x2066, BIDI_LRI),
    (0x2067, 0x2067, BIDI_RLI),
    (0x2068, 0x2068, BIDI_FSI),
    (0x2069, 0x2069, BIDI_PDI),
    (0x206A, 0x206F, BIDI_BN),
    (0x2070, 0x2070, BIDI_EN),
    (0x2074, 0x2079, BIDI_EN),
    (0x207A, 0x207B, BIDI_ES),
    (0x207C, 0x207E, BIDI_ON),
    (0x2080, 0x2089, BIDI_EN),
    (0x208A, 0x208B, BIDI_ES),
    (0x208C, 0x208E, BIDI_ON),
    (0x20A0, 0x20CF, BIDI_ET),
    (0x20D0, 0x20FF, BIDI_NSM),
    (0x2190, 0x27FF, BIDI_ON),
    (0x2900, 0x2BFF, BIDI_ON),
    (0x3000, 0x3000, BIDI_WS),
    (0x3001, 0x3004, BIDI_ON),
    (0x3008, 0x3020, BIDI_ON),
    (0x302A, 0x302D, BIDI_NSM),
    (0x3030, 0x3030, BIDI_ON),
    (0x3099, 0x309A, BIDI_NSM),
    (0x309B, 0x309C, BIDI_ON),
    (0x30A0, 0x30A0, BIDI_ON),
    (0x30FB, 0x30FB, BIDI_ON),
    (0xFB1D, 0xFB1D, BIDI_R),
    (0xFB1E, 0xFB1E, BIDI_NSM),
    (0xFB1F, 0xFB28, BIDI_R),
    (0xFB29, 0xFB29, BIDI_ES),
    (0xFB2A, 0xFB4F, BIDI_R),
    (0xFB50, 0xFD3D, BIDI_AL),
    (0xFD3E, 0xFD3F, BIDI_ON),
    (0xFD40, 0xFDCF, BIDI_AL),
    (0xFDF0, 0xFDFC, BIDI_AL),
    (0xFDFD, 0xFDFF, BIDI_ON),
    (0xFE00, 0xFE0F, BIDI_NSM),
    (0xFE20, 0xFE2F, BIDI_NSM),
    (0xFE30, 0xFE4F, BIDI_ON),
    (0xFE50, 0xFE50, BIDI_CS),
    (0xFE51, 0xFE51, BIDI_ON),
    (0xFE52, 0xFE52, BIDI_CS),
    (0xFE54, 0xFE54, BIDI_ON),
    (0xFE55, 0xFE55, BIDI_CS),
    (0xFE56, 0xFE5E, BIDI_ON),
    (0xFE5F, 0xFE5F, BIDI_ET),
    (0xFE60, 0xFE61, BIDI_ON),
    (0xFE62, 0xFE63, BIDI_ES),
    (0xFE64, 0xFE68, BIDI_ON),
    (0xFE69, 0xFE6A, BIDI_ET),
    (0xFE6B, 0xFE6B, BIDI_ON),
    (0xFE70, 0xFEFC, BIDI_AL),
    (0xFEFF, 0xFEFF, BIDI_BN),
    (0xFF01, 0xFF02, BIDI_ON),
    (0xFF03, 0xFF05, BIDI_ET),
    (0xFF06, 0xFF0A, BIDI_ON),
    (0xFF0B, 0xFF0B, BIDI_ES),
    (0xFF0C, 0xFF0C, BIDI_CS),
    (0xFF0D, 0xFF0D, BIDI_ES),
    (0xFF0E, 0xFF0F, BIDI_CS),
    (0xFF10, 0xFF19, BIDI_EN),
    (0xFF1A, 0xFF1A, BIDI_CS),
    (0xFF1B, 0xFF20, BIDI_ON),
    (0xFF3B, 0xFF40, BIDI_ON),
    (0xFF5B, 0xFF65, BIDI_ON),
    (0xFFE0, 0xFFE1, BIDI_ET),
    (0xFFE2, 0xFFE4, BIDI_ON),
    (0xFFE5, 0xFFE6, BIDI_ET),
    (0x10800, 0x10FFF, BIDI_R),
    (0x1E800, 0x1EC6F, BIDI_R),
    (0x1EC70, 0x1EEFF, BIDI_AL),
    (0x1F000, 0x1FAFF, BIDI_ON),
    (0xE0000, 0xE007F, BIDI_BN),
    (0xE0100, 0xE01EF, BIDI_NSM),
];

/// Sorted UAX #9 `Bidi_Paired_Bracket` entries `(codepoint, matching_partner_cp, is_open)` for rule N0.
pub(crate) const BIDI_PAIRED_BRACKETS: &[(u32, u32, bool)] = &[
    (0x0028, 0x0029, true),
    (0x0029, 0x0028, false),
    (0x005B, 0x005D, true),
    (0x005D, 0x005B, false),
    (0x007B, 0x007D, true),
    (0x007D, 0x007B, false),
    (0x0F3A, 0x0F3B, true),
    (0x0F3B, 0x0F3A, false),
    (0x0F3C, 0x0F3D, true),
    (0x0F3D, 0x0F3C, false),
    (0x169B, 0x169C, true),
    (0x169C, 0x169B, false),
    (0x2045, 0x2046, true),
    (0x2046, 0x2045, false),
    (0x207D, 0x207E, true),
    (0x207E, 0x207D, false),
    (0x208D, 0x208E, true),
    (0x208E, 0x208D, false),
    (0x2308, 0x2309, true),
    (0x2309, 0x2308, false),
    (0x230A, 0x230B, true),
    (0x230B, 0x230A, false),
    (0x2329, 0x232A, true),
    (0x232A, 0x2329, false),
    (0x2768, 0x2769, true),
    (0x2769, 0x2768, false),
    (0x276A, 0x276B, true),
    (0x276B, 0x276A, false),
    (0x276C, 0x276D, true),
    (0x276D, 0x276C, false),
    (0x276E, 0x276F, true),
    (0x276F, 0x276E, false),
    (0x2770, 0x2771, true),
    (0x2771, 0x2770, false),
    (0x2772, 0x2773, true),
    (0x2773, 0x2772, false),
    (0x2774, 0x2775, true),
    (0x2775, 0x2774, false),
    (0x27E6, 0x27E7, true),
    (0x27E7, 0x27E6, false),
    (0x27E8, 0x27E9, true),
    (0x27E9, 0x27E8, false),
    (0x27EA, 0x27EB, true),
    (0x27EB, 0x27EA, false),
    (0x2983, 0x2984, true),
    (0x2984, 0x2983, false),
    (0x2985, 0x2986, true),
    (0x2986, 0x2985, false),
    (0x3008, 0x3009, true),
    (0x3009, 0x3008, false),
    (0x300A, 0x300B, true),
    (0x300B, 0x300A, false),
    (0x300C, 0x300D, true),
    (0x300D, 0x300C, false),
    (0x300E, 0x300F, true),
    (0x300F, 0x300E, false),
    (0x3010, 0x3011, true),
    (0x3011, 0x3010, false),
    (0x3014, 0x3015, true),
    (0x3015, 0x3014, false),
    (0x3016, 0x3017, true),
    (0x3017, 0x3016, false),
    (0x3018, 0x3019, true),
    (0x3019, 0x3018, false),
    (0x301A, 0x301B, true),
    (0x301B, 0x301A, false),
    (0xFD3E, 0xFD3F, false),
    (0xFD3F, 0xFD3E, true),
    (0xFF08, 0xFF09, true),
    (0xFF09, 0xFF08, false),
    (0xFF3B, 0xFF3D, true),
    (0xFF3D, 0xFF3B, false),
    (0xFF5B, 0xFF5D, true),
    (0xFF5D, 0xFF5B, false),
];

/// Sorted UAX #9 L4 `Bidi_Mirrored` glyph substitution pairs `(codepoint, mirrored_codepoint)`.
pub(crate) const BIDI_MIRRORED_PAIRS: &[(u32, u32)] = &[
    (0x0028, 0x0029),
    (0x0029, 0x0028),
    (0x003C, 0x003E),
    (0x003E, 0x003C),
    (0x005B, 0x005D),
    (0x005D, 0x005B),
    (0x007B, 0x007D),
    (0x007D, 0x007B),
    (0x00AB, 0x00BB),
    (0x00BB, 0x00AB),
    (0x2039, 0x203A),
    (0x203A, 0x2039),
    (0x2045, 0x2046),
    (0x2046, 0x2045),
    (0x207D, 0x207E),
    (0x207E, 0x207D),
    (0x208D, 0x208E),
    (0x208E, 0x208D),
    (0x2264, 0x2265),
    (0x2265, 0x2264),
    (0x226A, 0x226B),
    (0x226B, 0x226A),
    (0x2282, 0x2283),
    (0x2283, 0x2282),
    (0x2286, 0x2287),
    (0x2287, 0x2286),
    (0x2308, 0x2309),
    (0x2309, 0x2308),
    (0x230A, 0x230B),
    (0x230B, 0x230A),
    (0x2329, 0x232A),
    (0x232A, 0x2329),
    (0x27E6, 0x27E7),
    (0x27E7, 0x27E6),
    (0x27E8, 0x27E9),
    (0x27E9, 0x27E8),
    (0x27EA, 0x27EB),
    (0x27EB, 0x27EA),
    (0x3008, 0x3009),
    (0x3009, 0x3008),
    (0x300A, 0x300B),
    (0x300B, 0x300A),
    (0x300C, 0x300D),
    (0x300D, 0x300C),
    (0x300E, 0x300F),
    (0x300F, 0x300E),
    (0x3010, 0x3011),
    (0x3011, 0x3010),
    (0x3014, 0x3015),
    (0x3015, 0x3014),
    (0x3016, 0x3017),
    (0x3017, 0x3016),
    (0x3018, 0x3019),
    (0x3019, 0x3018),
    (0x301A, 0x301B),
    (0x301B, 0x301A),
    (0xFD3E, 0xFD3F),
    (0xFD3F, 0xFD3E),
    (0xFF08, 0xFF09),
    (0xFF09, 0xFF08),
    (0xFF1C, 0xFF1E),
    (0xFF1E, 0xFF1C),
    (0xFF3B, 0xFF3D),
    (0xFF3D, 0xFF3B),
    (0xFF5B, 0xFF5D),
    (0xFF5D, 0xFF5B),
];
