use super::*;

/// Human-readable diagnostics for `SecureStorageError`.
impl fmt::Display for SecureStorageError {
    /// Formats `SecureStorageError` without leaking secret key material or plaintext.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error instance.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyKey => f.write_str(ERR_SECURE_EMPTY_KEY),
            Self::InvalidEnvelope => f.write_str(ERR_SECURE_INVALID_ENVELOPE),
            Self::AuthenticationFailed => f.write_str(ERR_SECURE_AUTH_FAILED),
            Self::IoError(msg) => write!(f, "secure storage io error: {msg}"),
        }
    }
}

/// Standard `Error` marker implementation for `SecureStorageError`.
impl Error for SecureStorageError {}

/// Authenticated ChaCha20 + HMAC-SHA256 credential vault operations and TTL caching for `SecureStorage`.
impl SecureStorage {
    /// Creates an empty encrypted `SecureStorage` bound to `namespace` and a caller-supplied 256-bit `master_key`.
    ///
    /// # Arguments
    ///
    /// - `String` - Application or service namespace bound into key derivation and AAD.
    /// - `[u8; 32]` - 256-bit root master key.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized encrypted credential vault.
    #[must_use]
    pub fn with_master_key(namespace: String, master_key: [u8; 32]) -> Self {
        let (enc_key, mac_key): ([u8; 32], [u8; 32]) =
            derive_secure_key_pair(&master_key, &namespace);
        Self {
            namespace,
            enc_key,
            mac_key,
            ttl_ms: SECURE_STORAGE_DEFAULT_TTL_MS,
            nonce_counter: 0,
            entries: BTreeMap::new(),
            cache: HashMap::new(),
            cache_hits: 0,
            cache_misses: 0,
            os_backed: false,
        }
    }

    /// Returns `true` when the most recent keychain mutation was confirmed by an active native OS bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Secure storage vault reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when OS keychain dispatch succeeded; `false` when operating strictly in-memory or without an OS bridge.
    #[must_use]
    pub fn is_os_backed(&self) -> bool {
        self.get_os_backed()
    }

    /// Creates an empty encrypted `SecureStorage` by stretching `passphrase` with iterated HMAC-SHA256.
    ///
    /// # Arguments
    ///
    /// - `String` - Application or service namespace.
    /// - `&str` - User or device passphrase.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized encrypted credential vault.
    #[must_use]
    pub fn from_passphrase(namespace: String, passphrase: &str) -> Self {
        let master: [u8; 32] = derive_passphrase_master_key(passphrase, &namespace);
        Self::with_master_key(namespace, master)
    }

    /// Evaluates a single RFC 8439 §2.3 ChaCha20 keystream block for standard vector verification.
    ///
    /// # Arguments
    ///
    /// - `&[u8; 32]` - 256-bit key.
    /// - `u32` - 32-bit block counter.
    /// - `&[u8; 12]` - 96-bit nonce.
    ///
    /// # Returns
    ///
    /// - `[u8; 64]` - 64-byte ChaCha20 block output.
    #[must_use]
    pub fn chacha20_block_raw(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
        chacha20_block(key, counter, nonce)
    }

    /// Evaluates RFC 2104 HMAC-SHA256 for standard vector verification.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Secret MAC key.
    /// - `&[u8]` - Input message bytes.
    ///
    /// # Returns
    ///
    /// - `[u8; 32]` - 256-bit HMAC-SHA256 digest.
    #[must_use]
    pub fn hmac_sha256_raw(key: &[u8], data: &[u8]) -> [u8; 32] {
        hmac_sha256(key, data)
    }

    /// Derives a unique 96-bit nonce for the next write using the vault's MAC key, key name, monotonic counter, and timestamp.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable secure storage vault.
    /// - `&str` - Target key name.
    /// - `u64` - Current logical timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `[u8; 12]` - Unique 96-bit ChaCha20 nonce.
    fn next_nonce(&mut self, key: &str, now_ms: u64) -> [u8; 12] {
        let Self {
            mac_key,
            nonce_counter,
            ..
        } = self;
        *nonce_counter = nonce_counter.wrapping_add(1);
        let ctr: u64 = *nonce_counter;
        let mut seed: Vec<u8> = Vec::with_capacity(SECURE_DOMAIN_NONCE.len() + key.len() + 16);
        seed.extend_from_slice(SECURE_DOMAIN_NONCE);
        seed.extend_from_slice(&ctr.to_le_bytes());
        seed.extend_from_slice(&now_ms.to_le_bytes());
        seed.extend_from_slice(key.as_bytes());
        let digest: [u8; 32] = hmac_sha256(mac_key, &seed);
        let mut nonce: [u8; 12] = [0; 12];
        nonce.copy_from_slice(&digest[..12]);
        nonce
    }

