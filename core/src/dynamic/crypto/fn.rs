use super::*;

/// Compresses one 64-byte SHA-256 message block into `state` per FIPS 180-4 §6.2.2.
///
/// # Arguments
///
/// - `&mut [u32; 8]` - Mutable 256-bit SHA-256 working state.
/// - `&[u8; 64]` - Single 512-bit input message block.
fn sha256_compress_block(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut width_val: [u32; 64] = [0u32; 64];
    for (item_index, slot) in width_val.iter_mut().enumerate().take(16) {
        let base: usize = item_index * 4;
        *slot = u32::from_be_bytes([
            block[base],
            block[base + 1],
            block[base + 2],
            block[base + 3],
        ]);
    }
    for outer_index in 16..64 {
        let s0: u32 = width_val[outer_index - 15].rotate_right(7)
            ^ width_val[outer_index - 15].rotate_right(18)
            ^ (width_val[outer_index - 15] >> 3);
        let s1: u32 = width_val[outer_index - 2].rotate_right(17)
            ^ width_val[outer_index - 2].rotate_right(19)
            ^ (width_val[outer_index - 2] >> 10);
        width_val[outer_index] = width_val[outer_index - 16]
            .wrapping_add(s0)
            .wrapping_add(width_val[outer_index - 7])
            .wrapping_add(s1);
    }
    let mut alpha_val: u32 = state[0];
    let mut blue_val: u32 = state[1];
    let mut char_item: u32 = state[2];
    let mut delta_val: u32 = state[3];
    let mut event_ref: u32 = state[4];
    let mut factor_val: u32 = state[5];
    let mut green_val: u32 = state[6];
    let mut height_val: u32 = state[7];
    for step_index in 0..64 {
        let s1: u32 =
            event_ref.rotate_right(6) ^ event_ref.rotate_right(11) ^ event_ref.rotate_right(25);
        let ch: u32 = (event_ref & factor_val) ^ ((!event_ref) & green_val);
        let temp1: u32 = height_val
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(SHA256_ROUND_CONSTANTS[step_index])
            .wrapping_add(width_val[step_index]);
        let s0: u32 =
            alpha_val.rotate_right(2) ^ alpha_val.rotate_right(13) ^ alpha_val.rotate_right(22);
        let maj: u32 = (alpha_val & blue_val) ^ (alpha_val & char_item) ^ (blue_val & char_item);
        let temp2: u32 = s0.wrapping_add(maj);
        height_val = green_val;
        green_val = factor_val;
        factor_val = event_ref;
        event_ref = delta_val.wrapping_add(temp1);
        delta_val = char_item;
        char_item = blue_val;
        blue_val = alpha_val;
        alpha_val = temp1.wrapping_add(temp2);
    }
    state[0] = state[0].wrapping_add(alpha_val);
    state[1] = state[1].wrapping_add(blue_val);
    state[2] = state[2].wrapping_add(char_item);
    state[3] = state[3].wrapping_add(delta_val);
    state[4] = state[4].wrapping_add(event_ref);
    state[5] = state[5].wrapping_add(factor_val);
    state[6] = state[6].wrapping_add(green_val);
    state[7] = state[7].wrapping_add(height_val);
}

