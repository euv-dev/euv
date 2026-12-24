use super::*;

/// Computes a deterministic 64-bit FNV-1a checksum over raw `.wasm` binary bytes.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.wasm` binary slice.
///
/// # Returns
///
/// - `u64` - Deterministic non-zero digest.
#[must_use]
#[inline]
pub(crate) fn compute_wasm_checksum(bytes: &[u8]) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0100_0000_01b3;
    let mut hash: u64 = FNV_OFFSET;
    let mut slice: &[u8] = bytes;
    while let Some((chunk, rest)) = slice.split_first_chunk::<8>() {
        hash = (hash ^ (chunk[0] as u64)).wrapping_mul(FNV_PRIME);
        hash = (hash ^ (chunk[1] as u64)).wrapping_mul(FNV_PRIME);
        hash = (hash ^ (chunk[2] as u64)).wrapping_mul(FNV_PRIME);
        hash = (hash ^ (chunk[3] as u64)).wrapping_mul(FNV_PRIME);
        hash = (hash ^ (chunk[4] as u64)).wrapping_mul(FNV_PRIME);
        hash = (hash ^ (chunk[5] as u64)).wrapping_mul(FNV_PRIME);
        hash = (hash ^ (chunk[6] as u64)).wrapping_mul(FNV_PRIME);
        hash = (hash ^ (chunk[7] as u64)).wrapping_mul(FNV_PRIME);
        slice = rest;
    }
    for byte in slice.iter().copied() {
        hash = (hash ^ (byte as u64)).wrapping_mul(FNV_PRIME);
    }
    hash.max(1)
}

/// Computes a deterministic keyed integrity signature tag for a `.wasm` binary and release version.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.wasm` binary bytes.
/// - `u64` - Release version number.
/// - `&str` - Shared verification key or signing secret.
///
/// # Returns
///
/// - `String` - Formatted signature tag (`"euv-sig-v1:<hex>"`).
#[must_use]
pub(crate) fn compute_wasm_signature(bytes: &[u8], version: u64, signing_key: &str) -> String {
    const FNV_PRIME: u64 = 0x0100_0000_01b3;
    const SIG_MIX: u64 = 0x517c_c1b7_2722_0a95;
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325 ^ version.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut h2: u64 = 0x8422_2325_cbf2_9ce4 ^ (bytes.len() as u64);
    for byte in signing_key.as_bytes().iter().copied() {
        let blue_val: u64 = byte as u64;
        h1 = (h1 ^ blue_val).wrapping_mul(FNV_PRIME);
        h2 = h2.rotate_left(7) ^ blue_val;
    }
    let mut slice: &[u8] = bytes;
    while let Some((chunk, rest)) = slice.split_first_chunk::<4>() {
        let b0: u64 = chunk[0] as u64;
        h1 = (h1 ^ b0).wrapping_mul(FNV_PRIME);
        h2 = (h2 ^ b0.wrapping_mul(SIG_MIX)).rotate_left(13);
        let b1: u64 = chunk[1] as u64;
        h1 = (h1 ^ b1).wrapping_mul(FNV_PRIME);
        h2 = (h2 ^ b1.wrapping_mul(SIG_MIX)).rotate_left(13);
        let b2: u64 = chunk[2] as u64;
        h1 = (h1 ^ b2).wrapping_mul(FNV_PRIME);
        h2 = (h2 ^ b2.wrapping_mul(SIG_MIX)).rotate_left(13);
        let b3: u64 = chunk[3] as u64;
        h1 = (h1 ^ b3).wrapping_mul(FNV_PRIME);
        h2 = (h2 ^ b3.wrapping_mul(SIG_MIX)).rotate_left(13);
        slice = rest;
    }
    for byte in slice.iter().copied() {
        let byte_val: u64 = byte as u64;
        h1 = (h1 ^ byte_val).wrapping_mul(FNV_PRIME);
        h2 = (h2 ^ byte_val.wrapping_mul(SIG_MIX)).rotate_left(13);
    }
    format!("{WASM_SIGNATURE_PREFIX}{h1:016x}{h2:016x}")
}