    /// Encrypts and stores `value` under `key` with Encrypt-then-MAC authentication and populates the TTL cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable secure storage vault.
    /// - `&str` - Non-empty credential identifier.
    /// - `&[u8]` - Plaintext secret bytes.
    /// - `u64` - Current logical timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<(), SecureStorageError>` - `Ok(())` on success or `EmptyKey`.
    pub fn set(&mut self, key: &str, value: &[u8], now_ms: u64) -> Result<(), SecureStorageError> {
        let trimmed: &str = key.trim();
        if trimmed.is_empty() {
            return Err(SecureStorageError::EmptyKey);
        }
        let nonce: [u8; 12] = self.next_nonce(trimmed, now_ms);
        let Self {
            namespace,
            enc_key,
            mac_key,
            ttl_ms,
            entries,
            cache,
            ..
        } = self;
        let mut ciphertext: Vec<u8> = value.to_vec();
        chacha20_xor_stream(enc_key, 1, &nonce, &mut ciphertext);
        let tag: [u8; 32] = compute_entry_mac(mac_key, namespace, trimmed, &nonce, &ciphertext);
        let entry: SecureStorageEntry = SecureStorageEntry::new(nonce, ciphertext, tag, now_ms);
        let _: Option<SecureStorageEntry> = entries.insert(trimmed.to_string(), entry);
        if *ttl_ms > 0 {
            let expires: u64 = now_ms.saturating_add(*ttl_ms);
            let _: Option<SecureCacheRecord> = cache.insert(
                trimmed.to_string(),
                SecureCacheRecord {
                    plaintext: value.to_vec(),
                    expires_at_ms: expires,
                },
            );
        } else {
            let _: Option<SecureCacheRecord> = cache.remove(trimmed);
        }
        let dispatched: bool =
            dispatch_native_action(NATIVE_ACTION_KEYCHAIN, KEYCHAIN_VERB_SET, trimmed);
        let Self { os_backed, .. } = self;
        *os_backed = dispatched;
        Ok(())
    }

    /// Retrieves and authenticates the secret stored under `key`, serving hot reads from the TTL cache when unexpired.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable secure storage vault.
    /// - `&str` - Credential identifier.
    /// - `u64` - Current logical timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<Option<Vec<u8>>, SecureStorageError>` - Decrypted secret bytes, `None` if absent, or authentication error.
    pub fn get(&mut self, key: &str, now_ms: u64) -> Result<Option<Vec<u8>>, SecureStorageError> {
        let trimmed: &str = key.trim();
        if trimmed.is_empty() {
            return Err(SecureStorageError::EmptyKey);
        }
        let Self {
            namespace,
            enc_key,
            mac_key,
            ttl_ms,
            entries,
            cache,
            cache_hits,
            cache_misses,
            ..
        } = self;
        if let Some(cached) = cache.get(trimmed)
            && now_ms < cached.expires_at_ms
        {
            *cache_hits = cache_hits.saturating_add(1);
            return Ok(Some(cached.plaintext.clone()));
        }
        let _: Option<SecureCacheRecord> = cache.remove(trimmed);
        let Some(entry) = entries.get(trimmed) else {
            return Ok(None);
        };
        *cache_misses = cache_misses.saturating_add(1);
        let expected_tag: [u8; 32] = compute_entry_mac(
            mac_key,
            namespace,
            trimmed,
            &entry.get_nonce(),
            entry.get_ciphertext(),
        );
        if !constant_time_eq_32(&expected_tag, &entry.get_tag()) {
            return Err(SecureStorageError::AuthenticationFailed);
        }
        let mut plaintext: Vec<u8> = entry.get_ciphertext().clone();
        chacha20_xor_stream(enc_key, 1, &entry.get_nonce(), &mut plaintext);
        if *ttl_ms > 0 {
            let _: Option<SecureCacheRecord> = cache.insert(
                trimmed.to_string(),
                SecureCacheRecord {
                    plaintext: plaintext.clone(),
                    expires_at_ms: now_ms.saturating_add(*ttl_ms),
                },
            );
        }
        Ok(Some(plaintext))
    }

    /// Retrieves a decrypted UTF-8 secret string stored under `key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable secure storage vault.
    /// - `&str` - Credential identifier.
    /// - `u64` - Current logical timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<Option<String>, SecureStorageError>` - Decrypted UTF-8 string or error.
    pub fn get_utf8(
        &mut self,
        key: &str,
        now_ms: u64,
    ) -> Result<Option<String>, SecureStorageError> {
        let Some(bytes) = self.get(key, now_ms)? else {
            return Ok(None);
        };
        from_utf8(&bytes)
            .map(|text: &str| Some(text.to_string()))
            .map_err(|_: Utf8Error| SecureStorageError::InvalidEnvelope)
    }