/// Computes the FIPS 180-4 SHA-256 digest of `data`.
///
/// # Arguments
///
/// - `&[u8]` - Arbitrary input byte slice.
///
/// # Returns
///
/// - `[u8; 32]` - Raw 32-byte SHA-256 digest.
#[must_use]
pub(crate) fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut state: [u32; 8] = SHA256_INITIAL_STATE;
    let mut offset: usize = 0;
    while offset + SHA256_BLOCK_BYTES <= data.len() {
        let mut block: [u8; 64] = [0u8; 64];
        block.copy_from_slice(&data[offset..offset + SHA256_BLOCK_BYTES]);
        sha256_compress_block(&mut state, &block);
        offset += SHA256_BLOCK_BYTES;
    }
    let rem: &[u8] = &data[offset..];
    let mut tail: [u8; 64] = [0u8; 64];
    tail[..rem.len()].copy_from_slice(rem);
    tail[rem.len()] = 0x80;
    let bit_len: u64 = (data.len() as u64).wrapping_mul(8);
    if rem.len() >= 56 {
        sha256_compress_block(&mut state, &tail);
        tail = [0u8; 64];
    }
    tail[56..64].copy_from_slice(&bit_len.to_be_bytes());
    sha256_compress_block(&mut state, &tail);
    let mut out: [u8; 32] = [0u8; 32];
    for (idx, word) in state.iter().enumerate() {
        let base: usize = idx * 4;
        out[base..base + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Encodes a 32-byte digest into a 64-character lowercase hexadecimal string.
///
/// # Arguments
///
/// - `&[u8; 32]` - Raw 32-byte digest.
///
/// # Returns
///
/// - `String` - Lowercase 64-character hex string.
#[must_use]
pub(crate) fn encode_sha256_hex(digest: &[u8; 32]) -> String {
    let mut buf: [u8; SHA256_HEX_LEN] = [0u8; SHA256_HEX_LEN];
    for (idx, byte) in digest.iter().copied().enumerate() {
        buf[idx * 2] = HEX_DIGITS_LOWER[(byte >> 4) as usize];
        buf[idx * 2 + 1] = HEX_DIGITS_LOWER[(byte & 0x0f) as usize];
    }
    from_utf8(&buf).unwrap_or_default().to_string()
}

/// Computes the lowercase hexadecimal SHA-256 digest of `data`.
///
/// # Arguments
///
/// - `&[u8]` - Input payload bytes.
///
/// # Returns
///
/// - `String` - 64-character lowercase SHA-256 hex string.
#[must_use]
pub(crate) fn sha256_hex(data: &[u8]) -> String {
    let digest: [u8; 32] = sha256_bytes(data);
    encode_sha256_hex(&digest)
}

/// Validates whether `candidate` is a canonical 64-character lowercase hexadecimal SHA-256 digest.
///
/// # Arguments
///
/// - `&str` - Candidate digest string.
///
/// # Returns
///
/// - `bool` - `true` when `candidate` is strictly 64 lowercase hex characters.
#[must_use]
pub(crate) fn is_valid_sha256_hex(candidate: &str) -> bool {
    if candidate.len() != SHA256_HEX_LEN {
        return false;
    }
    candidate.bytes().all(|blue_val: u8| {
        blue_val.is_ascii_digit() || (ASCII_HEX_LOWER_A..=ASCII_HEX_LOWER_F).contains(&blue_val)
    })
}

/// Computes the RFC 2104 / RFC 4231 HMAC-SHA256 authentication code over `data` with `key`.
///
/// # Arguments
///
/// - `&[u8]` - Secret key bytes.
/// - `&[u8]` - Message payload bytes.
///
/// # Returns
///
/// - `[u8; 32]` - Raw 32-byte HMAC-SHA256 tag.
#[must_use]
pub(crate) fn hmac_sha256_bytes(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut key_block: [u8; 64] = [0u8; 64];
    if key.len() > SHA256_BLOCK_BYTES {
        let hashed_key: [u8; 32] = sha256_bytes(key);
        key_block[..SHA256_DIGEST_BYTES].copy_from_slice(&hashed_key);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner_input: Vec<u8> = Vec::with_capacity(SHA256_BLOCK_BYTES + data.len());
    for byte in key_block.iter().copied() {
        inner_input.push(byte ^ HMAC_IPAD_BYTE);
    }
    inner_input.extend_from_slice(data);
    let inner_digest: [u8; 32] = sha256_bytes(&inner_input);
    let mut outer_input: [u8; 96] = [0u8; 96];
    for idx in 0..SHA256_BLOCK_BYTES {
        outer_input[idx] = key_block[idx] ^ HMAC_OPAD_BYTE;
    }
    outer_input[SHA256_BLOCK_BYTES..96].copy_from_slice(&inner_digest);
    sha256_bytes(&outer_input)
}

/// Computes the lowercase hexadecimal HMAC-SHA256 tag over `data` with `key`.
///
/// # Arguments
///
/// - `&[u8]` - Secret key bytes.
/// - `&[u8]` - Message payload bytes.
///
/// # Returns
///
/// - `String` - 64-character lowercase hexadecimal HMAC-SHA256 digest.
#[must_use]
pub(crate) fn hmac_sha256_hex(key: &[u8], data: &[u8]) -> String {
    let tag: [u8; 32] = hmac_sha256_bytes(key, data);
    encode_sha256_hex(&tag)
}

/// Compares two byte slices in constant time without short-circuiting on mismatched bytes.
///
/// # Arguments
///
/// - `&[u8]` - Left byte slice.
/// - `&[u8]` - Right byte slice.
///
/// # Returns
///
/// - `bool` - `true` only when lengths and every byte match.
#[must_use]
pub(crate) fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    let max_len: usize = left.len().max(right.len());
    let mut diff: u8 = if left.len() == right.len() { 0 } else { 1 };
    for idx in 0..max_len {
        let alpha_val: u8 = left.get(idx).copied().unwrap_or(0);
        let blue_val: u8 = right.get(idx).copied().unwrap_or(0);
        diff |= alpha_val ^ blue_val;
    }
    diff == 0
}

/// Signs canonical release manifest bytes using HMAC-SHA256 with the `euv-hmac-sha256-v1:` prefix.
///
/// # Arguments
///
/// - `&[u8]` - Canonical serialized payload bytes.
/// - `&[u8]` - Signing secret key bytes.
///
/// # Returns
///
/// - `String` - Formatted signature string.
#[must_use]
pub(crate) fn sign_release_payload(canonical_payload: &[u8], signing_key: &[u8]) -> String {
    let hex_tag: String = hmac_sha256_hex(signing_key, canonical_payload);
    format!("{RELEASE_SIGNATURE_PREFIX}{hex_tag}")
}

/// Verifies a formatted HMAC-SHA256 release signature in constant time.
///
/// # Arguments
///
/// - `&[u8]` - Canonical serialized payload bytes.
/// - `&str` - Signature string to verify.
/// - `&[u8]` - Trusted verification key bytes.
///
/// # Returns
///
/// - `bool` - `true` when the signature matches `canonical_payload` under `verify_key`.
#[must_use]
pub(crate) fn verify_release_signature(
    canonical_payload: &[u8],
    signature: &str,
    verify_key: &[u8],
) -> bool {
    let Some(provided_hex) = signature.strip_prefix(RELEASE_SIGNATURE_PREFIX) else {
        return false;
    };
    if !is_valid_sha256_hex(provided_hex) {
        return false;
    }
    let expected_hex: String = hmac_sha256_hex(verify_key, canonical_payload);
    constant_time_eq(expected_hex.as_bytes(), provided_hex.as_bytes())
}