/// Encodes an unsigned 32-bit integer as LEB128 into `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination byte vector.
/// - `u32` - Unsigned integer to encode.
pub(crate) fn write_uleb128(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte: u8 = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Encodes a signed 32-bit integer as SLEB128 into `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination byte vector.
/// - `i32` - Signed integer to encode.
pub(crate) fn write_sleb128(out: &mut Vec<u8>, mut value: i32) {
    loop {
        let byte: u8 = (value & 0x7F) as u8;
        value >>= 7;
        let done: bool = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

/// Decodes an unsigned 32-bit LEB128 integer starting at `*cursor` in `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source WASM byte slice.
/// - `&mut usize` - Read cursor advanced past the encoded integer.
///
/// # Returns
///
/// - `Result<u32, WasmDynamicError>` - Decoded integer or `InvalidWasmBinary`.
pub(crate) fn read_uleb128(bytes: &[u8], cursor: &mut usize) -> Result<u32, WasmDynamicError> {
    let mut result: u32 = 0;
    let mut shift: u32 = 0;
    loop {
        let byte: u8 = *bytes.get(*cursor).ok_or_else(|| {
            WasmDynamicError::InvalidWasmBinary("unexpected EOF in uleb128".to_string())
        })?;
        *cursor += 1;
        if shift >= 35 {
            return Err(WasmDynamicError::InvalidWasmBinary(
                "uleb128 integer overflow".to_string(),
            ));
        }
        result |= ((byte & 0x7F) as u32).wrapping_shl(shift);
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
    }
}

/// Decodes a signed 32-bit SLEB128 integer starting at `*cursor` in `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source WASM byte slice.
/// - `&mut usize` - Read cursor advanced past the encoded integer.
///
/// # Returns
///
/// - `Result<i32, WasmDynamicError>` - Decoded signed integer or `InvalidWasmBinary`.
pub(crate) fn read_sleb128(bytes: &[u8], cursor: &mut usize) -> Result<i32, WasmDynamicError> {
    let mut result: i32 = 0;
    let mut shift: u32 = 0;
    loop {
        let byte: u8 = *bytes.get(*cursor).ok_or_else(|| {
            WasmDynamicError::InvalidWasmBinary("unexpected EOF in sleb128".to_string())
        })?;
        *cursor += 1;
        if shift >= 35 {
            return Err(WasmDynamicError::InvalidWasmBinary(
                "sleb128 integer overflow".to_string(),
            ));
        }
        result |= ((byte & 0x7F) as i32).wrapping_shl(shift);
        shift += 7;
        if (byte & 0x80) == 0 {
            if shift < 32 && (byte & 0x40) != 0 {
                result |= !0_i32 << shift;
            }
            return Ok(result);
        }
    }
}

/// Reads a length-prefixed UTF-8 WebAssembly name string from `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source WASM byte slice.
/// - `&mut usize` - Read cursor advanced past the string.
///
/// # Returns
///
/// - `Result<String, WasmDynamicError>` - Decoded UTF-8 identifier or `InvalidWasmBinary`.
fn read_wasm_name(bytes: &[u8], cursor: &mut usize) -> Result<String, WasmDynamicError> {
    let len: usize = read_uleb128(bytes, cursor)? as usize;
    let end: usize = cursor.saturating_add(len);
    let slice: &[u8] = bytes
        .get(*cursor..end)
        .ok_or_else(|| WasmDynamicError::InvalidWasmBinary("truncated wasm name".to_string()))?;
    *cursor = end;
    from_utf8(slice)
        .map(str::to_string)
        .map_err(|_| WasmDynamicError::InvalidWasmBinary("non-UTF8 wasm name".to_string()))
}

/// Parses and validates a standard WebAssembly binary (`.wasm`) into a `WasmParsedModule`.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.wasm` binary bytes.
/// - `&WasmSandboxConfig` - Sandbox memory and binary limits enforced during validation.
///
/// # Returns
///
/// - `Result<WasmParsedModule, WasmDynamicError>` - Validated executable module or typed error.
pub(crate) fn parse_wasm_binary(
    bytes: &[u8],
    config: &WasmSandboxConfig,
) -> Result<WasmParsedModule, WasmDynamicError> {
    if bytes.len() > config.get_max_binary_bytes() {
        return Err(WasmDynamicError::BinaryTooLarge {
            actual: bytes.len(),
            limit: config.get_max_binary_bytes(),
        });
    }
    if bytes.len() < 8 || &bytes[0..4] != WASM_BINARY_MAGIC || &bytes[4..8] != WASM_BINARY_VERSION {
        return Err(WasmDynamicError::InvalidWasmBinary(
            "missing \\0asm v1 header".to_string(),
        ));
    }
    let mut module: WasmParsedModule = WasmParsedModule::default();
    let mut func_type_indices: Vec<u32> = Vec::new();
    let mut cursor: usize = 8;
    while cursor < bytes.len() {
        let sec_id: u8 = bytes[cursor];
        cursor += 1;
        let sec_len: usize = read_uleb128(bytes, &mut cursor)? as usize;
        let sec_end: usize = cursor.saturating_add(sec_len);
        if sec_end > bytes.len() {
            return Err(WasmDynamicError::InvalidWasmBinary(
                "truncated section payload".to_string(),
            ));
        }
        let sec_slice: &[u8] = &bytes[cursor..sec_end];
        cursor = sec_end;
        let mut scale_factor: usize = 0;
        match sec_id {
            WASM_SEC_CUSTOM => {
                let sec_name: String = read_wasm_name(sec_slice, &mut scale_factor)?;
                let payload: Vec<u8> = sec_slice[scale_factor..].to_vec();
                let _: Option<Vec<u8>> = module.get_mut_custom_sections().insert(sec_name, payload);
            }
            WASM_SEC_TYPE => {
                let count: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                for _ in 0..count {
                    let tag: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary("truncated type entry".to_string())
                    })?;
                    scale_factor += 1;
                    if tag != WASM_FUNCTYPE_TAG {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "unsupported wasm type tag".to_string(),
                        ));
                    }
                    let params: usize = read_uleb128(sec_slice, &mut scale_factor)? as usize;
                    scale_factor = scale_factor.saturating_add(params);
                    let results: usize = read_uleb128(sec_slice, &mut scale_factor)? as usize;
                    scale_factor = scale_factor.saturating_add(results);
                    if scale_factor > sec_slice.len() {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "truncated type signature".to_string(),
                        ));
                    }
                    module
                        .get_mut_types()
                        .push(WasmFuncSignature::new(params, results));
                }
            }
            WASM_SEC_IMPORT => {
                let count: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                for _ in 0..count {
                    let mod_name: String = read_wasm_name(sec_slice, &mut scale_factor)?;
                    let field_name: String = read_wasm_name(sec_slice, &mut scale_factor)?;
                    let kind: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary("truncated import kind".to_string())
                    })?;
                    scale_factor += 1;
                    if kind == 0x00 {
                        let type_idx: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                        module
                            .get_mut_imports()
                            .push(WasmImportEntry::new(mod_name, field_name, type_idx));
                    } else {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "unsupported non-function import kind".to_string(),
                        ));
                    }
                }
            }
            WASM_SEC_FUNCTION => {
                let count: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                for _ in 0..count {
                    func_type_indices.push(read_uleb128(sec_slice, &mut scale_factor)?);
                }
            }
            WASM_SEC_MEMORY => {
                let count: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                if count > 0 {
                    let flags: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary("truncated memory limits".to_string())
                    })?;
                    scale_factor += 1;
                    let min_pages: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                    if (flags & 0x01) != 0 {
                        let _: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                    }
                    let req_bytes: usize = (min_pages as usize).saturating_mul(WASM_PAGE_BYTES);
                    if req_bytes > config.get_max_memory_bytes() {
                        return Err(WasmDynamicError::MemoryLimitExceeded {
                            requested: req_bytes,
                            limit: config.get_max_memory_bytes(),
                        });
                    }
                    module.set_memory_min_pages(min_pages.max(1));
                }
            }
            WASM_SEC_GLOBAL => {
                let count: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                for _ in 0..count {
                    let val_type: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary(WASM_ERR_GLOBAL_SECTION.to_string())
                    })?;
                    scale_factor += 1;
                    let mut_flag: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary(WASM_ERR_GLOBAL_SECTION.to_string())
                    })?;
                    scale_factor += 1;
                    let init_op: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary(WASM_ERR_GLOBAL_SECTION.to_string())
                    })?;
                    scale_factor += 1;
                    let init_val: i32 = if init_op == OP_I32_CONST {
                        read_sleb128(sec_slice, &mut scale_factor)?
                    } else {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            WASM_ERR_GLOBAL_SECTION.to_string(),
                        ));
                    };
                    let end_op: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary(WASM_ERR_GLOBAL_SECTION.to_string())
                    })?;
                    scale_factor += 1;
                    if end_op != OP_END {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            WASM_ERR_GLOBAL_SECTION.to_string(),
                        ));
                    }
                    module.get_mut_globals().push(WasmGlobalEntry::new(
                        val_type,
                        mut_flag != 0,
                        init_val,
                    ));
                }
            }
            WASM_SEC_EXPORT => {
                let count: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                for _ in 0..count {
                    let exp_name: String = read_wasm_name(sec_slice, &mut scale_factor)?;
                    let kind: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary("truncated export kind".to_string())
                    })?;
                    scale_factor += 1;
                    let idx: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                    if kind == 0x00 {
                        let _: Option<u32> = module.get_mut_exports().insert(exp_name, idx);
                    }
                }
            }
            WASM_SEC_CODE => {
                let count: usize = read_uleb128(sec_slice, &mut scale_factor)? as usize;
                if count != func_type_indices.len() {
                    return Err(WasmDynamicError::InvalidWasmBinary(
                        "function/code count mismatch".to_string(),
                    ));
                }
                for type_idx in func_type_indices.iter().copied() {
                    let body_len: usize = read_uleb128(sec_slice, &mut scale_factor)? as usize;
                    let body_end: usize = scale_factor.saturating_add(body_len);
                    if body_end > sec_slice.len() {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "truncated code body".to_string(),
                        ));
                    }
                    let local_decl_groups: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                    let mut extra_locals: usize = 0;
                    for _ in 0..local_decl_groups {
                        let lcount: usize = read_uleb128(sec_slice, &mut scale_factor)? as usize;
                        scale_factor = scale_factor.saturating_add(1);
                        extra_locals = extra_locals.saturating_add(lcount);
                    }
                    if scale_factor > body_end {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "invalid local declarations".to_string(),
                        ));
                    }
                    let code: Vec<u8> = sec_slice[scale_factor..body_end].to_vec();
                    let is_pure_no_mem: bool = wasm_body_is_pure_no_memory(code.as_slice());
                    scale_factor = body_end;
                    let mut parsed_fn: WasmParsedFunction =
                        WasmParsedFunction::new(type_idx, extra_locals, code);
                    parsed_fn.set_pure_no_memory(is_pure_no_mem);
                    module.get_mut_functions().push(parsed_fn);
                }
            }
            WASM_SEC_DATA => {
                let count: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                for _ in 0..count {
                    let flags: u32 = read_uleb128(sec_slice, &mut scale_factor)?;
                    if flags == 1 {
                        let data_len: usize = read_uleb128(sec_slice, &mut scale_factor)? as usize;
                        let data_end: usize = scale_factor.saturating_add(data_len);
                        if data_end > sec_slice.len() {
                            return Err(WasmDynamicError::InvalidWasmBinary(
                                "truncated data segment bytes".to_string(),
                            ));
                        }
                        scale_factor = data_end;
                        continue;
                    }
                    if flags != 0 {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "unsupported passive data segment".to_string(),
                        ));
                    }
                    let op: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary("truncated data offset".to_string())
                    })?;
                    scale_factor += 1;
                    if op != OP_I32_CONST {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "expected i32.const in data offset".to_string(),
                        ));
                    }
                    let offset: u32 = read_sleb128(sec_slice, &mut scale_factor)?.max(0) as u32;
                    let end_op: u8 = *sec_slice.get(scale_factor).ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary(
                            "missing end in data offset".to_string(),
                        )
                    })?;
                    scale_factor += 1;
                    if end_op != OP_END {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "malformed data offset expr".to_string(),
                        ));
                    }
                    let data_len: usize = read_uleb128(sec_slice, &mut scale_factor)? as usize;
                    let data_end: usize = scale_factor.saturating_add(data_len);
                    if data_end > sec_slice.len() {
                        return Err(WasmDynamicError::InvalidWasmBinary(
                            "truncated data segment bytes".to_string(),
                        ));
                    }
                    let seg_bytes: Vec<u8> = sec_slice[scale_factor..data_end].to_vec();
                    scale_factor = data_end;
                    module
                        .get_mut_data_segments()
                        .push(WasmDataSegment::new(offset, seg_bytes));
                }
            }
            WASM_SEC_TABLE | WASM_SEC_ELEMENT | WASM_SEC_DATA_COUNT => {}
            _ => {}
        }
    }
    if module.get_memory_min_pages() == 0 {
        module.set_memory_min_pages(1);
    }
    Ok(module)
}

