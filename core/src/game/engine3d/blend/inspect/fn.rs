use super::*;

/// Detects outer compression magic on raw `.blend` bytes without decompressing.
///
/// # Arguments
///
/// - `&[u8]` - Raw input bytes read from a `.blend` file.
///
/// # Returns
///
/// - `BlendCompression` - Detected compression container (`None`, `Gzip`, or `Zstd`).
#[must_use]
pub fn detect_blend_compression(bytes: &[u8]) -> BlendCompression {
    if bytes.len() >= 2 && bytes[0..2] == BLEND_GZIP_MAGIC {
        BlendCompression::Gzip
    } else if bytes.len() >= 4
        && (bytes[0..4] == BLEND_ZSTD_MAGIC
            || (bytes[0] >= 0x50
                && bytes[0] <= 0x5f
                && bytes[1] == 0x2a
                && bytes[2] == 0x4d
                && bytes[3] == 0x18))
    {
        BlendCompression::Zstd
    } else {
        BlendCompression::None
    }
}

/// Parses a fixed-width ASCII unsigned decimal integer from `digits`.
///
/// # Arguments
///
/// - `&[u8]` - ASCII digit slice.
///
/// # Returns
///
/// - `Option<u16>` - Parsed decimal integer if every byte is `'0'..='9'`.
#[must_use]
pub(crate) fn parse_ascii_u16(digits: &[u8]) -> Option<u16> {
    if digits.is_empty() {
        return None;
    }
    let mut acc: u16 = 0;
    for &b in digits {
        if !b.is_ascii_digit() {
            return None;
        }
        acc = acc.checked_mul(10)?.checked_add(u16::from(b - b'0'))?;
    }
    Some(acc)
}

/// Reads an endian-aware `u16` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source buffer.
/// - `usize` - Starting byte offset.
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<u16>` - Decoded 16-bit integer if in bounds.
#[must_use]
pub(crate) fn read_endian_u16(bytes: &[u8], offset: usize, is_le: bool) -> Option<u16> {
    if offset + 2 > bytes.len() {
        return None;
    }
    let arr: [u8; 2] = [bytes[offset], bytes[offset + 1]];
    if is_le {
        Some(u16::from_le_bytes(arr))
    } else {
        Some(u16::from_be_bytes(arr))
    }
}

/// Reads an endian-aware `u32` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source buffer.
/// - `usize` - Starting byte offset.
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<u32>` - Decoded 32-bit integer if in bounds.
#[must_use]
pub(crate) fn read_endian_u32(bytes: &[u8], offset: usize, is_le: bool) -> Option<u32> {
    if offset + 4 > bytes.len() {
        return None;
    }
    let arr: [u8; 4] = [
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ];
    if is_le {
        Some(u32::from_le_bytes(arr))
    } else {
        Some(u32::from_be_bytes(arr))
    }
}

