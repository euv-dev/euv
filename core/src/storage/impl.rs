use super::*;

/// Unified cross-platform key-value persistence operations on `KeyValueStore`.
impl KeyValueStore {
    /// Opens or creates the platform-default persistent key-value store for `namespace`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Application or module namespace isolating stored keys.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-use cross-platform key-value store.
    #[must_use]
    pub fn platform_default(namespace: &str) -> Self {
        let safe_ns: String = sanitize_kv_namespace(namespace);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir: PathBuf = resolve_platform_kv_dir();
            Self::with_dir(&safe_ns, dir)
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let initial: HashMap<String, String> = load_kv_entries_from_web(&safe_ns);
            Self {
                namespace: safe_ns,
                file_path: None,
                use_platform_backend: true,
                entries: Arc::new(RwLock::new(initial)),
            }
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let initial: HashMap<String, String> =
                GuestSdkHost::guest_storage_hydrate_namespace(&safe_ns);
            Self {
                namespace: safe_ns,
                file_path: None,
                use_platform_backend: true,
                entries: Arc::new(RwLock::new(initial)),
            }
        }
    }

    /// Opens or creates a persistent platform-default key-value store for `namespace` (alias for `platform_default`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Application or module namespace isolating stored keys.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-use persistent cross-platform key-value store.
    #[must_use]
    pub fn persistent(namespace: &str) -> Self {
        Self::platform_default(namespace)
    }

    /// Creates an isolated in-memory key-value store with no disk or browser side effects.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical namespace label.
    ///
    /// # Returns
    ///
    /// - `Self` - Ephemeral in-memory store.
    #[must_use]
    pub fn in_memory(namespace: &str) -> Self {
        Self {
            namespace: sanitize_kv_namespace(namespace),
            file_path: None,
            use_platform_backend: false,
            entries: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Opens a key-value store backed by `<dir>/<namespace>.json` on native platforms and the namespaced platform backend on WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical namespace label.
    /// - `P` - Target directory path (used on native platforms; mapped to platform persistence on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `Self` - Persistent key-value store.
    #[must_use]
    pub fn with_dir<P>(namespace: &str, dir: P) -> Self
    where
        P: Into<PathBuf>,
    {
        let safe_ns: String = sanitize_kv_namespace(namespace);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path: PathBuf = dir.into().join(format!("{safe_ns}.{KV_STORE_FILE_EXT}"));
            let initial: HashMap<String, String> = load_kv_entries_from_file(&path);
            Self {
                namespace: safe_ns,
                file_path: Some(path),
                use_platform_backend: false,
                entries: Arc::new(RwLock::new(initial)),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: PathBuf = dir.into();
            Self::platform_default(&safe_ns)
        }
    }

    /// Returns the sanitized namespace identifier for this store.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Sanitized namespace string.
    #[must_use]
    pub fn namespace(&self) -> &str {
        let Self { namespace, .. } = self;
        namespace.as_str()
    }

    /// Returns the native backing JSON file path when disk persistence is enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `Option<&Path>` - Backing file path, or `None` for in-memory / browser stores.
    #[must_use]
    pub fn storage_path(&self) -> Option<&Path> {
        let Self { file_path, .. } = self;
        file_path.as_deref()
    }

    /// Reads the stored string value for `key`, if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Lookup key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<String> {
        let Self {
            namespace,
            use_platform_backend,
            entries,
            ..
        } = self;
        let cached: Option<String> = safe_rwlock_read(entries).and_then(
            |guard: RwLockReadGuard<'_, HashMap<String, String>>| guard.get(key).cloned(),
        );
        if cached.is_some() {
            return cached;
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            if *use_platform_backend {
                let full_key: String = format!("{namespace}:{key}");
                if let Some(found) =
                    GuestSdkHost::guest_storage_get_with(&full_key, GuestSdkHost::host_storage_op)
                {
                    if let Some(mut guard) = safe_rwlock_write(entries) {
                        let _: Option<String> = guard.insert(key.to_string(), found.clone());
                    }
                    return Some(found);
                }
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: (&str, bool) = (namespace.as_str(), *use_platform_backend);
        }
        None
    }

    /// Inserts or updates `key` with `value` and persists to the active platform backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Entry key.
    /// - `&str` - UTF-8 string value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the update and any backing persistence succeeded.
    pub fn set(&self, key: &str, value: &str) -> bool {
        let Self {
            namespace,
            file_path,
            use_platform_backend,
            entries,
        } = self;
        let snapshot: HashMap<String, String> = {
            let Some(mut guard) = safe_rwlock_write(entries) else {
                return false;
            };
            let _: Option<String> = guard.insert(key.to_string(), value.to_string());
            guard.clone()
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: (&str, bool) = (namespace.as_str(), *use_platform_backend);
            if let Some(path) = file_path {
                return save_kv_entries_to_file(path, &snapshot);
            }
            true
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let _: (&Option<PathBuf>, &HashMap<String, String>) = (file_path, &snapshot);
            if *use_platform_backend && let Some(storage) = browser_local_storage() {
                let full_key: String = format!("{}{key}", web_kv_prefix(namespace));
                let _: Result<(), JsValue> = storage.set_item(&full_key, value);
            }
            true
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Option<PathBuf>, &HashMap<String, String>) = (file_path, &snapshot);
            if *use_platform_backend {
                let full_key: String = format!("{namespace}:{key}");
                let _: u64 = GuestSdkHost::guest_storage_set_with(
                    &full_key,
                    value,
                    GuestSdkHost::host_storage_op,
                );
            }
            true
        }
    }

    /// Removes `key` from the store, returning its previous value if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Entry key to remove.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Previously stored value, if any.
    pub fn remove(&self, key: &str) -> Option<String> {
        let Self {
            namespace,
            file_path,
            use_platform_backend,
            entries,
        } = self;
        let (removed, snapshot): (Option<String>, HashMap<String, String>) = {
            let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> =
                safe_rwlock_write(entries)?;
            let prev: Option<String> = guard.remove(key);
            (prev, guard.clone())
        };
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Option<PathBuf>, &HashMap<String, String>) = (file_path, &snapshot);
            if *use_platform_backend {
                let full_key: String = format!("{namespace}:{key}");
                let cached_prev: Option<String> = GuestSdkHost::guest_storage_remove_with(
                    &full_key,
                    GuestSdkHost::host_storage_op,
                );
                return removed.or(cached_prev);
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        if removed.is_some() {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _: (&str, bool) = (namespace.as_str(), *use_platform_backend);
                if let Some(path) = file_path {
                    let _: bool = save_kv_entries_to_file(path, &snapshot);
                }
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            {
                let _: (&Option<PathBuf>, &HashMap<String, String>) = (file_path, &snapshot);
                if *use_platform_backend && let Some(storage) = browser_local_storage() {
                    let full_key: String = format!("{}{key}", web_kv_prefix(namespace));
                    let _: Result<(), JsValue> = storage.remove_item(&full_key);
                }
            }
        }
        removed
    }

    /// Returns `true` when `key` exists in the store.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Lookup key.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `key` is stored.
    #[must_use]
    pub fn contains_key(&self, key: &str) -> bool {
        let Self { entries, .. } = self;
        safe_rwlock_read(entries)
            .map(|guard: RwLockReadGuard<'_, HashMap<String, String>>| guard.contains_key(key))
            .unwrap_or(false)
    }

    /// Returns all currently stored keys sorted deterministically in lexicographical order.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Sorted key list.
    #[must_use]
    pub fn keys(&self) -> Vec<String> {
        let Self { entries, .. } = self;
        let Some(guard) = safe_rwlock_read(entries) else {
            return Vec::new();
        };
        let mut out: Vec<String> = guard.keys().cloned().collect();
        out.sort();
        out
    }

    /// Returns the number of entries currently held in the store.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Total stored entry count.
    #[must_use]
    pub fn len(&self) -> usize {
        let Self { entries, .. } = self;
        safe_rwlock_read(entries)
            .map(|guard: RwLockReadGuard<'_, HashMap<String, String>>| guard.len())
            .unwrap_or(0)
    }

    /// Returns `true` when the store contains zero entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the store is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Removes all entries from this store namespace and persists the empty state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    pub fn clear(&self) {
        let Self {
            namespace,
            file_path,
            use_platform_backend,
            entries,
        } = self;
        let old_keys: Vec<String> = {
            let Some(mut guard) = safe_rwlock_write(entries) else {
                return;
            };
            let prev: Vec<String> = guard.keys().cloned().collect();
            guard.clear();
            prev
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _: (&str, bool, &Vec<String>) =
                (namespace.as_str(), *use_platform_backend, &old_keys);
            if let Some(path) = file_path {
                let empty: HashMap<String, String> = HashMap::new();
                let _: bool = save_kv_entries_to_file(path, &empty);
            }
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let _: &Option<PathBuf> = file_path;
            if *use_platform_backend && let Some(storage) = browser_local_storage() {
                let prefix: String = web_kv_prefix(namespace);
                for key in old_keys {
                    let full_key: String = format!("{prefix}{key}");
                    let _: Result<(), JsValue> = storage.remove_item(&full_key);
                }
            }
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: (&Option<PathBuf>, &Vec<String>) = (file_path, &old_keys);
            if *use_platform_backend {
                let prefix_key: String = format!("{namespace}:");
                let _: u64 = GuestSdkHost::guest_storage_clear_with(
                    &prefix_key,
                    GuestSdkHost::host_storage_op,
                );
            }
        }
    }

    /// Serializes `value` as JSON and stores it under `key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Entry key.
    /// - `&T` - Serializable value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when JSON serialization and persistence succeeded.
    pub fn set_json<T>(&self, key: &str, value: &T) -> bool
    where
        T: Serialize,
    {
        let Ok(encoded) = to_string(value) else {
            return false;
        };
        self.set(key, &encoded)
    }

    /// Reads and deserializes a JSON value stored under `key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    /// - `&str` - Entry key.
    ///
    /// # Returns
    ///
    /// - `Option<T>` - Deserialized value when present and valid JSON.
    #[must_use]
    pub fn get_json<T>(&self, key: &str) -> Option<T>
    where
        T: DeserializeOwned,
    {
        let raw: String = self.get(key)?;
        from_str::<T>(&raw).ok()
    }

    /// Returns a cloned snapshot of all key-value entries currently held in this store.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Store reference.
    ///
    /// # Returns
    ///
    /// - `HashMap<String, String>` - Cloned key-value map.
    #[must_use]
    pub fn snapshot(&self) -> HashMap<String, String> {
        let Self { entries, .. } = self;
        safe_rwlock_read(entries)
            .map(|guard: RwLockReadGuard<'_, HashMap<String, String>>| guard.clone())
            .unwrap_or_default()
    }
}

/// Default construction opening the platform-default `"default"` namespace store.
impl Default for KeyValueStore {
    /// Returns `KeyValueStore::platform_default(KV_STORE_DEFAULT_NAMESPACE)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default platform key-value store.
    fn default() -> Self {
        Self::platform_default(KV_STORE_DEFAULT_NAMESPACE)
    }
}