/// Reads a bounded UTF-8 slice from WASM linear memory, returning `MemoryOutOfBounds` on invalid ranges.
///
/// # Arguments
///
/// - `&[u8]` - Active linear memory buffer.
/// - `u32` - Start pointer offset.
/// - `u32` - Byte length to read.
///
/// # Returns
///
/// - `Result<&str, WasmDynamicError>` - Validated UTF-8 slice or memory error.
fn read_memory_str(memory: &[u8], ptr: u32, len: u32) -> Result<&str, WasmDynamicError> {
    let start: usize = ptr as usize;
    let end: usize = start.saturating_add(len as usize);
    if end > memory.len() {
        return Err(WasmDynamicError::MemoryOutOfBounds {
            addr: ptr,
            len,
            memory_size: memory.len(),
        });
    }
    from_utf8(&memory[start..end])
        .map_err(|_| WasmDynamicError::InvalidUiPayload("non-UTF8 memory buffer".to_string()))
}

/// Statically inspects a WebAssembly function bytecode body and returns `true` when it touches zero linear memory and performs zero calls.
///
/// # Arguments
///
/// - `&[u8]` - Raw bytecode instruction slice for one defined function.
///
/// # Returns
///
/// - `bool` - `true` when linear memory allocation and data segment copying may be skipped safely.
#[must_use]
fn wasm_body_is_pure_no_memory(code: &[u8]) -> bool {
    const MEMORY_OR_CALL_OPS: [u8; 3] = [OP_CALL, OP_I32_LOAD, OP_I32_STORE];
    const BLOCK_OPS: [u8; 3] = [OP_BLOCK, OP_LOOP, OP_IF];
    const ULEB_IMM_OPS: [u8; 4] = [OP_LOCAL_GET, OP_LOCAL_SET, OP_BR, OP_BR_IF];
    const ZERO_IMM_OPS: [u8; 15] = [
        OP_UNREACHABLE,
        OP_NOP,
        OP_ELSE,
        OP_END,
        OP_RETURN,
        OP_DROP,
        OP_I32_EQZ,
        OP_I32_EQ,
        OP_I32_NE,
        OP_I32_LT_S,
        OP_I32_GT_S,
        OP_I32_ADD,
        OP_I32_SUB,
        OP_I32_MUL,
        OP_I32_DIV_S,
    ];
    let mut pc: usize = 0;
    while pc < code.len() {
        let op: u8 = code[pc];
        pc += 1;
        if MEMORY_OR_CALL_OPS.contains(&op) {
            return false;
        }
        if BLOCK_OPS.contains(&op) {
            if pc >= code.len() {
                return false;
            }
            pc += 1;
        } else if op == OP_I32_CONST {
            if read_sleb128(code, &mut pc).is_err() {
                return false;
            }
        } else if ULEB_IMM_OPS.contains(&op) {
            if read_uleb128(code, &mut pc).is_err() {
                return false;
            }
        } else if !ZERO_IMM_OPS.contains(&op) {
            return false;
        }
    }
    true
}

/// Advances `pc` past any immediate operands belonging to `op` when scanning skipped control-flow blocks.
///
/// # Arguments
///
/// - `&[u8]` - Raw function bytecode slice.
/// - `u8` - Opcode byte just consumed at `pc - 1`.
/// - `&mut usize` - Mutable bytecode cursor positioned immediately after `op`.
///
/// # Returns
///
/// - `Result<(), WasmDynamicError>` - `Ok(())` when immediates were skipped cleanly.
fn skip_wasm_op_immediates(code: &[u8], op: u8, pc: &mut usize) -> Result<(), WasmDynamicError> {
    if op == OP_I32_CONST {
        let _: i32 = read_sleb128(code, pc)?;
    } else if op == OP_LOCAL_GET
        || op == OP_LOCAL_SET
        || op == OP_LOCAL_TEE
        || op == OP_GLOBAL_GET
        || op == OP_GLOBAL_SET
        || op == OP_CALL
        || op == OP_BR
        || op == OP_BR_IF
        || op == OP_MEMORY_SIZE
        || op == OP_MEMORY_GROW
    {
        let _: u32 = read_uleb128(code, pc)?;
    } else if op == OP_I32_LOAD
        || op == OP_I32_LOAD8_S
        || op == OP_I32_LOAD8_U
        || op == OP_I32_LOAD16_S
        || op == OP_I32_LOAD16_U
        || op == OP_I32_STORE
        || op == OP_I32_STORE8
        || op == OP_I32_STORE16
    {
        let _: u32 = read_uleb128(code, pc)?;
        let _: u32 = read_uleb128(code, pc)?;
    } else if op == OP_BR_TABLE {
        let count: u32 = read_uleb128(code, pc)?;
        for _ in 0..=count {
            let _: u32 = read_uleb128(code, pc)?;
        }
    } else if op == OP_PREFIX_MISC {
        let sub_op: u32 = read_uleb128(code, pc)?;
        if sub_op == MISC_MEMORY_COPY {
            let _: u32 = read_uleb128(code, pc)?;
            let _: u32 = read_uleb128(code, pc)?;
        } else if sub_op == MISC_MEMORY_FILL {
            let _: u32 = read_uleb128(code, pc)?;
        }
    }
    Ok(())
}

/// Executes a single WASM export against an explicit zeroed linear memory buffer and reports the high-water dirty byte offset.
///
/// # Arguments
///
/// - `&WasmParsedModule` - Validated `.wasm` module.
/// - `u32` - Absolute function index resolved from exports.
/// - `&[i32]` - Positional `i32` arguments.
/// - `&WasmSandboxConfig` - Fuel and memory limits.
/// - `&mut Vec<u8>` - Pre-zeroed linear memory backing buffer sized to at least `initial_mem_bytes`.
/// - `usize` - Initial active linear memory byte length.
///
/// # Returns
///
/// - `(Result<WasmExecutionOutput, WasmDynamicError>, usize)` - Execution result paired with the dirty prefix length to re-zero.
fn execute_wasm_with_memory_slice(
    module: &WasmParsedModule,
    func_idx: u32,
    args: &[i32],
    config: &WasmSandboxConfig,
    memory: &mut Vec<u8>,
    initial_mem_bytes: usize,
) -> (Result<WasmExecutionOutput, WasmDynamicError>, usize) {
    let mut dirty_end: usize = 0;
    for seg in module.get_data_segments().iter() {
        let start: usize = seg.get_offset() as usize;
        let end: usize = start.saturating_add(seg.get_bytes().len());
        if end > initial_mem_bytes {
            return (
                Err(WasmDynamicError::MemoryOutOfBounds {
                    addr: seg.get_offset(),
                    len: seg.get_bytes().len() as u32,
                    memory_size: initial_mem_bytes,
                }),
                dirty_end,
            );
        }
        memory[start..end].copy_from_slice(seg.get_bytes().as_slice());
        if end > dirty_end {
            dirty_end = end;
        }
    }
    let global_count: usize = module.get_globals().len();
    let mut inline_globals: [i32; 8] = [0; 8];
    let mut spill_globals: Vec<i32> = if global_count > inline_globals.len() {
        module
            .get_globals()
            .iter()
            .map(WasmGlobalEntry::get_init_i32)
            .collect()
    } else {
        for (idx, entry) in module.get_globals().iter().enumerate() {
            inline_globals[idx] = entry.get_init_i32();
        }
        Vec::new()
    };
    let globals_slice: &mut [i32] = if spill_globals.is_empty() {
        &mut inline_globals[..global_count]
    } else {
        spill_globals.as_mut_slice()
    };
    let mut out: WasmExecutionOutput = WasmExecutionOutput::default();
    let mut exec: WasmExecContext<'_> = WasmExecContext {
        memory,
        memory_len: initial_mem_bytes,
        memory_max_bytes: config.get_max_memory_bytes(),
        globals: globals_slice,
        out: &mut out,
        fuel_used: 0,
        max_fuel: config.get_max_fuel(),
        depth: 0,
        dirty_end,
    };
    let ret_res: Result<i32, WasmDynamicError> =
        execute_wasm_func_index(module, func_idx, args, &mut exec);
    let final_dirty: usize = exec.dirty_end;
    let fuel_used: u64 = exec.fuel_used;
    match ret_res {
        Ok(ret) => {
            out.set_return_value(ret);
            out.set_fuel_used(fuel_used);
            (Ok(out), final_dirty)
        }
        Err(err) => (Err(err), final_dirty),
    }
}