/// Reads an endian-aware `i64` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source buffer.
/// - `usize` - Starting byte offset.
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<i64>` - Decoded signed 64-bit integer if in bounds.
#[must_use]
pub(crate) fn read_endian_i64(bytes: &[u8], offset: usize, is_le: bool) -> Option<i64> {
    if offset + 8 > bytes.len() {
        return None;
    }
    let arr: [u8; 8] = [
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
        bytes[offset + 4],
        bytes[offset + 5],
        bytes[offset + 6],
        bytes[offset + 7],
    ];
    if is_le {
        Some(i64::from_le_bytes(arr))
    } else {
        Some(i64::from_be_bytes(arr))
    }
}

/// Rounds `offset` upward to the next 4-byte boundary.
///
/// # Arguments
///
/// - `usize` - Input offset.
///
/// # Returns
///
/// - `usize` - 4-byte-aligned offset.
#[must_use]
pub(crate) fn align_up_4(offset: usize) -> usize {
    (offset + 3) & !3
}

/// Classifies a 4-byte Blender `BHead::code` into a semantic `BlendBlockKind`.
///
/// # Arguments
///
/// - `[u8; 4]` - Raw 4-byte block code.
///
/// # Returns
///
/// - `BlendBlockKind` - Classified Blender block kind.
#[must_use]
pub(crate) fn classify_blend_code(code: [u8; 4]) -> BlendBlockKind {
    if code == BLEND_CODE_DNA1 {
        return BlendBlockKind::DnaSchema;
    }
    if code == BLEND_CODE_ENDB {
        return BlendBlockKind::EndOfFile;
    }
    match [code[0], code[1]] {
        [b'S', b'C'] if code[2] == 0 => BlendBlockKind::Scene,
        [b'G', b'R'] if code[2] == 0 => BlendBlockKind::Collection,
        [b'O', b'B'] if code[2] == 0 => BlendBlockKind::Object,
        [b'M', b'E'] if code[2] == 0 => BlendBlockKind::Mesh,
        [b'M', b'A'] if code[2] == 0 => BlendBlockKind::Material,
        [b'C', b'A'] if code[2] == 0 => BlendBlockKind::Camera,
        [b'L', b'A'] if code[2] == 0 => BlendBlockKind::Light,
        [b'A', b'R'] if code[2] == 0 => BlendBlockKind::Armature,
        [b'A', b'C'] if code[2] == 0 => BlendBlockKind::Action,
        [b'K', b'E'] if code[2] == 0 => BlendBlockKind::ShapeKey,
        [b'W', b'O'] if code[2] == 0 => BlendBlockKind::World,
        [b'L', b'S'] if code[2] == 0 => BlendBlockKind::FreestyleLineStyle,
        [b'C', b'U'] if code[2] == 0 => BlendBlockKind::Curve,
        [b'P', b'A'] if code[2] == 0 => BlendBlockKind::ParticleSettings,
        [b'I', b'M'] if code[2] == 0 => BlendBlockKind::Image,
        [b'N', b'T'] if code[2] == 0 => BlendBlockKind::NodeTree,
        _ => BlendBlockKind::Other,
    }
}

/// Parses a Blender 2.x-4.x (12-byte) or Blender 5.0+ (17-byte large) `.blend` header.
///
/// # Arguments
///
/// - `&[u8]` - Uncompressed `.blend` byte buffer starting with `BLENDER`.
///
/// # Returns
///
/// - `Result<BlendHeader, String>` - Parsed header metadata or format error.
pub fn parse_blend_header(bytes: &[u8]) -> Result<BlendHeader, String> {
    if bytes.len() < BLEND_CLASSIC_HEADER_BYTES {
        return Err(ERR_BLEND_TOO_SHORT.to_string());
    }
    if &bytes[0..7] != BLEND_MAGIC {
        return Err(ERR_BLEND_BAD_MAGIC.to_string());
    }
    if bytes[7].is_ascii_digit() {
        if bytes.len() < BLEND_LARGE_HEADER_BYTES {
            return Err(ERR_BLEND_TOO_SHORT.to_string());
        }
        let header_size: usize = usize::from(
            parse_ascii_u16(&bytes[7..9]).ok_or_else(|| ERR_BLEND_MALFORMED_HEADER.to_string())?,
        );
        if header_size < BLEND_LARGE_HEADER_BYTES || header_size > bytes.len() {
            return Err(ERR_BLEND_MALFORMED_HEADER.to_string());
        }
        let pointer_size_bytes: u8 = match bytes[9] {
            b'-' => 8,
            b'_' => 4,
            _ => return Err(ERR_BLEND_MALFORMED_HEADER.to_string()),
        };
        let format_version: u16 = parse_ascii_u16(&bytes[10..12])
            .ok_or_else(|| ERR_BLEND_MALFORMED_HEADER.to_string())?;
        let is_little_endian: bool = match bytes[12] {
            b'v' => true,
            b'V' => false,
            _ => return Err(ERR_BLEND_MALFORMED_HEADER.to_string()),
        };
        let version_num: u16 = parse_ascii_u16(&bytes[13..17])
            .ok_or_else(|| ERR_BLEND_MALFORMED_HEADER.to_string())?;
        let version_major: u16 = version_num / 100;
        let version_minor: u16 = version_num % 100;
        Ok(BlendHeader {
            version_major,
            version_minor,
            pointer_size_bytes,
            is_little_endian,
            is_large_header_v5: true,
            header_size_bytes: header_size,
            format_version,
        })
    } else {
        let pointer_size_bytes: u8 = match bytes[7] {
            b'-' => 8,
            b'_' => 4,
            _ => return Err(ERR_BLEND_MALFORMED_HEADER.to_string()),
        };
        let is_little_endian: bool = match bytes[8] {
            b'v' => true,
            b'V' => false,
            _ => return Err(ERR_BLEND_MALFORMED_HEADER.to_string()),
        };
        let version_num: u16 =
            parse_ascii_u16(&bytes[9..12]).ok_or_else(|| ERR_BLEND_MALFORMED_HEADER.to_string())?;
        let version_major: u16 = version_num / 100;
        let version_minor: u16 = version_num % 100;
        Ok(BlendHeader {
            version_major,
            version_minor,
            pointer_size_bytes,
            is_little_endian,
            is_large_header_v5: false,
            header_size_bytes: BLEND_CLASSIC_HEADER_BYTES,
            format_version: 0,
        })
    }
}

/// Computes the byte footprint of an SDNA C field declaration given its base type size and pointer size.
///
/// # Arguments
///
/// - `&str` - SDNA field name string (e.g., `*next`, `name[66]`, `mat[4][4]`).
/// - `usize` - Base C type byte length from `TLEN`.
/// - `usize` - Pointer width in bytes (`4` or `8`).
///
/// # Returns
///
/// - `usize` - Total field size in bytes.
#[must_use]
pub(crate) fn sdna_field_byte_size(
    field_name: &str,
    base_type_size: usize,
    ptr_size: usize,
) -> usize {
    let elem_size: usize = if field_name.starts_with('*') || field_name.starts_with("(*") {
        ptr_size
    } else {
        base_type_size
    };
    let mut array_mult: usize = 1;
    let bytes: &[u8] = field_name.as_bytes();
    let mut idx: usize = 0;
    while idx < bytes.len() {
        if bytes[idx] == b'[' {
            let start: usize = idx + 1;
            let mut end: usize = start;
            while end < bytes.len() && bytes[end] != b']' {
                end += 1;
            }
            if end > start
                && let Some(dim) = parse_ascii_u16(&bytes[start..end])
            {
                array_mult = array_mult.saturating_mul(usize::from(dim));
            }
            idx = end + 1;
        } else {
            idx += 1;
        }
    }
    elem_size.saturating_mul(array_mult)
}

/// Parses a `DNA1` SDNA schema block (`SDNA`/`NAME`/`TYPE`/`TLEN`/`STRC`) and resolves `ID.name` layout.
///
/// # Arguments
///
/// - `&[u8]` - Raw `DNA1` payload bytes.
/// - `bool` - `true` for little-endian, `false` for big-endian.
/// - `usize` - Pointer width in bytes (`4` or `8`).
///
/// # Returns
///
/// - `Option<BlendDnaSchemaSummary>` - Parsed SDNA table summary or `None` if malformed.
#[must_use]
pub fn parse_blend_dna1(
    payload: &[u8],
    is_le: bool,
    ptr_size: usize,
) -> Option<BlendDnaSchemaSummary> {
    if payload.len() < 12 || payload[0..4] != BLEND_SDNA_MAGIC || payload[4..8] != BLEND_SDNA_NAME {
        return None;
    }
    let name_count: usize = read_endian_u32(payload, 8, is_le)? as usize;
    let mut cursor: usize = 12;
    let mut names: Vec<&str> = Vec::with_capacity(name_count.min(65_536));
    for _ in 0..name_count {
        let start: usize = cursor;
        while cursor < payload.len() && payload[cursor] != 0 {
            cursor += 1;
        }
        if cursor >= payload.len() {
            return None;
        }
        names.push(from_utf8(&payload[start..cursor]).unwrap_or(""));
        cursor += 1;
    }
    cursor = align_up_4(cursor);
    if cursor + 8 > payload.len() || payload[cursor..cursor + 4] != BLEND_SDNA_TYPE {
        return None;
    }
    let type_count: usize = read_endian_u32(payload, cursor + 4, is_le)? as usize;
    cursor += 8;
    let mut types: Vec<&str> = Vec::with_capacity(type_count.min(65_536));
    for _ in 0..type_count {
        let start: usize = cursor;
        while cursor < payload.len() && payload[cursor] != 0 {
            cursor += 1;
        }
        if cursor >= payload.len() {
            return None;
        }
        types.push(from_utf8(&payload[start..cursor]).unwrap_or(""));
        cursor += 1;
    }
    cursor = align_up_4(cursor);
    if cursor + 4 > payload.len() || payload[cursor..cursor + 4] != BLEND_SDNA_TLEN {
        return None;
    }
    cursor += 4;
    let mut tlens: Vec<u16> = Vec::with_capacity(type_count.min(65_536));
    for _ in 0..type_count {
        tlens.push(read_endian_u16(payload, cursor, is_le)?);
        cursor += 2;
    }
    cursor = align_up_4(cursor);
    if cursor + 8 > payload.len() || payload[cursor..cursor + 4] != BLEND_SDNA_STRC {
        return None;
    }
    let struct_count: usize = read_endian_u32(payload, cursor + 4, is_le)? as usize;
    cursor += 8;
    let mut id_name_offset: Option<usize> = None;
    let mut id_name_max_len: Option<usize> = None;
    for _ in 0..struct_count {
        let struct_type_idx: usize = usize::from(read_endian_u16(payload, cursor, is_le)?);
        let field_count: usize = usize::from(read_endian_u16(payload, cursor + 2, is_le)?);
        cursor += 4;
        let is_id_struct: bool = types.get(struct_type_idx).copied() == Some("ID");
        let mut field_offset: usize = 0;
        for _ in 0..field_count {
            let f_type_idx: usize = usize::from(read_endian_u16(payload, cursor, is_le)?);
            let f_name_idx: usize = usize::from(read_endian_u16(payload, cursor + 2, is_le)?);
            cursor += 4;
            if is_id_struct && id_name_offset.is_none() {
                let f_name: &str = names.get(f_name_idx).copied().unwrap_or("");
                let base_size: usize = usize::from(tlens.get(f_type_idx).copied().unwrap_or(0));
                let f_size: usize = sdna_field_byte_size(f_name, base_size, ptr_size);
                if f_name.starts_with(BLEND_SDNA_FIELD_NAME_PREFIX) {
                    id_name_offset = Some(field_offset);
                    id_name_max_len = Some(f_size.max(2));
                }
                field_offset = field_offset.saturating_add(f_size);
            }
        }
    }
    Some(BlendDnaSchemaSummary {
        name_count,
        type_count,
        struct_count,
        id_name_offset,
        id_name_max_len,
    })
}

/// Extracts a clean UTF-8 Blender ID name from an ID block payload, stripping the 2-byte Blender type prefix (`OB`, `ME`, `MA`, etc.).
///
/// # Arguments
///
/// - `&[u8]` - Block payload slice.
/// - `[u8; 4]` - Owning block 4-byte code.
/// - `usize` - Byte offset of `ID.name` inside the payload.
/// - `usize` - Maximum byte length of `ID.name`.
///
/// # Returns
///
/// - `Option<String>` - Extracted non-empty Blender ID name.
#[must_use]
pub(crate) fn extract_blend_id_name(
    payload: &[u8],
    code: [u8; 4],
    name_offset: usize,
    max_len: usize,
) -> Option<String> {
    if name_offset >= payload.len() {
        return None;
    }
    let slice_end: usize = (name_offset + max_len).min(payload.len());
    let raw: &[u8] = &payload[name_offset..slice_end];
    let nul_pos: usize = raw.iter().position(|b: &u8| *b == 0).unwrap_or(raw.len());
    let valid: &[u8] = &raw[..nul_pos];
    if valid.is_empty() {
        return None;
    }
    let stripped: &[u8] = if valid.len() >= 2 && valid[0] == code[0] && valid[1] == code[1] {
        &valid[2..]
    } else {
        valid
    };
    let text: &str = from_utf8(stripped).ok()?.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

/// Inspects raw (uncompressed or gzip-compressed) `.blend` 4.x/5.x bytes without invoking an external Blender binary.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.blend` file bytes.
///
/// # Returns
///
/// - `Result<BlendInspectionReport, String>` - Complete `.blend` version, SDNA, and ID block inventory report.
pub fn inspect_blend_bytes(bytes: &[u8]) -> Result<BlendInspectionReport, String> {
    BlendInspector::inspect_bytes(bytes)
}
