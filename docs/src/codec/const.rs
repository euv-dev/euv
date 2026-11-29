/// Four-byte magic prefix identifying an `euv-docs` compressed payload stream.
pub const CODEC_MAGIC: [u8; 4] = *b"EUVZ";
/// Current compressed payload stream format version.
pub const CODEC_VERSION: u8 = 1;
/// Largest back-reference distance supported by the sliding window (1 MiB).
pub const CODEC_WINDOW_SIZE: usize = 1 << 20;

pub(crate) const CODEC_MIN_MATCH: usize = 3;
pub(crate) const CODEC_MAX_MATCH: usize = 258;
pub(crate) const CODEC_HASH_BITS: u32 = 16;
pub(crate) const CODEC_MAX_CHAIN: usize = 128;
pub(crate) const CODEC_NICE_MATCH: usize = 160;
pub(crate) const CODEC_LAZY_LIMIT: usize = 32;
pub(crate) const CODEC_BLOCK_TOKENS: usize = 1 << 16;
pub(crate) const CODEC_END_OF_BLOCK: usize = 256;
pub(crate) const CODEC_LENGTH_SYMBOL_BASE: usize = 257;
pub(crate) const CODEC_LENGTH_CODES: usize = 28;
pub(crate) const CODEC_LITLEN_SYMBOLS: usize = CODEC_LENGTH_SYMBOL_BASE + CODEC_LENGTH_CODES;
pub(crate) const CODEC_DIST_SYMBOLS: usize = 40;
pub(crate) const CODEC_MAX_CODE_BITS: u32 = 15;
pub(crate) const CODEC_CODE_LEN_FIELD_BITS: u32 = 4;
pub(crate) const CODEC_TABLE_SIZE: usize = 1 << CODEC_MAX_CODE_BITS;
pub(crate) const CODEC_TABLE_LEN_BITS: u32 = 4;
pub(crate) const CODEC_TABLE_LEN_MASK: u32 = (1 << CODEC_TABLE_LEN_BITS) - 1;
pub(crate) const CODEC_MATCH_FLAG: u32 = 1 << 31;
pub(crate) const CODEC_MATCH_LEN_SHIFT: u32 = 20;
pub(crate) const CODEC_MATCH_DIST_MASK: u32 = (1 << CODEC_MATCH_LEN_SHIFT) - 1;
pub(crate) const CODEC_MATCH_LEN_MASK: u32 = 0xFF;
pub(crate) const CODEC_HASH_EMPTY: u32 = u32::MAX;
pub(crate) const CODEC_HASH_MULTIPLIER: u32 = 2_654_435_761;
pub(crate) const CODEC_REFILL_THRESHOLD: u32 = 56;
pub(crate) const CODEC_VARINT_PAYLOAD_MASK: u8 = 0x7F;
pub(crate) const CODEC_VARINT_CONTINUE: u8 = 0x80;
pub(crate) const CODEC_VARINT_MAX_SHIFT: u32 = 63;
pub(crate) const CODEC_CAPACITY_HINT_LIMIT: usize = 1 << 26;
pub(crate) const CODEC_LEN_BASE: [u16; CODEC_LENGTH_CODES] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227,
];
pub(crate) const CODEC_LEN_EXTRA: [u8; CODEC_LENGTH_CODES] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5,
];
pub(crate) const CODEC_DIST_BASE: [u32; CODEC_DIST_SYMBOLS] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1_025, 1_537,
    2_049, 3_073, 4_097, 6_145, 8_193, 12_289, 16_385, 24_577, 32_769, 49_153, 65_537, 98_305,
    131_073, 196_609, 262_145, 393_217, 524_289, 786_433,
];
pub(crate) const CODEC_DIST_EXTRA: [u8; CODEC_DIST_SYMBOLS] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13, 14, 14, 15, 15, 16, 16, 17, 17, 18, 18,
];
pub(crate) const CODEC_ERR_BAD_MAGIC: &str = "compressed payload is missing the EUVZ magic prefix";
pub(crate) const CODEC_ERR_VERSION: &str = "unsupported compressed payload version";
pub(crate) const CODEC_ERR_TRUNCATED: &str = "compressed payload is truncated";
pub(crate) const CODEC_ERR_CODE_LENGTHS: &str =
    "compressed payload carries invalid Huffman code lengths";
pub(crate) const CODEC_ERR_SYMBOL: &str = "compressed payload carries an undecodable symbol";
pub(crate) const CODEC_ERR_DISTANCE: &str =
    "compressed payload references data before the stream start";
pub(crate) const CODEC_ERR_LENGTH: &str = "decompressed size does not match the declared length";
pub(crate) const CODEC_ERR_PAGE_COUNT: &str =
    "packed page payload count does not match the page index";
pub(crate) const CODEC_ERR_PAYLOAD: &str = "invalid site bundle payload";