/// Executes an exported WebAssembly function inside a fuel-metered, memory-bounded sandbox.
///
/// # Arguments
///
/// - `&WasmParsedModule` - Validated `.wasm` module.
/// - `&str` - Exported function name (e.g. `"euv_render"`, `"euv_on_event"`, `"euv_abi_version"`).
/// - `&[i32]` - Positional `i32` arguments passed to the export.
/// - `&WasmSandboxConfig` - Fuel and memory limits.
///
/// # Returns
///
/// - `Result<WasmExecutionOutput, WasmDynamicError>` - Execution output including emitted native UI spec or bundle.
pub(crate) fn execute_wasm_export(
    module: &WasmParsedModule,
    export_name: &str,
    args: &[i32],
    config: &WasmSandboxConfig,
) -> Result<WasmExecutionOutput, WasmDynamicError> {
    let func_idx: u32 = *module
        .get_exports()
        .get(export_name)
        .ok_or_else(|| WasmDynamicError::MissingExport(export_name.to_string()))?;
    let mem_bytes: usize =
        (module.get_memory_min_pages().max(1) as usize).saturating_mul(WASM_PAGE_BYTES);
    if mem_bytes > config.get_max_memory_bytes() {
        return Err(WasmDynamicError::MemoryLimitExceeded {
            requested: mem_bytes,
            limit: config.get_max_memory_bytes(),
        });
    }
    let import_count: usize = module.get_imports().len();
    let is_pure_no_memory: bool = (func_idx as usize) >= import_count
        && module
            .get_functions()
            .get((func_idx as usize) - import_count)
            .is_some_and(WasmParsedFunction::get_pure_no_memory);
    if is_pure_no_memory {
        for seg in module.get_data_segments().iter() {
            let start: usize = seg.get_offset() as usize;
            let end: usize = start.saturating_add(seg.get_bytes().len());
            if end > mem_bytes {
                return Err(WasmDynamicError::MemoryOutOfBounds {
                    addr: seg.get_offset(),
                    len: seg.get_bytes().len() as u32,
                    memory_size: mem_bytes,
                });
            }
        }
        let mut out: WasmExecutionOutput = WasmExecutionOutput::default();
        let mut empty_mem: Vec<u8> = Vec::new();
        let mut empty_globals: [i32; 0] = [];
        let mut exec: WasmExecContext<'_> = WasmExecContext {
            memory: &mut empty_mem,
            memory_len: 0,
            memory_max_bytes: config.get_max_memory_bytes(),
            globals: &mut empty_globals,
            out: &mut out,
            fuel_used: 0,
            max_fuel: config.get_max_fuel(),
            depth: 0,
            dirty_end: 0,
        };
        let ret: i32 = execute_wasm_func_index(module, func_idx, args, &mut exec)?;
        let fuel_used: u64 = exec.fuel_used;
        out.set_return_value(ret);
        out.set_fuel_used(fuel_used);
        return Ok(out);
    }
    WASM_LINEAR_MEMORY_POOL.with(|cell: &RefCell<WasmMemoryPool>| {
        if let Ok(mut pool) = cell.try_borrow_mut() {
            if pool.buffer.len() < mem_bytes {
                pool.buffer.resize(mem_bytes, 0);
            }
            let (res, dirty_end): (Result<WasmExecutionOutput, WasmDynamicError>, usize) =
                execute_wasm_with_memory_slice(
                    module,
                    func_idx,
                    args,
                    config,
                    &mut pool.buffer,
                    mem_bytes,
                );
            let clear_len: usize = dirty_end.min(pool.buffer.len());
            if clear_len > 0 {
                pool.buffer[..clear_len].fill(0);
            }
            let max_retained_bytes: usize = WASM_PAGE_BYTES.saturating_mul(4);
            if pool.buffer.len() > max_retained_bytes {
                pool.buffer.truncate(max_retained_bytes);
                pool.buffer.shrink_to_fit();
            }
            res
        } else {
            let mut local_mem: Vec<u8> = vec![0; mem_bytes];
            let (res, _): (Result<WasmExecutionOutput, WasmDynamicError>, usize) =
                execute_wasm_with_memory_slice(
                    module,
                    func_idx,
                    args,
                    config,
                    &mut local_mem,
                    mem_bytes,
                );
            res
        }
    })
}

/// Evaluates an `i32` binary WebAssembly opcode if `op` matches one.
///
/// # Arguments
///
/// - `u8` - Bytecode opcode.
/// - `&mut Vec<i32>` - Active operand stack.
///
/// # Returns
///
/// - `Result<Option<i32>, WasmDynamicError>` - Computed result if `op` is a supported binop, `None` otherwise.
fn eval_i32_binop(op: u8, stack: &mut Vec<i32>) -> Result<Option<i32>, WasmDynamicError> {
    let is_binop: bool = matches!(
        op,
        OP_I32_EQ
            | OP_I32_NE
            | OP_I32_LT_S
            | OP_I32_LT_U
            | OP_I32_GT_S
            | OP_I32_GT_U
            | OP_I32_LE_S
            | OP_I32_LE_U
            | OP_I32_GE_S
            | OP_I32_GE_U
            | OP_I32_ADD
            | OP_I32_SUB
            | OP_I32_MUL
            | OP_I32_DIV_S
            | OP_I32_DIV_U
            | OP_I32_REM_S
            | OP_I32_REM_U
            | OP_I32_AND
            | OP_I32_OR
            | OP_I32_XOR
            | OP_I32_SHL
            | OP_I32_SHR_S
            | OP_I32_SHR_U
            | OP_I32_ROTL
            | OP_I32_ROTR
    );
    if !is_binop {
        return Ok(None);
    }
    let blue_val: i32 = stack
        .pop()
        .ok_or_else(|| WasmDynamicError::ExecutionTrap(WASM_ERR_STACK_BINOP.to_string()))?;
    let alpha_val: i32 = stack
        .pop()
        .ok_or_else(|| WasmDynamicError::ExecutionTrap(WASM_ERR_STACK_BINOP.to_string()))?;
    let res: i32 = match op {
        OP_I32_EQ => i32::from(alpha_val == blue_val),
        OP_I32_NE => i32::from(alpha_val != blue_val),
        OP_I32_LT_S => i32::from(alpha_val < blue_val),
        OP_I32_LT_U => i32::from((alpha_val as u32) < (blue_val as u32)),
        OP_I32_GT_S => i32::from(alpha_val > blue_val),
        OP_I32_GT_U => i32::from((alpha_val as u32) > (blue_val as u32)),
        OP_I32_LE_S => i32::from(alpha_val <= blue_val),
        OP_I32_LE_U => i32::from((alpha_val as u32) <= (blue_val as u32)),
        OP_I32_GE_S => i32::from(alpha_val >= blue_val),
        OP_I32_GE_U => i32::from((alpha_val as u32) >= (blue_val as u32)),
        OP_I32_ADD => alpha_val.wrapping_add(blue_val),
        OP_I32_SUB => alpha_val.wrapping_sub(blue_val),
        OP_I32_MUL => alpha_val.wrapping_mul(blue_val),
        OP_I32_DIV_S => {
            if blue_val == 0 {
                return Err(WasmDynamicError::ExecutionTrap(
                    WASM_ERR_DIV_BY_ZERO.to_string(),
                ));
            }
            if alpha_val == i32::MIN && blue_val == -1 {
                return Err(WasmDynamicError::ExecutionTrap(
                    WASM_ERR_DIV_OVERFLOW.to_string(),
                ));
            }
            alpha_val.wrapping_div(blue_val)
        }
        OP_I32_DIV_U => {
            if blue_val == 0 {
                return Err(WasmDynamicError::ExecutionTrap(
                    WASM_ERR_DIV_BY_ZERO.to_string(),
                ));
            }
            ((alpha_val as u32) / (blue_val as u32)) as i32
        }
        OP_I32_REM_S => {
            if blue_val == 0 {
                return Err(WasmDynamicError::ExecutionTrap(
                    WASM_ERR_DIV_BY_ZERO.to_string(),
                ));
            }
            alpha_val.wrapping_rem(blue_val)
        }
        OP_I32_REM_U => {
            if blue_val == 0 {
                return Err(WasmDynamicError::ExecutionTrap(
                    WASM_ERR_DIV_BY_ZERO.to_string(),
                ));
            }
            ((alpha_val as u32) % (blue_val as u32)) as i32
        }
        OP_I32_AND => alpha_val & blue_val,
        OP_I32_OR => alpha_val | blue_val,
        OP_I32_XOR => alpha_val ^ blue_val,
        OP_I32_SHL => alpha_val.wrapping_shl(blue_val as u32),
        OP_I32_SHR_S => alpha_val.wrapping_shr(blue_val as u32),
        OP_I32_SHR_U => ((alpha_val as u32).wrapping_shr(blue_val as u32)) as i32,
        OP_I32_ROTL => (alpha_val as u32).rotate_left((blue_val as u32) & 31) as i32,
        OP_I32_ROTR => (alpha_val as u32).rotate_right((blue_val as u32) & 31) as i32,
        _ => 0,
    };
    Ok(Some(res))
}