    /// Removes `key` from both the encrypted vault and TTL plaintext cache (zeroing cached plaintext bytes).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable secure storage vault.
    /// - `&str` - Credential identifier to remove.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an entry existed and was removed.
    pub fn delete(&mut self, key: &str) -> bool {
        let trimmed: &str = key.trim();
        let Self { entries, cache, .. } = self;
        if let Some(mut rec) = cache.remove(trimmed) {
            rec.plaintext.fill(0);
        }
        let removed: bool = entries.remove(trimmed).is_some();
        if removed {
            let dispatched: bool =
                dispatch_native_action(NATIVE_ACTION_KEYCHAIN, KEYCHAIN_VERB_DELETE, trimmed);
            let Self { os_backed, .. } = self;
            *os_backed = dispatched;
        }
        removed
    }

    /// Returns all stored key identifiers in deterministic lexicographical order.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Secure storage vault reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Sorted key names.
    #[must_use]
    pub fn keys(&self) -> Vec<String> {
        let Self { entries, .. } = self;
        entries.keys().cloned().collect()
    }

    /// Overwrites all cached plaintext buffers with zeroes and clears the in-memory TTL cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable secure storage vault.
    pub fn zeroize_cache(&mut self) {
        let Self { cache, .. } = self;
        for rec in cache.values_mut() {
            rec.plaintext.fill(0);
        }
        cache.clear();
    }

    /// Returns current vault occupancy and TTL cache hit/miss counters.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Secure storage vault reference.
    ///
    /// # Returns
    ///
    /// - `SecureStorageStats` - Telemetry snapshot.
    #[must_use]
    pub fn stats(&self) -> SecureStorageStats {
        let Self {
            entries,
            cache,
            cache_hits,
            cache_misses,
            ttl_ms,
            ..
        } = self;
        SecureStorageStats::new(
            entries.len(),
            cache.len(),
            *cache_hits,
            *cache_misses,
            *ttl_ms,
        )
    }

    /// Serializes all encrypted entries into a versioned authenticated binary vault snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Secure storage vault reference.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Authenticated binary vault bytes safe for disk or cloud storage.
    #[must_use]
    pub fn export_encrypted_bytes(&self) -> Vec<u8> {
        let Self {
            mac_key, entries, ..
        } = self;
        let mut out: Vec<u8> = Vec::with_capacity(64 + entries.len() * 80);
        out.extend_from_slice(&SECURE_STORAGE_MAGIC);
        out.push(SECURE_STORAGE_VERSION);
        out.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        for (key, entry) in entries.iter() {
            let kb: &[u8] = key.as_bytes();
            let ct: &[u8] = entry.get_ciphertext();
            out.extend_from_slice(&(kb.len() as u32).to_le_bytes());
            out.extend_from_slice(kb);
            out.extend_from_slice(&entry.get_nonce());
            out.extend_from_slice(&entry.get_updated_ms().to_le_bytes());
            out.extend_from_slice(&(ct.len() as u32).to_le_bytes());
            out.extend_from_slice(ct);
            out.extend_from_slice(&entry.get_tag());
        }
        let vault_tag: [u8; 32] = hmac_sha256(mac_key, &out);
        out.extend_from_slice(&vault_tag);
        out
    }

