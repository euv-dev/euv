use super::*;

/// Executes one RFC 8439 §2.1 ChaCha20 quarter-round over indices `(a, b, c, d)` of `state`.
///
/// # Arguments
///
/// - `&mut [u32; 16]` - Mutable 16-word ChaCha20 working state.
/// - `(usize, usize, usize, usize)` - Four word indices `(a, b, c, d)`.
#[inline(always)]
fn chacha20_quarter_round(state: &mut [u32; 16], idx: (usize, usize, usize, usize)) {
    let (a, b, c, d): (usize, usize, usize, usize) = idx;
    state[a] = state[a].wrapping_add(state[b]);
    state[d] = (state[d] ^ state[a]).rotate_left(16);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_left(12);
    state[a] = state[a].wrapping_add(state[b]);
    state[d] = (state[d] ^ state[a]).rotate_left(8);
    state[c] = state[c].wrapping_add(state[d]);
    state[b] = (state[b] ^ state[c]).rotate_left(7);
}

/// Computes a single 64-byte RFC 8439 §2.3 ChaCha20 keystream block for `(key, counter, nonce)`.
///
/// # Arguments
///
/// - `&[u8; 32]` - 256-bit secret key.
/// - `u32` - 32-bit block counter.
/// - `&[u8; 12]` - 96-bit unique nonce.
///
/// # Returns
///
/// - `[u8; 64]` - 64-byte pseudorandom keystream block.
#[must_use]
pub(crate) fn chacha20_block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let mut initial: [u32; 16] = [0; 16];
    initial[0] = CHACHA20_CONSTANTS[0];
    initial[1] = CHACHA20_CONSTANTS[1];
    initial[2] = CHACHA20_CONSTANTS[2];
    initial[3] = CHACHA20_CONSTANTS[3];
    for word_idx in 0..8usize {
        let base: usize = word_idx * 4;
        initial[4 + word_idx] =
            u32::from_le_bytes([key[base], key[base + 1], key[base + 2], key[base + 3]]);
    }
    initial[12] = counter;
    for word_idx in 0..3usize {
        let base: usize = word_idx * 4;
        initial[13 + word_idx] = u32::from_le_bytes([
            nonce[base],
            nonce[base + 1],
            nonce[base + 2],
            nonce[base + 3],
        ]);
    }
    let mut working: [u32; 16] = initial;
    for _ in 0..10usize {
        chacha20_quarter_round(&mut working, (0, 4, 8, 12));
        chacha20_quarter_round(&mut working, (1, 5, 9, 13));
        chacha20_quarter_round(&mut working, (2, 6, 10, 14));
        chacha20_quarter_round(&mut working, (3, 7, 11, 15));
        chacha20_quarter_round(&mut working, (0, 5, 10, 15));
        chacha20_quarter_round(&mut working, (1, 6, 11, 12));
        chacha20_quarter_round(&mut working, (2, 7, 8, 13));
        chacha20_quarter_round(&mut working, (3, 4, 9, 14));
    }
    let mut out: [u8; 64] = [0; 64];
    for idx in 0..16usize {
        let sum: u32 = working[idx].wrapping_add(initial[idx]);
        let base: usize = idx * 4;
        out[base..base + 4].copy_from_slice(&sum.to_le_bytes());
    }
    out
}

/// Applies the RFC 8439 §2.4 ChaCha20 XOR stream cipher in-place over `data`.
///
/// # Arguments
///
/// - `&[u8; 32]` - 256-bit secret key.
/// - `u32` - Starting 32-bit block counter.
/// - `&[u8; 12]` - 96-bit unique nonce.
/// - `&mut [u8]` - In-place plaintext or ciphertext buffer.
pub(crate) fn chacha20_xor_stream(
    key: &[u8; 32],
    initial_counter: u32,
    nonce: &[u8; 12],
    data: &mut [u8],
) {
    let mut counter: u32 = initial_counter;
    let mut offset: usize = 0;
    while offset < data.len() {
        let block: [u8; 64] = chacha20_block(key, counter, nonce);
        let take: usize = (data.len() - offset).min(64);
        for idx in 0..take {
            data[offset + idx] ^= block[idx];
        }
        offset += take;
        counter = counter.wrapping_add(1);
    }
}

/// Computes the RFC 2104 HMAC-SHA256 message authentication code of `data` under `key`.
///
/// # Arguments
///
/// - `&[u8]` - Secret MAC key of arbitrary length.
/// - `&[u8]` - Authenticated message bytes.
///
/// # Returns
///
/// - `[u8; 32]` - 256-bit HMAC-SHA256 tag.
#[must_use]
pub(crate) fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    let mut key_block: [u8; HMAC_SHA256_BLOCK_BYTES] = [0; HMAC_SHA256_BLOCK_BYTES];
    if key.len() > HMAC_SHA256_BLOCK_BYTES {
        let hashed: [u8; 32] = sha256_bytes(key);
        key_block[..32].copy_from_slice(&hashed);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }
    let mut inner: Vec<u8> = Vec::with_capacity(HMAC_SHA256_BLOCK_BYTES + data.len());
    for byte in key_block {
        inner.push(byte ^ SECURE_HMAC_IPAD_BYTE);
    }
    inner.extend_from_slice(data);
    let inner_digest: [u8; 32] = sha256_bytes(&inner);
    let mut outer: [u8; HMAC_SHA256_BLOCK_BYTES + 32] = [0; HMAC_SHA256_BLOCK_BYTES + 32];
    for (idx, byte) in key_block.iter().copied().enumerate() {
        outer[idx] = byte ^ SECURE_HMAC_OPAD_BYTE;
    }
    outer[HMAC_SHA256_BLOCK_BYTES..].copy_from_slice(&inner_digest);
    sha256_bytes(&outer)
}