/// Internal recursive bytecode interpreter executing a single WASM function or host import call.
///
/// # Arguments
///
/// - `&WasmParsedModule` - Active parsed module.
/// - `u32` - Absolute function index (imports first, then defined functions).
/// - `&[i32]` - Call arguments.
/// - `&mut WasmExecContext<'_>` - Shared mutable memory, host output, fuel, and depth state.
///
/// # Returns
///
/// - `Result<i32, WasmDynamicError>` - Return value or sandbox error.
fn execute_wasm_func_index(
    module: &WasmParsedModule,
    func_idx: u32,
    args: &[i32],
    exec: &mut WasmExecContext<'_>,
) -> Result<i32, WasmDynamicError> {
    if exec.depth > 32 {
        return Err(WasmDynamicError::ExecutionTrap(
            "call stack depth overflow".to_string(),
        ));
    }
    let import_count: usize = module.get_imports().len();
    if (func_idx as usize) < import_count {
        let imp: &WasmImportEntry = &module.get_imports()[func_idx as usize];
        let ptr: u32 = args.first().copied().unwrap_or(0).max(0) as u32;
        let len: u32 = args.get(1).copied().unwrap_or(0).max(0) as u32;
        let text: &str = read_memory_str(&exec.memory[..exec.memory_len], ptr, len)?;
        if imp.get_name() == WASM_IMPORT_EMIT_UI {
            let spec: DynamicNodeSpec =
                from_str::<DynamicNodeSpec>(text).map_err(|err: serde_json::Error| {
                    WasmDynamicError::InvalidUiPayload(err.to_string())
                })?;
            exec.out.set_emitted_spec(Some(spec));
            return Ok(1);
        }
        if imp.get_name() == WASM_IMPORT_EMIT_BUNDLE {
            let bundle: DynamicUpdateBundle =
                from_str::<DynamicUpdateBundle>(text).map_err(|err: serde_json::Error| {
                    WasmDynamicError::InvalidUiPayload(err.to_string())
                })?;
            exec.out.set_emitted_bundle(Some(bundle));
            return Ok(1);
        }
        if imp.get_name() == WASM_IMPORT_LOG {
            exec.out.get_mut_logs().push(text.to_string());
            return Ok(1);
        }
        return Err(WasmDynamicError::ExecutionTrap(format!(
            "unknown host import {}::{}",
            imp.get_module(),
            imp.get_name()
        )));
    }
    let local_idx: usize = (func_idx as usize) - import_count;
    let func: &WasmParsedFunction = module
        .get_functions()
        .get(local_idx)
        .ok_or_else(|| WasmDynamicError::ExecutionTrap("invalid function index".to_string()))?;
    let sig: WasmFuncSignature = module
        .get_types()
        .get(func.get_type_index() as usize)
        .copied()
        .unwrap_or_default();
    let total_locals: usize = sig
        .get_param_count()
        .saturating_add(func.get_extra_locals())
        .max(args.len());
    let mut inline_locals: [i32; 16] = [0; 16];
    let mut spill_locals: Vec<i32> = if total_locals > inline_locals.len() {
        vec![0; total_locals]
    } else {
        Vec::new()
    };
    let locals: &mut [i32] = if spill_locals.is_empty() {
        &mut inline_locals[..total_locals]
    } else {
        spill_locals.as_mut_slice()
    };
    for (idx, val) in args.iter().copied().enumerate() {
        if idx < locals.len() {
            locals[idx] = val;
        }
    }
    let code: &[u8] = func.get_body().as_slice();
    let mut stack: Vec<i32> = Vec::with_capacity(32);
    let mut labels: Vec<(u8, usize)> = Vec::with_capacity(16);
    let mut pc: usize = 0;
    while pc < code.len() {
        exec.fuel_used = exec.fuel_used.saturating_add(1);
        if exec.fuel_used > exec.max_fuel {
            return Err(WasmDynamicError::OutOfFuel {
                limit: exec.max_fuel,
            });
        }
        let op: u8 = code[pc];
        pc += 1;
        match op {
            OP_UNREACHABLE => {
                return Err(WasmDynamicError::ExecutionTrap(
                    "wasm unreachable instruction trapped".to_string(),
                ));
            }
            OP_NOP => {}
            OP_BLOCK | OP_LOOP => {
                let _: u8 = *code.get(pc).unwrap_or(&0x40);
                pc = pc.saturating_add(1);
                labels.push((op, pc));
            }
            OP_IF => {
                let _: u8 = *code.get(pc).unwrap_or(&0x40);
                pc = pc.saturating_add(1);
                let cond: i32 = stack.pop().ok_or_else(|| {
                    WasmDynamicError::ExecutionTrap("stack underflow on if".to_string())
                })?;
                if cond != 0 {
                    labels.push((OP_IF, pc));
                } else {
                    let mut nesting: usize = 0;
                    while pc < code.len() {
                        let scan: u8 = code[pc];
                        pc += 1;
                        if scan == OP_BLOCK || scan == OP_LOOP || scan == OP_IF {
                            nesting += 1;
                            pc = pc.saturating_add(1);
                        } else if scan == OP_ELSE && nesting == 0 {
                            labels.push((OP_ELSE, pc));
                            break;
                        } else if scan == OP_END {
                            if nesting == 0 {
                                break;
                            }
                            nesting -= 1;
                        } else {
                            skip_wasm_op_immediates(code, scan, &mut pc)?;
                        }
                    }
                }
            }
            OP_ELSE => {
                let _: Option<(u8, usize)> = labels.pop();
                let mut nesting: usize = 0;
                while pc < code.len() {
                    let scan: u8 = code[pc];
                    pc += 1;
                    if scan == OP_BLOCK || scan == OP_LOOP || scan == OP_IF {
                        nesting += 1;
                        pc = pc.saturating_add(1);
                    } else if scan == OP_END {
                        if nesting == 0 {
                            break;
                        }
                        nesting -= 1;
                    } else {
                        skip_wasm_op_immediates(code, scan, &mut pc)?;
                    }
                }
            }
            OP_END => {
                if labels.pop().is_none() {
                    break;
                }
            }
            OP_BR | OP_BR_IF | OP_BR_TABLE => {
                let (take_branch, target_depth): (bool, usize) = if op == OP_BR_TABLE {
                    let count: usize = read_uleb128(code, &mut pc)? as usize;
                    let mut targets: Vec<usize> = Vec::with_capacity(count);
                    for _ in 0..count {
                        targets.push(read_uleb128(code, &mut pc)? as usize);
                    }
                    let default_target: usize = read_uleb128(code, &mut pc)? as usize;
                    let idx: usize = stack.pop().unwrap_or(0) as u32 as usize;
                    let chosen: usize = targets.get(idx).copied().unwrap_or(default_target);
                    (true, chosen)
                } else {
                    let depth_val: usize = read_uleb128(code, &mut pc)? as usize;
                    let taken: bool = if op == OP_BR_IF {
                        stack.pop().unwrap_or(0) != 0
                    } else {
                        true
                    };
                    (taken, depth_val)
                };
                if take_branch {
                    if target_depth >= labels.len() {
                        break;
                    }
                    let keep_len: usize = labels.len() - target_depth;
                    let (lbl_op, lbl_pc): (u8, usize) = labels[keep_len - 1];
                    if lbl_op == OP_LOOP {
                        labels.truncate(keep_len);
                        pc = lbl_pc;
                    } else {
                        labels.truncate(keep_len - 1);
                        let mut nesting: usize = 0;
                        while pc < code.len() {
                            let scan: u8 = code[pc];
                            pc += 1;
                            if scan == OP_BLOCK || scan == OP_LOOP || scan == OP_IF {
                                nesting += 1;
                                pc = pc.saturating_add(1);
                            } else if scan == OP_END {
                                if nesting == 0 {
                                    break;
                                }
                                nesting -= 1;
                            } else {
                                skip_wasm_op_immediates(code, scan, &mut pc)?;
                            }
                        }
                    }
                }
            }
            OP_RETURN => break,
            OP_CALL => {
                let callee: u32 = read_uleb128(code, &mut pc)?;
                let callee_type: u32 = if (callee as usize) < import_count {
                    module.get_imports()[callee as usize].get_type_index()
                } else {
                    module
                        .get_functions()
                        .get((callee as usize) - import_count)
                        .map(WasmParsedFunction::get_type_index)
                        .unwrap_or(0)
                };
                let csig: WasmFuncSignature = module
                    .get_types()
                    .get(callee_type as usize)
                    .copied()
                    .unwrap_or_default();
                let param_count: usize = csig.get_param_count();
                let mut inline_args: [i32; 8] = [0; 8];
                let mut spill_args: Vec<i32> = if param_count > inline_args.len() {
                    vec![0; param_count]
                } else {
                    Vec::new()
                };
                let call_args: &mut [i32] = if spill_args.is_empty() {
                    &mut inline_args[..param_count]
                } else {
                    spill_args.as_mut_slice()
                };
                for idx in (0..param_count).rev() {
                    call_args[idx] = stack.pop().ok_or_else(|| {
                        WasmDynamicError::ExecutionTrap("stack underflow on call".to_string())
                    })?;
                }
                exec.depth = exec.depth.saturating_add(1);
                let call_res: Result<i32, WasmDynamicError> =
                    execute_wasm_func_index(module, callee, call_args, exec);
                exec.depth = exec.depth.saturating_sub(1);
                let call_ret: i32 = call_res?;
                if csig.get_result_count() > 0 {
                    stack.push(call_ret);
                }
            }
            OP_DROP => {
                let _: Option<i32> = stack.pop();
            }
            OP_SELECT => {
                let cond: i32 = stack.pop().ok_or_else(|| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_STACK_SELECT.to_string())
                })?;
                let val_false: i32 = stack.pop().ok_or_else(|| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_STACK_SELECT.to_string())
                })?;
                let val_true: i32 = stack.pop().ok_or_else(|| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_STACK_SELECT.to_string())
                })?;
                stack.push(if cond != 0 { val_true } else { val_false });
            }
            OP_LOCAL_GET => {
                let idx: usize = read_uleb128(code, &mut pc)? as usize;
                let val: i32 = *locals.get(idx).unwrap_or(&0);
                stack.push(val);
            }
            OP_LOCAL_SET => {
                let idx: usize = read_uleb128(code, &mut pc)? as usize;
                let val: i32 = stack.pop().ok_or_else(|| {
                    WasmDynamicError::ExecutionTrap("stack underflow on local.set".to_string())
                })?;
                if idx < locals.len() {
                    locals[idx] = val;
                }
            }
            OP_LOCAL_TEE => {
                let idx: usize = read_uleb128(code, &mut pc)? as usize;
                let val: i32 = *stack.last().ok_or_else(|| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_STACK_LOCAL_TEE.to_string())
                })?;
                if idx < locals.len() {
                    locals[idx] = val;
                }
            }
            OP_GLOBAL_GET => {
                let idx: usize = read_uleb128(code, &mut pc)? as usize;
                let val: i32 = *exec.globals.get(idx).ok_or_else(|| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_GLOBAL_INDEX.to_string())
                })?;
                stack.push(val);
            }
            OP_GLOBAL_SET => {
                let idx: usize = read_uleb128(code, &mut pc)? as usize;
                let val: i32 = stack.pop().ok_or_else(|| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_STACK_GLOBAL_SET.to_string())
                })?;
                let is_mutable: bool = module
                    .get_globals()
                    .get(idx)
                    .map(WasmGlobalEntry::get_mutable)
                    .ok_or_else(|| {
                        WasmDynamicError::ExecutionTrap(WASM_ERR_GLOBAL_INDEX.to_string())
                    })?;
                if !is_mutable {
                    return Err(WasmDynamicError::ExecutionTrap(
                        WASM_ERR_IMMUTABLE_GLOBAL.to_string(),
                    ));
                }
                if let Some(slot) = exec.globals.get_mut(idx) {
                    *slot = val;
                }
            }
            OP_I32_LOAD | OP_I32_LOAD8_S | OP_I32_LOAD8_U | OP_I32_LOAD16_S | OP_I32_LOAD16_U => {
                let _: u32 = read_uleb128(code, &mut pc)?;
                let offset: u32 = read_uleb128(code, &mut pc)?;
                let base: u32 = stack.pop().unwrap_or(0) as u32;
                let width: usize = match op {
                    OP_I32_LOAD => 4,
                    OP_I32_LOAD16_S | OP_I32_LOAD16_U => 2,
                    _ => 1,
                };
                let addr: usize = (base as usize).saturating_add(offset as usize);
                if addr.saturating_add(width) > exec.memory_len {
                    return Err(WasmDynamicError::MemoryOutOfBounds {
                        addr: addr as u32,
                        len: width as u32,
                        memory_size: exec.memory_len,
                    });
                }
                let val: i32 = match op {
                    OP_I32_LOAD => i32::from_le_bytes([
                        exec.memory[addr],
                        exec.memory[addr + 1],
                        exec.memory[addr + 2],
                        exec.memory[addr + 3],
                    ]),
                    OP_I32_LOAD8_S => (exec.memory[addr] as i8) as i32,
                    OP_I32_LOAD8_U => exec.memory[addr] as i32,
                    OP_I32_LOAD16_S => {
                        i16::from_le_bytes([exec.memory[addr], exec.memory[addr + 1]]) as i32
                    }
                    OP_I32_LOAD16_U => {
                        u16::from_le_bytes([exec.memory[addr], exec.memory[addr + 1]]) as i32
                    }
                    _ => 0,
                };
                stack.push(val);
            }
            OP_I32_STORE | OP_I32_STORE8 | OP_I32_STORE16 => {
                let _: u32 = read_uleb128(code, &mut pc)?;
                let offset: u32 = read_uleb128(code, &mut pc)?;
                let val: i32 = stack.pop().unwrap_or(0);
                let base: u32 = stack.pop().unwrap_or(0) as u32;
                let width: usize = match op {
                    OP_I32_STORE => 4,
                    OP_I32_STORE16 => 2,
                    _ => 1,
                };
                let addr: usize = (base as usize).saturating_add(offset as usize);
                if addr.saturating_add(width) > exec.memory_len {
                    return Err(WasmDynamicError::MemoryOutOfBounds {
                        addr: addr as u32,
                        len: width as u32,
                        memory_size: exec.memory_len,
                    });
                }
                let write_end: usize = addr + width;
                match op {
                    OP_I32_STORE => {
                        exec.memory[addr..write_end].copy_from_slice(&val.to_le_bytes());
                    }
                    OP_I32_STORE16 => {
                        exec.memory[addr..write_end].copy_from_slice(&(val as u16).to_le_bytes());
                    }
                    _ => {
                        exec.memory[addr] = val as u8;
                    }
                }
                if write_end > exec.dirty_end {
                    exec.dirty_end = write_end;
                }
            }
            OP_MEMORY_SIZE => {
                let _: u32 = read_uleb128(code, &mut pc)?;
                stack.push((exec.memory_len / WASM_PAGE_BYTES) as i32);
            }
            OP_MEMORY_GROW => {
                let _: u32 = read_uleb128(code, &mut pc)?;
                let delta_pages: usize = stack.pop().unwrap_or(0).max(0) as usize;
                let old_pages: usize = exec.memory_len / WASM_PAGE_BYTES;
                let add_bytes: usize = delta_pages.saturating_mul(WASM_PAGE_BYTES);
                let next_len: usize = exec.memory_len.saturating_add(add_bytes);
                if next_len > exec.memory_max_bytes {
                    stack.push(-1);
                } else {
                    if exec.memory.len() < next_len {
                        exec.memory.resize(next_len, 0);
                    }
                    exec.memory_len = next_len;
                    stack.push(old_pages as i32);
                }
            }
            OP_PREFIX_MISC => {
                let sub_op: u32 = read_uleb128(code, &mut pc)?;
                if sub_op == MISC_MEMORY_COPY {
                    let _: u32 = read_uleb128(code, &mut pc)?;
                    let _: u32 = read_uleb128(code, &mut pc)?;
                    let len: usize = stack.pop().unwrap_or(0) as u32 as usize;
                    let src: usize = stack.pop().unwrap_or(0) as u32 as usize;
                    let dst: usize = stack.pop().unwrap_or(0) as u32 as usize;
                    if src.saturating_add(len) > exec.memory_len
                        || dst.saturating_add(len) > exec.memory_len
                    {
                        return Err(WasmDynamicError::MemoryOutOfBounds {
                            addr: dst.max(src) as u32,
                            len: len as u32,
                            memory_size: exec.memory_len,
                        });
                    }
                    exec.memory.copy_within(src..src + len, dst);
                    let write_end: usize = dst + len;
                    if write_end > exec.dirty_end {
                        exec.dirty_end = write_end;
                    }
                } else if sub_op == MISC_MEMORY_FILL {
                    let _: u32 = read_uleb128(code, &mut pc)?;
                    let len: usize = stack.pop().unwrap_or(0) as u32 as usize;
                    let byte_val: u8 = stack.pop().unwrap_or(0) as u8;
                    let dst: usize = stack.pop().unwrap_or(0) as u32 as usize;
                    if dst.saturating_add(len) > exec.memory_len {
                        return Err(WasmDynamicError::MemoryOutOfBounds {
                            addr: dst as u32,
                            len: len as u32,
                            memory_size: exec.memory_len,
                        });
                    }
                    let write_end: usize = dst + len;
                    exec.memory[dst..write_end].fill(byte_val);
                    if write_end > exec.dirty_end {
                        exec.dirty_end = write_end;
                    }
                } else {
                    return Err(WasmDynamicError::ExecutionTrap(format!(
                        "{WASM_ERR_UNSUPPORTED_MISC_OP}: 0x{sub_op:02x}"
                    )));
                }
            }
            OP_I32_CONST => {
                let val: i32 = read_sleb128(code, &mut pc)?;
                stack.push(val);
            }
            OP_I32_EQZ => {
                let alpha_val: i32 = stack.pop().unwrap_or(0);
                stack.push(if alpha_val == 0 { 1 } else { 0 });
            }
            OP_I32_CLZ => {
                let a: i32 = stack.pop().unwrap_or(0);
                stack.push(a.leading_zeros() as i32);
            }
            OP_I32_CTZ => {
                let a: i32 = stack.pop().unwrap_or(0);
                stack.push(a.trailing_zeros() as i32);
            }
            OP_I32_POPCNT => {
                let a: i32 = stack.pop().unwrap_or(0);
                stack.push(a.count_ones() as i32);
            }
            other => {
                if let Some(res) = eval_i32_binop(other, &mut stack)? {
                    stack.push(res);
                } else {
                    return Err(WasmDynamicError::ExecutionTrap(format!(
                        "unsupported wasm opcode 0x{other:02x}"
                    )));
                }
            }
        }
    }
    Ok(stack.pop().unwrap_or(0))
}

