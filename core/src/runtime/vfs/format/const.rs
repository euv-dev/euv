/// 8-byte binary magic signature identifying `.euvpak` virtual filesystem archives.
pub const EUVPAK_MAGIC: [u8; 8] = *b"EUVPAK01";

/// Current `.euvpak` container format version.
pub const EUVPAK_FORMAT_VERSION: u32 = 1;

/// Mandatory 64-byte payload alignment for `.euvpak` entries.
pub const EUVPAK_ALIGNMENT_BYTES: usize = 64;

/// Fixed byte length of the `.euvpak` container header.
pub(crate) const EUVPAK_HEADER_BYTES: usize = 32;

/// Fixed byte length of one `.euvpak` TOC entry record.
pub(crate) const EUVPAK_TOC_ENTRY_BYTES: usize = 40;

/// FNV-1a 64-bit hash offset basis used for normalized virtual paths.
pub(crate) const EUVPAK_FNV1A_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a 64-bit hash prime multiplier used for normalized virtual paths.
pub(crate) const EUVPAK_FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Error returned when an `.euvpak` buffer is too short, misaligned, or has invalid magic.
pub(crate) const ERR_EUVPAK_INVALID_ARCHIVE: &str = "euvpak: invalid or truncated archive";
