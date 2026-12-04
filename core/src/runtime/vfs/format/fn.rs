use super::*;

/// Computes the canonical 64-bit FNV-1a hash of a normalized virtual asset path (`\` converted to `/`, leading `/` stripped).
///
/// # Arguments
///
/// - `&str` - Virtual asset path inside an `.euvpak` archive.
///
/// # Returns
///
/// - `u64` - Deterministic 64-bit FNV-1a path hash.
#[must_use]
pub fn hash_euvpak_path(path: &str) -> u64 {
    let trimmed: &str = path.trim_start_matches(['/', '\\']);
    let mut hash: u64 = EUVPAK_FNV1A_OFFSET;
    for byte in trimmed.as_bytes().iter().copied() {
        let normalized: u8 = if byte == b'\\' { b'/' } else { byte };
        hash ^= u64::from(normalized);
        hash = hash.wrapping_mul(EUVPAK_FNV1A_PRIME);
    }
    hash
}

/// Aligns `offset` upward to the next multiple of `EUVPAK_ALIGNMENT_BYTES`.
///
/// # Arguments
///
/// - `usize` - Raw byte offset.
///
/// # Returns
///
/// - `usize` - 64-byte-aligned offset greater than or equal to `offset`.
#[must_use]
pub(crate) fn align_euvpak_offset(offset: usize) -> usize {
    let mask: usize = EUVPAK_ALIGNMENT_BYTES - 1;
    (offset.saturating_add(mask)) & !mask
}

/// Decodes a raw `u8` discriminant into a typed `EuvPakEntryKind`.
///
/// # Arguments
///
/// - `u8` - Serialized entry kind discriminant byte.
///
/// # Returns
///
/// - `EuvPakEntryKind` - Matching entry kind (falls back to `RawBytes` for unknown tags).
#[must_use]
pub(crate) fn decode_euvpak_entry_kind(tag: u8) -> EuvPakEntryKind {
    match tag {
        1 => EuvPakEntryKind::MeshEuv3d,
        2 => EuvPakEntryKind::TextureMip,
        3 => EuvPakEntryKind::TextureMipTail,
        4 => EuvPakEntryKind::Audio,
        5 => EuvPakEntryKind::Font,
        6 => EuvPakEntryKind::ShaderCache,
        _ => EuvPakEntryKind::RawBytes,
    }
}