/// Builds a genuine signed partial-slot `.wasm` binary rendering a rich native `DynamicNodeSpec` with live interactive state.
///
/// # Arguments
///
/// - `&str` - Display title rendered by the WASM widget.
/// - `u64` - Release version number.
/// - `u32` - Accent RGB hex color.
///
/// # Returns
///
/// - `Vec<u8>` - Spec-compliant executable `.wasm` binary bytes.
#[must_use]
pub(crate) fn build_partial_widget_wasm(title: &str, version: u64, accent_hex: u32) -> Vec<u8> {
    let mut badge: DynamicNodeSpec = DynamicNodeSpec::badge(format!("WASM v{version} · NATIVE"));
    badge
        .get_mut_style()
        .set_background_hex(Some(accent_hex))
        .set_color_hex(Some(0xFFFFFF));
    let mut heading: DynamicNodeSpec = DynamicNodeSpec::text(title.to_string());
    heading
        .get_mut_style()
        .set_bold(true)
        .set_font_size(Some(14.0));
    let sub: DynamicNodeSpec = DynamicNodeSpec::text(format!(
        "Downloaded .wasm binary executed in sandboxed VM and rendered directly to native SceneTree (rev v{version}, state=0)."
    ));
    let mut btn_interact: DynamicNodeSpec = DynamicNodeSpec::button(
        "Invoke WASM euv_on_event (+1)".to_string(),
        "wasm_interact".to_string(),
    );
    btn_interact.get_mut_style().set_full_width(true);
    btn_interact.set_payload(format!("wasm-partial-v{version}"));
    let mut root_even: DynamicNodeSpec = DynamicNodeSpec::column()
        .child(
            DynamicNodeSpec::row()
                .child(badge.clone())
                .child(heading.clone()),
        )
        .child(sub)
        .child(btn_interact.clone());
    root_even
        .get_mut_style()
        .set_full_width(true)
        .set_padding(Some(14.0))
        .set_gap(Some(10.0))
        .set_radius(Some(10.0))
        .set_border_width(Some(1.0))
        .set_border_hex(Some(accent_hex));
    let sub_alt: DynamicNodeSpec = DynamicNodeSpec::text(format!(
        "Interactive WASM state toggled inside sandbox (rev v{version}, active pulse state=1) — zero host rebuild!"
    ));
    let mut root_odd: DynamicNodeSpec = DynamicNodeSpec::column()
        .child(DynamicNodeSpec::row().child(badge).child(heading))
        .child(sub_alt)
        .child(btn_interact);
    root_odd
        .get_mut_style()
        .set_full_width(true)
        .set_padding(Some(14.0))
        .set_gap(Some(10.0))
        .set_radius(Some(10.0))
        .set_background_hex(Some(0xECFDF5))
        .set_border_width(Some(1.0))
        .set_border_hex(Some(0x10B981));
    let mut builder: WasmModuleBuilder =
        WasmModuleBuilder::partial_spec(&root_even).with_alt_spec(&root_odd);
    let _: &mut WasmModuleBuilder =
        builder.set_log_message(format!("partial wasm v{version} rendered natively"));
    builder.build()
}