/// Compares two 32-byte MAC tags in constant time without secret-dependent early exits.
///
/// # Arguments
///
/// - `&[u8; 32]` - Expected MAC tag.
/// - `&[u8; 32]` - Observed MAC tag.
///
/// # Returns
///
/// - `bool` - `true` when all 32 bytes are identical.
#[must_use]
pub(crate) fn constant_time_eq_32(lhs: &[u8; 32], rhs: &[u8; 32]) -> bool {
    let mut diff: u8 = 0;
    for idx in 0..32usize {
        diff |= lhs[idx] ^ rhs[idx];
    }
    diff == 0
}

/// Derives independent ChaCha20 encryption and HMAC-SHA256 authentication subkeys bound to `namespace`.
///
/// # Arguments
///
/// - `&[u8; 32]` - Root 256-bit master secret.
/// - `&str` - Vault namespace identifier.
///
/// # Returns
///
/// - `([u8; 32], [u8; 32])` - Pair `(enc_key, mac_key)`.
#[must_use]
pub(crate) fn derive_secure_key_pair(master: &[u8; 32], namespace: &str) -> ([u8; 32], [u8; 32]) {
    let mut enc_msg: Vec<u8> = Vec::with_capacity(SECURE_DOMAIN_ENC.len() + namespace.len());
    enc_msg.extend_from_slice(SECURE_DOMAIN_ENC);
    enc_msg.extend_from_slice(namespace.as_bytes());
    let enc_key: [u8; 32] = hmac_sha256(master, &enc_msg);
    let mut mac_msg: Vec<u8> = Vec::with_capacity(SECURE_DOMAIN_MAC.len() + namespace.len());
    mac_msg.extend_from_slice(SECURE_DOMAIN_MAC);
    mac_msg.extend_from_slice(namespace.as_bytes());
    let mac_key: [u8; 32] = hmac_sha256(master, &mac_msg);
    (enc_key, mac_key)
}

/// Stretches a UTF-8 passphrase and namespace into a 256-bit master key via iterated HMAC-SHA256.
///
/// # Arguments
///
/// - `&str` - Passphrase secret.
/// - `&str` - Vault namespace salt.
///
/// # Returns
///
/// - `[u8; 32]` - Derived 256-bit master key.
#[must_use]
pub(crate) fn derive_passphrase_master_key(passphrase: &str, namespace: &str) -> [u8; 32] {
    let mut salt: Vec<u8> = Vec::with_capacity(SECURE_DOMAIN_KDF.len() + namespace.len() + 4);
    salt.extend_from_slice(SECURE_DOMAIN_KDF);
    salt.extend_from_slice(namespace.as_bytes());
    salt.extend_from_slice(&1_u32.to_be_bytes());
    let mut u_cur: [u8; 32] = hmac_sha256(passphrase.as_bytes(), &salt);
    let mut acc: [u8; 32] = u_cur;
    for _ in 1..SECURE_STORAGE_PBKDF_ROUNDS {
        u_cur = hmac_sha256(passphrase.as_bytes(), &u_cur);
        for idx in 0..32usize {
            acc[idx] ^= u_cur[idx];
        }
    }
    acc
}

/// Computes the authenticated Encrypt-then-MAC tag over `(namespace, key, nonce, ciphertext)`.
///
/// # Arguments
///
/// - `&[u8; 32]` - Authentication subkey.
/// - `&str` - Vault namespace.
/// - `&str` - Entry key name.
/// - `&[u8; 12]` - Entry 96-bit nonce.
/// - `&[u8]` - Encrypted ciphertext slice.
///
/// # Returns
///
/// - `[u8; 32]` - 256-bit HMAC-SHA256 authentication tag.
#[must_use]
pub(crate) fn compute_entry_mac(
    mac_key: &[u8; 32],
    namespace: &str,
    key: &str,
    nonce: &[u8; 12],
    ciphertext: &[u8],
) -> [u8; 32] {
    let mut mac_buf: Vec<u8> =
        Vec::with_capacity(21 + namespace.len() + key.len() + ciphertext.len());
    mac_buf.extend_from_slice(&SECURE_STORAGE_MAGIC);
    mac_buf.push(SECURE_STORAGE_VERSION);
    mac_buf.extend_from_slice(nonce);
    mac_buf.extend_from_slice(&(namespace.len() as u32).to_le_bytes());
    mac_buf.extend_from_slice(namespace.as_bytes());
    mac_buf.extend_from_slice(&(key.len() as u32).to_le_bytes());
    mac_buf.extend_from_slice(key.as_bytes());
    mac_buf.extend_from_slice(&(ciphertext.len() as u32).to_le_bytes());
    mac_buf.extend_from_slice(ciphertext);
    hmac_sha256(mac_key, &mac_buf)
}
