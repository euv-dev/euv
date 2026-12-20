use super::*;

/// Normalizes a user-supplied store namespace into a safe filesystem and web-storage identifier.
///
/// # Arguments
///
/// - `&str` - Raw namespace string.
///
/// # Returns
///
/// - `String` - Sanitized non-empty namespace identifier.
#[must_use]
pub(crate) fn sanitize_kv_namespace(raw: &str) -> String {
    let mut cleaned: String = String::with_capacity(raw.len());
    for ch in raw.trim().chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' {
            cleaned.push(ch);
        } else {
            cleaned.push('_');
        }
    }
    let trimmed: &str = cleaned.trim_matches('.');
    if trimmed.is_empty() {
        KV_STORE_DEFAULT_NAMESPACE.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Resolves the default platform data directory for native `KeyValueStore::platform_default`.
///
/// # Returns
///
/// - `PathBuf` - Platform-appropriate storage directory path.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn resolve_platform_kv_dir() -> PathBuf {
    if let Ok(xdg_dir) = env::var("XDG_DATA_HOME")
        && !xdg_dir.trim().is_empty()
    {
        return PathBuf::from(xdg_dir).join(KV_STORE_DIR_NAME);
    }
    if let Ok(app_data) = env::var("APPDATA")
        && !app_data.trim().is_empty()
    {
        return PathBuf::from(app_data).join(KV_STORE_DIR_NAME);
    }
    if let Ok(home_dir) = env::var("HOME")
        && !home_dir.trim().is_empty()
    {
        return PathBuf::from(home_dir)
            .join(".local")
            .join("share")
            .join(KV_STORE_DIR_NAME);
    }
    env::temp_dir().join(KV_STORE_DIR_NAME)
}

/// Loads persisted JSON key-value entries from a native file path if it exists and parses cleanly.
///
/// # Arguments
///
/// - `&Path` - Source JSON file path.
///
/// # Returns
///
/// - `HashMap<String, String>` - Loaded entries or an empty map when missing or unreadable.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub(crate) fn load_kv_entries_from_file(path: &Path) -> HashMap<String, String> {
    let Ok(raw) = fs::read_to_string(path) else {
        return HashMap::new();
    };
    from_str::<HashMap<String, String>>(&raw).unwrap_or_default()
}

/// Persists key-value entries atomically via write-temp-and-rename on native platforms.
///
/// # Arguments
///
/// - `&Path` - Destination JSON file path.
/// - `&HashMap<String, String>` - Snapshot of key-value pairs to save.
///
/// # Returns
///
/// - `bool` - `true` when persistence succeeded cleanly.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn save_kv_entries_to_file(path: &Path, map: &HashMap<String, String>) -> bool {
    let Ok(serialized) = to_string_pretty(map) else {
        return false;
    };
    if let Some(parent) = path.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return false;
    }
    let tmp_name: String = format!(
        "{}{KV_STORE_TMP_SUFFIX}",
        path.file_name()
            .and_then(|name: &OsStr| name.to_str())
            .unwrap_or(KV_STORE_DEFAULT_NAMESPACE)
    );
    let tmp_path: PathBuf = path.with_file_name(tmp_name);
    if fs::write(&tmp_path, serialized.as_bytes()).is_err() {
        return false;
    }
    fs::rename(&tmp_path, path).is_ok()
}

/// Formats the browser `localStorage` key prefix for a namespace.
///
/// # Arguments
///
/// - `&str` - Sanitized namespace.
///
/// # Returns
///
/// - `String` - Prefix string ending with `:`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_kv_prefix(namespace: &str) -> String {
    format!("{KV_STORE_WEB_PREFIX}:{namespace}:")
}

/// Returns browser `window.localStorage` when available on Web targets.
///
/// # Returns
///
/// - `Option<Storage>` - Active browser storage handle.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn browser_local_storage() -> Option<Storage> {
    window().and_then(|win: Window| win.local_storage().ok().flatten())
}

/// Hydrates all browser `localStorage` entries belonging to `namespace`.
///
/// # Arguments
///
/// - `&str` - Sanitized namespace.
///
/// # Returns
///
/// - `HashMap<String, String>` - Loaded entries for this namespace.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn load_kv_entries_from_web(namespace: &str) -> HashMap<String, String> {
    let mut map: HashMap<String, String> = HashMap::new();
    let Some(storage) = browser_local_storage() else {
        return map;
    };
    let prefix: String = web_kv_prefix(namespace);
    let count: u32 = storage.length().unwrap_or(0);
    for idx in 0..count {
        if let Ok(Some(full_key)) = storage.key(idx)
            && let Some(short_key) = full_key.strip_prefix(&prefix)
            && let Ok(Some(val)) = storage.get_item(&full_key)
        {
            let _: Option<String> = map.insert(short_key.to_string(), val);
        }
    }
    map
}