/// Builds one deterministic state bundle (`state_idx = 0 | 1`) embedded inside a global full-app `.wasm` release.
///
/// # Arguments
///
/// - `&str` - Global release title.
/// - `u64` - Monotonic global release version.
/// - `u8` - Interactive toggle state index (`0` or `1`).
///
/// # Returns
///
/// - `DynamicUpdateBundle` - Signed bundle targeting both global root component and page routes.
#[must_use]
fn build_global_state_bundle(title: &str, version: u64, state_idx: u8) -> DynamicUpdateBundle {
    let mut badge: DynamicNodeSpec =
        DynamicNodeSpec::badge(format!("GLOBAL WASM APP v{version} · STATE #{state_idx}"));
    badge
        .get_mut_style()
        .set_background_hex(Some(if state_idx == 0 { 0x0F766E } else { 0x1D4ED8 }))
        .set_color_hex(Some(0xFFFFFF));
    let mut hero_title: DynamicNodeSpec = DynamicNodeSpec::text(title.to_string());
    hero_title
        .get_mut_style()
        .set_bold(true)
        .set_font_size(Some(20.0));
    let hero_sub: DynamicNodeSpec = DynamicNodeSpec::text(if state_idx == 0 {
        format!(
            "Entire native UI shell hot-replaced atomically from downloaded global .wasm release v{version}. Tap any button below to invoke sandboxed WASM events or return."
        )
    } else {
        format!(
            "Global WASM euv_on_event executed live inside sandbox (v{version}, active pulse state=1)! Zero restart — tap Restore Native Shell anytime to roll back."
        )
    });
    let mut kpi_col: DynamicNodeSpec =
        DynamicNodeSpec::column()
            .child(DynamicNodeSpec::card("Execution Mode".to_string()).child(
                DynamicNodeSpec::text("Sandboxed WASM -> Native SceneTree".to_string()),
            ))
            .child(
                DynamicNodeSpec::card("Integrity Gate".to_string())
                    .child(DynamicNodeSpec::text(format!("Verified Signed v{version}"))),
            )
            .child(
                DynamicNodeSpec::card("Safety Guard".to_string()).child(DynamicNodeSpec::text(
                    "Fuel + Memory + Atomic LKG Rollback".to_string(),
                )),
            );
    kpi_col
        .get_mut_style()
        .set_full_width(true)
        .set_gap(Some(10.0));
    let mut btn_action: DynamicNodeSpec = DynamicNodeSpec::button(
        "Invoke Global WASM Action (+1)".to_string(),
        "global_wasm_action".to_string(),
    );
    btn_action.get_mut_style().set_full_width(true);
    btn_action.set_payload(format!("global-v{version}-state-{state_idx}"));
    let mut btn_rollback: DynamicNodeSpec = DynamicNodeSpec::button(
        "Rollback Previous Version".to_string(),
        "global_wasm_rollback".to_string(),
    );
    btn_rollback
        .get_mut_style()
        .set_full_width(true)
        .set_background_hex(Some(0x334155))
        .set_color_hex(Some(0xFFFFFF));
    btn_rollback.set_payload("rollback-global".to_string());
    let mut btn_restore: DynamicNodeSpec = DynamicNodeSpec::button(
        "Return to Native Shell".to_string(),
        "global_wasm_restore".to_string(),
    );
    btn_restore
        .get_mut_style()
        .set_full_width(true)
        .set_background_hex(Some(0x0F766E))
        .set_color_hex(Some(0xFFFFFF));
    btn_restore.set_payload("restore-native".to_string());
    let mut action_row: DynamicNodeSpec = DynamicNodeSpec::column()
        .child(btn_action)
        .child(btn_rollback)
        .child(btn_restore);
    action_row
        .get_mut_style()
        .set_full_width(true)
        .set_gap(Some(10.0));
    let mut root_spec: DynamicNodeSpec = DynamicNodeSpec::column()
        .child(badge)
        .child(hero_title)
        .child(hero_sub)
        .child(action_row)
        .child(kpi_col);
    root_spec
        .get_mut_style()
        .set_full_width(true)
        .set_padding(Some(20.0))
        .set_gap(Some(14.0))
        .set_radius(Some(12.0))
        .set_background_hex(Some(if state_idx == 0 { 0xFFFFFF } else { 0xEFF6FF }))
        .set_border_width(Some(1.0))
        .set_border_hex(Some(if state_idx == 0 { 0x14B8A6 } else { 0x2563EB }));
    let mut global_comp: DynamicComponentUpdate = DynamicComponentUpdate::new(
        WASM_GLOBAL_ROOT_SLOT.to_string(),
        version,
        root_spec.clone(),
    );
    global_comp.set_allow_downgrade(true);
    global_comp.sign();
    let mut global_page: DynamicPageUpdate = DynamicPageUpdate::new(
        "/wasm-global-live".to_string(),
        format!("Global WASM v{version}"),
        version,
        root_spec,
    );
    global_page.set_allow_downgrade(true);
    global_page.sign();
    let mut bundle: DynamicUpdateBundle =
        DynamicUpdateBundle::new(format!("global-wasm-v{version}"), version);
    bundle.get_mut_components().push(global_comp);
    bundle.get_mut_pages().push(global_page);
    bundle
}

