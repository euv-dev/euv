use super::*;

/// Parsed table-of-contents metadata for a single `.euvpak` archive entry.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct EuvPakEntryMeta {
    /// 64-bit FNV-1a normalized virtual path hash.
    #[get(type(copy))]
    pub(crate) path_hash: u64,
    /// 64-byte-aligned byte offset of the payload inside the archive.
    #[get(type(copy))]
    pub(crate) offset: u64,
    /// Stored payload byte length inside the archive.
    #[get(type(copy))]
    pub(crate) compressed_size: u64,
    /// Original uncompressed payload byte length.
    #[get(type(copy))]
    pub(crate) uncompressed_size: u64,
    /// Semantic asset category.
    #[get(type(copy))]
    pub(crate) kind: EuvPakEntryKind,
    /// True when the stored payload bytes are compressed.
    #[get(type(copy))]
    pub(crate) is_compressed: bool,
}

/// Zero-copy borrowed view of one entry stored inside a mounted `EuvPakArchive`.
#[derive(Clone, Copy, Data, Debug, Eq, PartialEq)]
pub struct EuvPakSlice<'a> {
    /// 64-bit FNV-1a normalized virtual path hash.
    #[get(type(copy))]
    pub(crate) path_hash: u64,
    /// Semantic entry payload category.
    #[get(type(copy))]
    pub(crate) kind: EuvPakEntryKind,
    /// Uncompressed logical byte length of this entry.
    #[get(type(copy))]
    pub(crate) uncompressed_size: u64,
    /// True when `bytes` holds compressed data requiring decompression.
    #[get(type(copy))]
    pub(crate) is_compressed: bool,
    /// Zero-copy borrowed byte slice inside the archive backing mapping.
    #[get(type(copy))]
    pub(crate) bytes: &'a [u8],
}

/// Builder serializing virtual assets and contiguous mip-tail superblocks into a 64-byte-aligned `.euvpak` archive.
#[derive(Clone, Debug, Default)]
pub struct EuvPakWriter {
    /// Pending general archive entries `(path_hash, kind, payload)`.
    pub(crate) entries: Vec<(u64, EuvPakEntryKind, Vec<u8>)>,
    /// Pending contiguous mip-tail superblock entries `(path_hash, payload)`.
    pub(crate) mip_tails: Vec<(u64, Vec<u8>)>,
}

/// Mounted zero-copy `.euvpak` virtual filesystem archive supporting O(1) path-hash lookups.
#[derive(Clone, Debug)]
pub struct EuvPakArchive {
    /// Read-only backing OS memory map or in-memory byte buffer.
    pub(crate) mapping: EuvPakMapping,
    /// O(1) lookup index mapping FNV-1a 64-bit path hashes to archive offsets.
    pub(crate) entries: HashMap<u64, EuvPakEntryMeta>,
    /// Contiguous byte range `(start, length)` of the mip-tail superblock inside `mapping`.
    pub(crate) mip_tail_range: (usize, usize),
}