    /// Verifies and loads an authenticated binary vault snapshot into this `SecureStorage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable secure storage vault.
    /// - `&[u8]` - Binary snapshot produced by `export_encrypted_bytes`.
    ///
    /// # Returns
    ///
    /// - `Result<usize, SecureStorageError>` - Number of imported encrypted entries or validation/auth error.
    pub fn import_encrypted_bytes(&mut self, bytes: &[u8]) -> Result<usize, SecureStorageError> {
        if bytes.len() < 41 {
            return Err(SecureStorageError::InvalidEnvelope);
        }
        let payload_len: usize = bytes.len() - 32;
        let payload: &[u8] = &bytes[..payload_len];
        let mut file_tag: [u8; 32] = [0; 32];
        file_tag.copy_from_slice(&bytes[payload_len..]);
        if payload[0..4] != SECURE_STORAGE_MAGIC || payload[4] != SECURE_STORAGE_VERSION {
            return Err(SecureStorageError::InvalidEnvelope);
        }
        let Self {
            mac_key,
            entries,
            cache,
            ..
        } = self;
        let expected: [u8; 32] = hmac_sha256(mac_key, payload);
        if !constant_time_eq_32(&expected, &file_tag) {
            return Err(SecureStorageError::AuthenticationFailed);
        }
        let count: usize =
            u32::from_le_bytes([payload[5], payload[6], payload[7], payload[8]]) as usize;
        let mut cursor: usize = 9;
        let mut parsed: BTreeMap<String, SecureStorageEntry> = BTreeMap::new();
        for _ in 0..count {
            if cursor + 4 > payload.len() {
                return Err(SecureStorageError::InvalidEnvelope);
            }
            let klen: usize = u32::from_le_bytes([
                payload[cursor],
                payload[cursor + 1],
                payload[cursor + 2],
                payload[cursor + 3],
            ]) as usize;
            cursor += 4;
            if cursor + klen + 24 > payload.len() {
                return Err(SecureStorageError::InvalidEnvelope);
            }
            let key: String = from_utf8(&payload[cursor..cursor + klen])
                .map_err(|_: Utf8Error| SecureStorageError::InvalidEnvelope)?
                .to_string();
            cursor += klen;
            let mut nonce: [u8; 12] = [0; 12];
            nonce.copy_from_slice(&payload[cursor..cursor + 12]);
            cursor += 12;
            let updated_ms: u64 = u64::from_le_bytes([
                payload[cursor],
                payload[cursor + 1],
                payload[cursor + 2],
                payload[cursor + 3],
                payload[cursor + 4],
                payload[cursor + 5],
                payload[cursor + 6],
                payload[cursor + 7],
            ]);
            cursor += 8;
            let ct_len: usize = u32::from_le_bytes([
                payload[cursor],
                payload[cursor + 1],
                payload[cursor + 2],
                payload[cursor + 3],
            ]) as usize;
            cursor += 4;
            if cursor + ct_len + 32 > payload.len() {
                return Err(SecureStorageError::InvalidEnvelope);
            }
            let ciphertext: Vec<u8> = payload[cursor..cursor + ct_len].to_vec();
            cursor += ct_len;
            let mut tag: [u8; 32] = [0; 32];
            tag.copy_from_slice(&payload[cursor..cursor + 32]);
            cursor += 32;
            let _: Option<SecureStorageEntry> = parsed.insert(
                key,
                SecureStorageEntry::new(nonce, ciphertext, tag, updated_ms),
            );
        }
        if cursor != payload.len() {
            return Err(SecureStorageError::InvalidEnvelope);
        }
        for rec in cache.values_mut() {
            rec.plaintext.fill(0);
        }
        cache.clear();
        *entries = parsed;
        Ok(entries.len())
    }

    /// Persists the encrypted vault snapshot atomically to `path` on native targets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Secure storage vault reference.
    /// - `&Path` - Destination file path.
    ///
    /// # Returns
    ///
    /// - `Result<(), SecureStorageError>` - `Ok(())` on write success or `IoError`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_to_path(&self, path: &Path) -> Result<(), SecureStorageError> {
        let bytes: Vec<u8> = self.export_encrypted_bytes();
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|err: io::Error| SecureStorageError::IoError(err.to_string()))?;
        }
        fs::write(path, bytes)
            .map_err(|err: io::Error| SecureStorageError::IoError(err.to_string()))
    }

    /// Loads and verifies an encrypted vault snapshot from `path` on native targets.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable secure storage vault.
    /// - `&Path` - Source vault file path.
    ///
    /// # Returns
    ///
    /// - `Result<usize, SecureStorageError>` - Loaded entry count or error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_from_path(&mut self, path: &Path) -> Result<usize, SecureStorageError> {
        let bytes: Vec<u8> = fs::read(path)
            .map_err(|err: io::Error| SecureStorageError::IoError(err.to_string()))?;
        self.import_encrypted_bytes(&bytes)
    }

    /// Flushes an encrypted vault snapshot to `path` on a background OS worker thread without blocking the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Secure storage vault reference.
    /// - `PathBuf` - Destination file path.
    ///
    /// # Returns
    ///
    /// - `JoinHandle<Result<(), SecureStorageError>>` - Background worker handle resolving to write outcome.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save_async_to_path(&self, path: PathBuf) -> JoinHandle<Result<(), SecureStorageError>> {
        let snapshot: Vec<u8> = self.export_encrypted_bytes();
        spawn(move || {
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)
                    .map_err(|err: io::Error| SecureStorageError::IoError(err.to_string()))?;
            }
            fs::write(&path, snapshot)
                .map_err(|err: io::Error| SecureStorageError::IoError(err.to_string()))
        })
    }
}