/// Builds a genuine global full-app `.wasm` binary emitting a complete `DynamicUpdateBundle` that atomically takes over the root shell.
///
/// # Arguments
///
/// - `&str` - Global release title.
/// - `u64` - Monotonic global release version.
///
/// # Returns
///
/// - `Vec<u8>` - Spec-compliant executable global `.wasm` binary bytes.
#[must_use]
pub(crate) fn build_global_app_wasm(title: &str, version: u64) -> Vec<u8> {
    let bundle_even: DynamicUpdateBundle = build_global_state_bundle(title, version, 0);
    let bundle_odd: DynamicUpdateBundle = build_global_state_bundle(title, version, 1);
    let mut builder: WasmModuleBuilder =
        WasmModuleBuilder::global_bundle(&bundle_even).with_alt_bundle(&bundle_odd);
    let _: &mut WasmModuleBuilder =
        builder.set_log_message(format!("global wasm bundle v{version} mounted natively"));
    builder.build()
}

/// Builds a faulty `.wasm` binary exercising a specific security, integrity, ABI, or sandbox trap case.
///
/// # Arguments
///
/// - `WasmFaultKind` - Specific failure case to compile into the test binary.
///
/// # Returns
///
/// - `Vec<u8>` - Crafted `.wasm` binary bytes triggering `fault`.
#[must_use]
pub(crate) fn build_faulty_wasm(fault: WasmFaultKind) -> Vec<u8> {
    match fault {
        WasmFaultKind::CorruptedMagic => b"NOT_A_VALID_WASM_BINARY".to_vec(),
        WasmFaultKind::AbiMismatch => {
            let mut builder: WasmModuleBuilder = WasmModuleBuilder::partial_spec(
                &DynamicNodeSpec::text("Incompatible ABI".to_string()),
            );
            let _: &mut WasmModuleBuilder = builder.set_abi_version(99);
            builder.build()
        }
        WasmFaultKind::MissingExport => {
            WasmModuleBuilder::partial_spec(&DynamicNodeSpec::text("Missing Export".to_string()))
                .without_render_export()
                .build()
        }
        WasmFaultKind::InfiniteLoopOutOfFuel => {
            let mut builder: WasmModuleBuilder = WasmModuleBuilder::partial_spec(
                &DynamicNodeSpec::text("Infinite Loop".to_string()),
            );
            let _: &mut WasmModuleBuilder = builder.set_fault(WasmFaultKind::InfiniteLoopOutOfFuel);
            builder.build()
        }
        WasmFaultKind::ExecutionTrap => {
            let mut builder: WasmModuleBuilder =
                WasmModuleBuilder::partial_spec(&DynamicNodeSpec::text("Trap".to_string()));
            let _: &mut WasmModuleBuilder = builder.set_fault(WasmFaultKind::ExecutionTrap);
            builder.build()
        }
        WasmFaultKind::OversizedBinary => {
            let mut big: Vec<u8> = build_partial_widget_wasm("Oversized", 1, 0xDC2626);
            big.resize(WASM_DEFAULT_MAX_BINARY_BYTES + 64, 0);
            big
        }
        _ => build_partial_widget_wasm("Fault Fixture", 1, 0x2563EB),
    }
}
