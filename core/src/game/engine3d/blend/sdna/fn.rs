use super::*;

/// Parses a raw SDNA C declarator into `(clean_name, pointer_depth, total_elements)`.
///
/// # Arguments
///
/// - `&str` - Raw SDNA declarator string (e.g., `"*next"`, `"**mat"`, `"obmat[4][4]"`, `"(*func)()"`).
///
/// # Returns
///
/// - `(String, u8, usize)` - Clean field name, pointer indirection depth, and total array element count.
#[must_use]
pub(crate) fn parse_sdna_declarator(raw_name: &str) -> (String, u8, usize) {
    let mut ptr_depth: u8 = 0;
    let mut rest: &str = raw_name.trim();
    if let Some(after_open) = rest.strip_prefix("(*") {
        ptr_depth = 1;
        let name_end: usize = after_open.find(')').unwrap_or(after_open.len());
        let clean: String = after_open[..name_end].trim_start_matches('*').to_string();
        return (clean, ptr_depth, 1);
    }
    while let Some(next) = rest.strip_prefix('*') {
        ptr_depth = ptr_depth.saturating_add(1);
        rest = next;
    }
    let bracket_pos: usize = rest.find('[').unwrap_or(rest.len());
    let clean: String = rest[..bracket_pos].to_string();
    let mut total_elements: usize = 1;
    let bytes: &[u8] = rest.as_bytes();
    let mut idx: usize = bracket_pos;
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
                total_elements = total_elements.saturating_mul(usize::from(dim).max(1));
            }
            idx = end.saturating_add(1);
        } else {
            idx += 1;
        }
    }
    (clean, ptr_depth, total_elements)
}

/// Reads an endian-aware `i16` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<i16>` - Decoded signed 16-bit integer if in bounds.
#[must_use]
pub(crate) fn sdna_read_i16(bytes: &[u8], offset: usize, is_le: bool) -> Option<i16> {
    read_endian_u16(bytes, offset, is_le).map(|v: u16| v as i16)
}

/// Reads an endian-aware `i32` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<i32>` - Decoded signed 32-bit integer if in bounds.
#[must_use]
pub(crate) fn sdna_read_i32(bytes: &[u8], offset: usize, is_le: bool) -> Option<i32> {
    read_endian_u32(bytes, offset, is_le).map(|v: u32| v as i32)
}

/// Reads an endian-aware `u64` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<u64>` - Decoded unsigned 64-bit integer if in bounds.
#[must_use]
pub(crate) fn sdna_read_u64(bytes: &[u8], offset: usize, is_le: bool) -> Option<u64> {
    read_endian_i64(bytes, offset, is_le).map(|v: i64| v as u64)
}

/// Reads an endian-aware `f32` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<f32>` - Decoded 32-bit float if in bounds.
#[must_use]
pub(crate) fn sdna_read_f32(bytes: &[u8], offset: usize, is_le: bool) -> Option<f32> {
    read_endian_u32(bytes, offset, is_le).map(f32::from_bits)
}

/// Reads an endian-aware `f64` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<f64>` - Decoded 64-bit float if in bounds.
#[must_use]
pub(crate) fn sdna_read_f64(bytes: &[u8], offset: usize, is_le: bool) -> Option<f64> {
    sdna_read_u64(bytes, offset, is_le).map(f64::from_bits)
}

/// Reads a 32-bit or 64-bit pointer address from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
/// - `u8` - Pointer width in bytes (`4` or `8`).
/// - `bool` - `true` for little-endian, `false` for big-endian.
///
/// # Returns
///
/// - `Option<u64>` - Decoded pointer address if in bounds.
#[must_use]
pub(crate) fn sdna_read_ptr(bytes: &[u8], offset: usize, ptr_size: u8, is_le: bool) -> Option<u64> {
    if ptr_size == 8 {
        sdna_read_u64(bytes, offset, is_le)
    } else {
        read_endian_u32(bytes, offset, is_le).map(u64::from)
    }
}

/// Extracts a NUL-terminated UTF-8 string slice from `raw`.
///
/// # Arguments
///
/// - `&[u8]` - Raw fixed-size C character array bytes.
///
/// # Returns
///
/// - `String` - Decoded string up to the first NUL byte.
#[must_use]
pub(crate) fn sdna_extract_cstr(raw: &[u8]) -> String {
    let nul_pos: usize = raw
        .iter()
        .position(|byte_val: &u8| *byte_val == 0)
        .unwrap_or(raw.len());
    String::from_utf8_lossy(&raw[..nul_pos]).into_owned()
}
