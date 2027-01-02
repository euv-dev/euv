use super::*;

/// Default constructor creating a `GuestTextMeasureCache` with `GUEST_SDK_TEXT_CACHE_CAPACITY`.
impl Default for GuestTextMeasureCache {
    /// Creates an empty cache sized to `GUEST_SDK_TEXT_CACHE_CAPACITY`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default text measurement cache.
    fn default() -> Self {
        Self::new(GUEST_SDK_TEXT_CACHE_CAPACITY)
    }
}

/// Bounded text measurement cache operations for `GuestTextMeasureCache`.
impl GuestTextMeasureCache {
    /// Creates a bounded text measurement cache retaining at most `capacity` entries.
    ///
    /// # Arguments
    ///
    /// - `usize` - Maximum cached entry count (clamped to at least `1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Empty bounded measurement cache.
    pub fn new(capacity: usize) -> Self {
        let cap: usize = capacity.max(1);
        Self {
            entries: HashMap::with_capacity(cap.min(1_024)),
            order: VecDeque::with_capacity(cap.min(1_024)),
            capacity: cap,
            hits: 0,
            misses: 0,
        }
    }

    /// Computes a deterministic cache key for `(text, style_bytes, max_width)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text string.
    /// - `&[u8]` - Encoded `TextStyle` wire bytes.
    /// - `f32` - Maximum wrap width constraint.
    ///
    /// # Returns
    ///
    /// - `GuestTextMeasureKey` - Cache lookup key.
    pub(crate) fn key_for(text: &str, style_bytes: &[u8], max_width: f32) -> GuestTextMeasureKey {
        let normalized_max: f32 = if max_width.is_finite() && max_width > 0.0 {
            max_width
        } else {
            0.0
        };
        GuestTextMeasureKey::new(
            guest_sdk_fnv1a64(text.as_bytes()),
            text.len(),
            guest_sdk_fnv1a64(style_bytes),
            normalized_max.to_bits(),
        )
    }

    /// Looks up a previously measured logical text size and records hit/miss telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    /// - `GuestTextMeasureKey` - Lookup key.
    ///
    /// # Returns
    ///
    /// - `Option<Size>` - Cached logical `(width, height)` on hit, or `None` on miss.
    pub(crate) fn get(&mut self, key: GuestTextMeasureKey) -> Option<Size> {
        let Self {
            entries,
            hits,
            misses,
            ..
        } = self;
        if let Some(&size) = entries.get(&key) {
            *hits = hits.saturating_add(1);
            Some(size)
        } else {
            *misses = misses.saturating_add(1);
            None
        }
    }

    /// Inserts a measured logical text size, evicting the oldest cached entry when full.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    /// - `GuestTextMeasureKey` - Lookup key.
    /// - `Size` - Measured logical `(width, height)`.
    pub(crate) fn insert(&mut self, key: GuestTextMeasureKey, size: Size) {
        let Self {
            entries,
            order,
            capacity,
            ..
        } = self;
        if let Some(slot) = entries.get_mut(&key) {
            *slot = size;
            return;
        }
        while entries.len() >= *capacity {
            if let Some(evicted) = order.pop_front() {
                let _: Option<Size> = entries.remove(&evicted);
            } else {
                break;
            }
        }
        let _: Option<Size> = entries.insert(key, size);
        order.push_back(key);
    }

    /// Clears all cached entries and resets hit/miss counters.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable cache reference.
    pub fn clear(&mut self) {
        let Self {
            entries,
            order,
            hits,
            misses,
            ..
        } = self;
        entries.clear();
        order.clear();
        *hits = 0;
        *misses = 0;
    }

    /// Returns the number of cached measurement entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Current entry count.
    pub fn len(&self) -> usize {
        let Self { entries, .. } = self;
        entries.len()
    }

    /// Returns `true` when the cache holds zero entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the cache is empty.
    pub fn is_empty(&self) -> bool {
        let Self { entries, .. } = self;
        entries.is_empty()
    }

    /// Returns `(hits, misses)` cumulative cache lookup counters.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cache reference.
    ///
    /// # Returns
    ///
    /// - `(u64, u64)` - Cumulative `(hits, misses)` counts.
    pub fn stats(&self) -> (u64, u64) {
        let Self { hits, misses, .. } = self;
        (*hits, *misses)
    }
}

/// Thread-local guest persistent storage correlation and response decoding for `GuestStorageCache`.
impl GuestStorageCache {
    /// Creates an empty `GuestStorageCache`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty guest storage response cache.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            values: HashMap::new(),
            pending_gets: HashMap::new(),
            in_flight_keys: HashSet::new(),
        }
    }

    /// Clears all cached storage entries and pending operation tracking.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage cache reference.
    pub(crate) fn clear(&mut self) {
        let Self {
            values,
            pending_gets,
            in_flight_keys,
        } = self;
        values.clear();
        pending_gets.clear();
        in_flight_keys.clear();
    }

    /// Correlates a completed `GuestHostEvent::StorageResult` back to its pending `GET` key and caches the decoded UTF-8 value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage cache reference.
    /// - `u64` - Operation handle returned by `euv_host::storage_op`.
    /// - `bool` - Whether the host storage operation succeeded with a value.
    /// - `&[u8]` - Raw UTF-8 value bytes returned by the host.
    ///
    /// # Returns
    ///
    /// - `Option<(String, Option<String>)>` - Matched full key and decoded value when `op_id` belonged to a pending `GET`.
    pub(crate) fn record_storage_result(
        &mut self,
        op_id: u64,
        ok: bool,
        payload: &[u8],
    ) -> Option<(String, Option<String>)> {
        let Self {
            values,
            pending_gets,
            in_flight_keys,
        } = self;
        let full_key: String = pending_gets.remove(&op_id)?;
        let _: bool = in_flight_keys.remove(&full_key);
        let decoded: Option<String> = if ok {
            from_utf8(payload).ok().map(str::to_string)
        } else {
            None
        };
        let _: Option<Option<String>> = values.insert(full_key.clone(), decoded.clone());
        Some((full_key, decoded))
    }

    /// Looks up a cached value or host-confirmed miss for `full_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Storage cache reference.
    /// - `&str` - Full namespaced key (`"{namespace}:{key}"`).
    ///
    /// # Returns
    ///
    /// - `Option<Option<String>>` - `Some(Some(val))` on hit, `Some(None)` on confirmed miss, `None` when unfetched.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn lookup(&self, full_key: &str) -> Option<Option<String>> {
        let Self { values, .. } = self;
        values.get(full_key).cloned()
    }

    /// Returns `true` when `full_key` already has an in-flight host `GET` request.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Storage cache reference.
    /// - `&str` - Full namespaced key (`"{namespace}:{key}"`).
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a `GET` request is already awaiting a response.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn is_in_flight(&self, full_key: &str) -> bool {
        let Self { in_flight_keys, .. } = self;
        in_flight_keys.contains(full_key)
    }

    /// Records an in-flight `GET` operation handle so its subsequent `StorageResult` populates `full_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage cache reference.
    /// - `u64` - Non-zero operation handle returned by `euv_host::storage_op`.
    /// - `String` - Full namespaced key (`"{namespace}:{key}"`).
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    pub(crate) fn record_pending_get(&mut self, op_id: u64, full_key: String) {
        if op_id == 0 {
            return;
        }
        let Self {
            pending_gets,
            in_flight_keys,
            ..
        } = self;
        let _: bool = in_flight_keys.insert(full_key.clone());
        let _: Option<String> = pending_gets.insert(op_id, full_key);
    }

    /// Records a local `SET` write and invalidates any stale in-flight `GET` for `full_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage cache reference.
    /// - `&str` - Full namespaced key (`"{namespace}:{key}"`).
    /// - `&str` - New UTF-8 string value.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    pub(crate) fn record_set(&mut self, full_key: &str, value: &str) {
        let Self {
            values,
            pending_gets,
            in_flight_keys,
        } = self;
        pending_gets.retain(|_: &u64, pending_key: &mut String| pending_key.as_str() != full_key);
        let _: bool = in_flight_keys.remove(full_key);
        let _: Option<Option<String>> =
            values.insert(full_key.to_string(), Some(value.to_string()));
    }

    /// Records a local `REMOVE` mutation, returning the previously cached value if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage cache reference.
    /// - `&str` - Full namespaced key (`"{namespace}:{key}"`).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Previously cached string value when present.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    pub(crate) fn record_remove(&mut self, full_key: &str) -> Option<String> {
        let Self {
            values,
            pending_gets,
            in_flight_keys,
        } = self;
        pending_gets.retain(|_: &u64, pending_key: &mut String| pending_key.as_str() != full_key);
        let _: bool = in_flight_keys.remove(full_key);
        values.insert(full_key.to_string(), None).flatten()
    }

    /// Clears all cached entries and pending `GET` handles matching `prefix` (or all entries when empty).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage cache reference.
    /// - `&str` - Namespace prefix (`"{namespace}:"`) or empty string.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    pub(crate) fn record_clear_prefix(&mut self, prefix: &str) {
        let Self {
            values,
            pending_gets,
            in_flight_keys,
        } = self;
        if prefix.is_empty() {
            values.clear();
            pending_gets.clear();
            in_flight_keys.clear();
            return;
        }
        values.retain(|key: &String, _: &mut Option<String>| !key.starts_with(prefix));
        pending_gets.retain(|_: &u64, pending_key: &mut String| !pending_key.starts_with(prefix));
        in_flight_keys.retain(|key: &String| !key.starts_with(prefix));
    }

    /// Collects all cached present entries belonging to `namespace` stripped of their `"{namespace}:"` prefix.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Storage cache reference.
    /// - `&str` - Sanitized store namespace.
    ///
    /// # Returns
    ///
    /// - `HashMap<String, String>` - Pre-hydrated key-value pairs for `namespace`.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn hydrate_namespace(&self, namespace: &str) -> HashMap<String, String> {
        let Self { values, .. } = self;
        let prefix: String = format!("{namespace}:");
        let mut out: HashMap<String, String> = HashMap::new();
        for (full_key, val_opt) in values.iter() {
            if let Some(short_key) = full_key.strip_prefix(&prefix)
                && let Some(val) = val_opt
            {
                let _: Option<String> = out.insert(short_key.to_string(), val.clone());
            }
        }
        out
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Native linear-memory emulation arena methods for `GuestNativeArena`.
impl GuestNativeArena {
    /// Creates an empty native test linear-memory arena reserving the zero guard prefix.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized native test arena.
    pub(crate) fn new() -> Self {
        Self {
            bytes: vec![0u8; GUEST_SDK_NATIVE_ARENA_BASE],
            live: HashMap::new(),
        }
    }

    /// Allocates an aligned non-zero byte region inside the native test arena.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena reference.
    /// - `usize` - Requested byte length.
    /// - `usize` - Requested power-of-two alignment.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Non-zero 32-bit offset on success, or `None` on overflow/invalid alignment.
    pub(crate) fn alloc(&mut self, len: usize, align: usize) -> Option<u32> {
        if align == 0 || !align.is_power_of_two() || align > GUEST_SDK_MAX_ALIGN {
            return None;
        }
        let Self { bytes, live } = self;
        let rem: usize = bytes.len() % align;
        let pad: usize = if rem == 0 { 0 } else { align - rem };
        let start: usize = bytes.len().checked_add(pad)?;
        let actual_len: usize = len.max(1);
        let end: usize = start.checked_add(actual_len)?;
        let offset_u32: u32 = u32::try_from(start).ok()?;
        let _: i32 = i32::try_from(offset_u32).ok()?;
        bytes.try_reserve(end.saturating_sub(bytes.len())).ok()?;
        live.try_reserve(1).ok()?;
        bytes.resize(end, 0u8);
        let _: Option<usize> = live.insert(offset_u32, actual_len);
        Some(offset_u32)
    }

    /// Releases a previously allocated offset, compacting the arena once all allocations are freed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena reference.
    /// - `u32` - Previously allocated offset.
    pub(crate) fn dealloc(&mut self, ptr: u32) {
        let Self { bytes, live } = self;
        let _: Option<usize> = live.remove(&ptr);
        if live.is_empty() && bytes.len() > GUEST_SDK_NATIVE_ARENA_BASE {
            bytes.truncate(GUEST_SDK_NATIVE_ARENA_BASE);
        }
    }

    /// Writes `src` into `[ptr..ptr + src.len()]` when in bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena reference.
    /// - `u32` - Destination offset.
    /// - `&[u8]` - Source bytes to copy.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on success, `false` when out of bounds.
    pub(crate) fn write_bytes(&mut self, ptr: u32, src: &[u8]) -> bool {
        let Self { bytes, .. } = self;
        let start: usize = ptr as usize;
        let Some(end) = start.checked_add(src.len()) else {
            return false;
        };
        if start < GUEST_SDK_NATIVE_ARENA_BASE || end > bytes.len() {
            return false;
        }
        bytes[start..end].copy_from_slice(src);
        true
    }

    /// Reads an immutable slice `[ptr..ptr + len]` from the arena when in bounds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Arena reference.
    /// - `u32` - Source offset.
    /// - `usize` - Byte length.
    ///
    /// # Returns
    ///
    /// - `Option<&[u8]>` - Contiguous byte slice when in bounds.
    pub(crate) fn read_bytes(&self, ptr: u32, len: usize) -> Option<&[u8]> {
        if len == 0 {
            return Some(&[]);
        }
        let Self { bytes, .. } = self;
        let start: usize = ptr as usize;
        let end: usize = start.checked_add(len)?;
        if start < GUEST_SDK_NATIVE_ARENA_BASE || end > bytes.len() {
            return None;
        }
        Some(&bytes[start..end])
    }

    /// Writes a little-endian `u32` value at `ptr`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena reference.
    /// - `u32` - Destination offset.
    /// - `u32` - Value to store.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on success, `false` when out of bounds.
    pub(crate) fn write_u32(&mut self, ptr: u32, value: u32) -> bool {
        let raw: [u8; 4] = value.to_le_bytes();
        self.write_bytes(ptr, &raw)
    }

    /// Reads a little-endian `u32` value at `ptr`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Arena reference.
    /// - `u32` - Source offset.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Decoded `u32` value when in bounds.
    pub(crate) fn read_u32(&self, ptr: u32) -> Option<u32> {
        let slice: &[u8] = self.read_bytes(ptr, 4)?;
        Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    /// Resets the native test arena to its initial empty state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable arena reference.
    pub(crate) fn reset(&mut self) {
        let Self { bytes, live } = self;
        bytes.clear();
        bytes.resize(GUEST_SDK_NATIVE_ARENA_BASE, 0u8);
        live.clear();
    }
}

/// Constructors for `GuestSdkHarnessState`.
impl GuestSdkHarnessState {
    /// Creates a fresh uninitialized `GuestSdkHarnessState` with pre-sized reusable output buffers.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized harness state.
    pub(crate) fn new() -> Self {
        Self {
            app: None,
            display_list: DisplayList::default(),
            render_buf: Vec::with_capacity(GUEST_SDK_RENDER_BUF_INIT_CAP),
            snapshot_buf: Vec::with_capacity(GUEST_SDK_SNAPSHOT_BUF_INIT_CAP),
            #[cfg(not(target_arch = "wasm32"))]
            native_arena: GuestNativeArena::new(),
            #[cfg(target_arch = "wasm32")]
            wasm_allocs: HashMap::new(),
        }
    }
}

/// Guest ABI v2 SDK harness entrypoints and `"euv_host"` import wrappers on `GuestSdkHost`.
impl GuestSdkHost {
    /// Returns the canonical Guest ABI v2 version integer (`2`).
    ///
    /// # Returns
    ///
    /// - `u32` - `GUEST_APP_ABI_VERSION` (`2`).
    pub fn abi_version() -> u32 {
        GUEST_APP_ABI_VERSION
    }

    /// Allocates a linear-memory buffer of `len` bytes aligned to `align` bytes.
    ///
    /// # Arguments
    ///
    /// - `i32` - Requested byte length (`>= 0`).
    /// - `i32` - Requested power-of-two alignment in `1..=64`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero guest linear-memory address on success, or `0` on invalid arguments.
    pub fn alloc(len: i32, align: i32) -> i32 {
        if len < 0 || align <= 0 {
            return 0;
        }
        let len_usize: usize = len as usize;
        let align_usize: usize = align as usize;
        if !align_usize.is_power_of_two() || align_usize > GUEST_SDK_MAX_ALIGN {
            return 0;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let pad_bytes: usize = align_usize.saturating_sub(8);
            let Some(total_bytes) = len_usize.max(1).checked_add(pad_bytes) else {
                return 0;
            };
            let words: usize = total_bytes.div_ceil(8);
            let mut buf: Vec<u64> = Vec::new();
            if buf.try_reserve_exact(words).is_err() {
                return 0;
            }
            buf.resize(words, 0u64);
            let base_addr: usize = buf.as_mut_ptr() as usize;
            let align_mask: usize = align_usize - 1;
            let Some(aligned_addr) = base_addr
                .checked_add(align_mask)
                .map(|val: usize| val & !align_mask)
            else {
                return 0;
            };
            let Ok(ptr) = u32::try_from(aligned_addr) else {
                return 0;
            };
            if ptr == 0 {
                return 0;
            }
            let stored: bool = GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let Ok(mut state) = cell.try_borrow_mut() else {
                    return false;
                };
                if state.wasm_allocs.try_reserve(1).is_err() {
                    return false;
                }
                let _: Option<Vec<u64>> = state.wasm_allocs.insert(ptr, buf);
                true
            });
            if stored { ptr as i32 } else { 0 }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let Ok(mut state) = cell.try_borrow_mut() else {
                    return 0;
                };
                state
                    .native_arena
                    .alloc(len_usize, align_usize)
                    .map(|off: u32| off as i32)
                    .unwrap_or(0)
            })
        }
    }

    /// Deallocates a buffer previously returned by `GuestSdkHost::alloc`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Buffer pointer/offset returned by `alloc`.
    /// - `i32` - Original byte length.
    /// - `i32` - Original alignment.
    pub fn dealloc(ptr: i32, len: i32, align: i32) {
        let _: (i32, i32) = (len, align);
        if ptr == 0 {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let key: u32 = ptr as u32;
            GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                if let Ok(mut state) = cell.try_borrow_mut() {
                    let _: Option<Vec<u64>> = state.wasm_allocs.remove(&key);
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if ptr < 0 {
                return;
            }
            let key: u32 = ptr as u32;
            GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                if let Ok(mut state) = cell.try_borrow_mut() {
                    state.native_arena.dealloc(key);
                }
            });
        }
    }

    /// Reads an input slice from guest linear memory (or the native test arena on non-`wasm32`).
    ///
    /// # Arguments
    ///
    /// - `&GuestSdkHarnessState` - Active harness state reference.
    /// - `i32` - Source pointer/offset.
    /// - `i32` - Source byte length.
    ///
    /// # Returns
    ///
    /// - `Option<Vec<u8>>` - Copied input bytes when valid, or `None` on invalid pointer/length.
    fn read_guest_input(state: &GuestSdkHarnessState, ptr: i32, len: i32) -> Option<Vec<u8>> {
        if len < 0 {
            return None;
        }
        let byte_len: usize = len as usize;
        if byte_len == 0 {
            return Some(Vec::new());
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &GuestSdkHarnessState = state;
            if ptr == 0 {
                return None;
            }
            let raw_ptr: *const u8 = (ptr as u32 as usize) as *const u8;
            let slice: &[u8] = unsafe { from_raw_parts(raw_ptr, byte_len) };
            Some(slice.to_vec())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if ptr <= 0 {
                return None;
            }
            let slice: &[u8] = state.native_arena.read_bytes(ptr as u32, byte_len)?;
            Some(slice.to_vec())
        }
    }

    /// Publishes an encoded output slice into guest linear memory and writes `(ptr, len)` to `(out_ptr, out_len)`.
    ///
    /// # Arguments
    ///
    /// - `&mut GuestSdkHarnessState` - Mutable harness state reference.
    /// - `bool` - `true` to publish `render_buf`, `false` to publish `snapshot_buf`.
    /// - `i32` - Out-parameter address receiving the `u32` buffer pointer.
    /// - `i32` - Out-parameter address receiving the `u32` buffer byte length.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the out-parameter pair was written cleanly.
    fn publish_guest_output(
        state: &mut GuestSdkHarnessState,
        use_render_buf: bool,
        out_ptr: i32,
        out_len: i32,
    ) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            if out_ptr == 0 || out_len == 0 {
                return false;
            }
            let buf: &[u8] = if use_render_buf {
                state.render_buf.as_slice()
            } else {
                state.snapshot_buf.as_slice()
            };
            let Ok(buf_len) = u32::try_from(buf.len()) else {
                return false;
            };
            let buf_ptr: u32 = buf.as_ptr() as usize as u32;
            let dst_ptr: *mut u32 = (out_ptr as u32 as usize) as *mut u32;
            let dst_len: *mut u32 = (out_len as u32 as usize) as *mut u32;
            unsafe {
                dst_ptr.write_unaligned(buf_ptr);
                dst_len.write_unaligned(buf_len);
            }
            true
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if out_ptr <= 0 || out_len <= 0 {
                return false;
            }
            let payload: Vec<u8> = if use_render_buf {
                state.render_buf.clone()
            } else {
                state.snapshot_buf.clone()
            };
            let Ok(buf_len) = u32::try_from(payload.len()) else {
                return false;
            };
            let Some(buf_ptr) = state.native_arena.alloc(payload.len().max(1), 4) else {
                return false;
            };
            if !payload.is_empty() && !state.native_arena.write_bytes(buf_ptr, &payload) {
                return false;
            }
            state.native_arena.write_u32(out_ptr as u32, buf_ptr)
                && state.native_arena.write_u32(out_len as u32, buf_len)
        }
    }

    /// Initializes the thread-local guest app `A` from a JSON-encoded `GuestHostInit` buffer.
    ///
    /// # Arguments
    ///
    /// - `i32` - Linear-memory address of the UTF-8 JSON `GuestHostInit` payload.
    /// - `i32` - Payload byte length.
    ///
    /// # Returns
    ///
    /// - `i32` - `GUEST_SDK_STATUS_OK` (`0`) on success, or non-zero error code.
    pub fn init_app<A>(ptr: i32, len: i32) -> i32
    where
        A: GuestApp + 'static,
    {
        install_panic_forensics_hook();
        let raw_bytes: Vec<u8> =
            match GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let state: Ref<'_, GuestSdkHarnessState> = cell.try_borrow().ok()?;
                Self::read_guest_input(&state, ptr, len)
            }) {
                Some(bytes) => bytes,
                None => return GUEST_SDK_STATUS_INVALID_ARGS,
            };
        let Ok(init) = GuestHostInit::decode_json(&raw_bytes) else {
            return GUEST_SDK_STATUS_DECODE_ERROR;
        };
        if let Some(platform) = PlatformKind::from_str_id(init.get_platform_name()) {
            PlatformKind::set_guest_host_platform(platform);
            if !init.get_host_arch().trim().is_empty() {
                ReleaseTarget::set_guest_host_target(ReleaseTarget::new(
                    platform,
                    init.get_host_arch().trim().to_string(),
                    init.get_host_is_simulator(),
                ));
            }
        }
        let app: A = A::init(init);
        let installed: bool = GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
            let Ok(mut state) = cell.try_borrow_mut() else {
                return false;
            };
            state.app = Some(Box::new(app));
            true
        });
        if !installed {
            return GUEST_SDK_STATUS_NOT_INITIALIZED;
        }
        GUEST_TEXT_CACHE.with(|cell: &RefCell<GuestTextMeasureCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.clear();
            }
        });
        GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.clear();
            }
        });
        GUEST_SDK_STATUS_OK
    }

    /// Decodes a binary `GuestHostEvent` and forwards it to the active guest app `A`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Linear-memory address of the encoded `GuestHostEvent` payload.
    /// - `i32` - Payload byte length.
    ///
    /// # Returns
    ///
    /// - `i32` - `GUEST_SDK_STATUS_OK` (`0`) on success, or non-zero error code.
    pub fn handle_event<A>(ptr: i32, len: i32) -> i32
    where
        A: GuestApp + 'static,
    {
        let raw_bytes: Vec<u8> =
            match GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let state: Ref<'_, GuestSdkHarnessState> = cell.try_borrow().ok()?;
                Self::read_guest_input(&state, ptr, len)
            }) {
                Some(bytes) => bytes,
                None => return GUEST_SDK_STATUS_INVALID_ARGS,
            };
        let Ok(event) = GuestHostEventCodec::decode(&raw_bytes) else {
            return GUEST_SDK_STATUS_DECODE_ERROR;
        };
        if let GuestHostEvent::StorageResult { op_id, ok, payload } = &event {
            Self::ingest_storage_result(*op_id, *ok, payload);
        }
        let mut app_box: Box<dyn Any> =
            match GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let mut state: RefMut<'_, GuestSdkHarnessState> = cell.try_borrow_mut().ok()?;
                state.app.take()
            }) {
                Some(boxed) => boxed,
                None => return GUEST_SDK_STATUS_NOT_INITIALIZED,
            };
        let status: i32 = if let Some(app) = app_box.downcast_mut::<A>() {
            app.handle_event(event);
            GUEST_SDK_STATUS_OK
        } else {
            GUEST_SDK_STATUS_NOT_INITIALIZED
        };
        GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
            if let Ok(mut state) = cell.try_borrow_mut()
                && state.app.is_none()
            {
                state.app = Some(app_box);
            }
        });
        status
    }

    /// Advances the active guest app `A` by `(dt, now_ms)` and returns packed `GuestTickOutcome`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Frame delta duration in seconds.
    /// - `f64` - Monotonic host timestamp in milliseconds.
    /// - `u32` - Reserved tick flags mask.
    ///
    /// # Returns
    ///
    /// - `u64` - Packed `GuestTickOutcome::pack_u64()` (`0` when uninitialized).
    pub fn tick<A>(dt: f32, now_ms: f64, flags: u32) -> u64
    where
        A: GuestApp + 'static,
    {
        let _: u32 = flags;
        let safe_dt: f32 = if dt.is_finite() && dt >= 0.0 { dt } else { 0.0 };
        let safe_now: f64 = if now_ms.is_finite() && now_ms >= 0.0 {
            now_ms
        } else {
            0.0
        };
        let mut app_box: Box<dyn Any> =
            match GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let mut state: RefMut<'_, GuestSdkHarnessState> = cell.try_borrow_mut().ok()?;
                state.app.take()
            }) {
                Some(boxed) => boxed,
                None => return GuestTickOutcome::new(u32::MAX, 0).pack_u64(),
            };
        let packed: u64 = if let Some(app) = app_box.downcast_mut::<A>() {
            app.tick(safe_dt, safe_now).pack_u64()
        } else {
            GuestTickOutcome::new(u32::MAX, 0).pack_u64()
        };
        GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
            if let Ok(mut state) = cell.try_borrow_mut()
                && state.app.is_none()
            {
                state.app = Some(app_box);
            }
        });
        packed
    }

    /// Convenience adapter matching the raw `euv_app_tick(now_ns: u64, dt_ns: u64) -> u64` export ABI.
    ///
    /// # Arguments
    ///
    /// - `u64` - Monotonic host timestamp in nanoseconds.
    /// - `u64` - Frame delta duration in nanoseconds.
    ///
    /// # Returns
    ///
    /// - `u64` - Packed `GuestTickOutcome::pack_u64()`.
    pub fn tick_ns<A>(now_ns: u64, dt_ns: u64) -> u64
    where
        A: GuestApp + 'static,
    {
        let dt_secs: f32 = ((dt_ns as f64) * 1.0e-9) as f32;
        let now_ms: f64 = (now_ns as f64) * 1.0e-6;
        Self::tick::<A>(dt_secs, now_ms, 0)
    }

    /// Renders the active guest app `A` into the reusable wire `DisplayList` buffer and publishes `(ptr, len)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical viewport width in device-independent pixels.
    /// - `f32` - Logical viewport height in device-independent pixels.
    /// - `f32` - Display DPI scale factor.
    /// - `i32` - Out-parameter address receiving the `u32` buffer pointer.
    /// - `i32` - Out-parameter address receiving the `u32` buffer byte length.
    ///
    /// # Returns
    ///
    /// - `i32` - `GUEST_RENDER_STATUS_OK` (`0`) when rendered, `GUEST_RENDER_STATUS_UNCHANGED` (`1`) when unchanged, or error code (`>= 2`).
    pub fn render<A>(w: f32, h: f32, scale: f32, out_ptr: i32, out_len: i32) -> i32
    where
        A: GuestApp + 'static,
    {
        if !w.is_finite()
            || !h.is_finite()
            || !scale.is_finite()
            || w < 0.0
            || h < 0.0
            || scale <= 0.0
        {
            return GUEST_SDK_STATUS_INVALID_ARGS;
        }
        let (mut app_box, mut display_list): (Box<dyn Any>, DisplayList) = match GUEST_SDK_HARNESS
            .with(|cell: &RefCell<GuestSdkHarnessState>| {
                let mut state: RefMut<'_, GuestSdkHarnessState> = cell.try_borrow_mut().ok()?;
                let taken_app: Box<dyn Any> = state.app.take()?;
                let taken_dl: DisplayList = take(&mut state.display_list);
                Some((taken_app, taken_dl))
            }) {
            Some(pair) => pair,
            None => return GUEST_SDK_STATUS_NOT_INITIALIZED,
        };
        display_list.reset(Size::new(w, h), scale);
        let render_outcome: Option<bool> = app_box
            .downcast_mut::<A>()
            .map(|guest: &mut A| guest.render(w, h, scale, &mut display_list));
        GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
            let Ok(mut state) = cell.try_borrow_mut() else {
                return GUEST_SDK_STATUS_NOT_INITIALIZED;
            };
            if state.app.is_none() {
                state.app = Some(app_box);
            }
            state.display_list = display_list;
            let Some(produced) = render_outcome else {
                return GUEST_SDK_STATUS_NOT_INITIALIZED;
            };
            let shrink_high_water: usize = 4 * 1024 * 1024;
            let shrink_target: usize = 1024 * 1024;
            if !produced {
                if state.render_buf.capacity() > shrink_high_water
                    && state.render_buf.len() < shrink_target
                {
                    state.render_buf.shrink_to(shrink_target);
                }
                return GUEST_RENDER_STATUS_UNCHANGED as i32;
            }
            let GuestSdkHarnessState {
                display_list,
                render_buf,
                ..
            } = &mut *state;
            if DisplayListWireCodec::encode(display_list, render_buf).is_err() {
                return GUEST_SDK_STATUS_ENCODE_ERROR;
            }
            if render_buf.capacity() > shrink_high_water && render_buf.len() < shrink_target {
                render_buf.shrink_to(shrink_target);
            }
            if Self::publish_guest_output(&mut state, true, out_ptr, out_len) {
                GUEST_RENDER_STATUS_OK as i32
            } else {
                GUEST_SDK_STATUS_INVALID_ARGS
            }
        })
    }

    /// Snapshots live state from the active guest app `A` into the reusable snapshot wire buffer.
    ///
    /// # Arguments
    ///
    /// - `i32` - Out-parameter address receiving the `u32` snapshot buffer pointer.
    /// - `i32` - Out-parameter address receiving the `u32` snapshot buffer byte length.
    ///
    /// # Returns
    ///
    /// - `i32` - `GUEST_SDK_STATUS_OK` (`0`) on success, or non-zero error code.
    pub fn snapshot_state<A>(out_ptr: i32, out_len: i32) -> i32
    where
        A: GuestApp + 'static,
    {
        let app_box: Box<dyn Any> =
            match GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let mut state: RefMut<'_, GuestSdkHarnessState> = cell.try_borrow_mut().ok()?;
                state.app.take()
            }) {
                Some(boxed) => boxed,
                None => return GUEST_SDK_STATUS_NOT_INITIALIZED,
            };
        let envelope_opt: Option<GuestSwapEnvelope> = app_box
            .downcast_ref::<A>()
            .map(|guest: &A| guest.snapshot_state());
        GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
            let Ok(mut state) = cell.try_borrow_mut() else {
                return GUEST_SDK_STATUS_NOT_INITIALIZED;
            };
            if state.app.is_none() {
                state.app = Some(app_box);
            }
            let Some(envelope) = envelope_opt else {
                return GUEST_SDK_STATUS_NOT_INITIALIZED;
            };
            let Ok(encoded) = envelope.encode_bytes() else {
                return GUEST_SDK_STATUS_ENCODE_ERROR;
            };
            state.snapshot_buf.clear();
            state.snapshot_buf.extend_from_slice(&encoded);
            if Self::publish_guest_output(&mut state, false, out_ptr, out_len) {
                GUEST_SDK_STATUS_OK
            } else {
                GUEST_SDK_STATUS_INVALID_ARGS
            }
        })
    }

    /// Decodes a `GuestSwapEnvelope` wire payload and restores it into the active guest app `A`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Linear-memory address of the encoded `GuestSwapEnvelope` payload.
    /// - `i32` - Payload byte length.
    ///
    /// # Returns
    ///
    /// - `i32` - `GUEST_SDK_STATUS_OK` (`0`) on success, or non-zero error code.
    pub fn restore_state<A>(ptr: i32, len: i32) -> i32
    where
        A: GuestApp + 'static,
    {
        let raw_bytes: Vec<u8> =
            match GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let state: Ref<'_, GuestSdkHarnessState> = cell.try_borrow().ok()?;
                Self::read_guest_input(&state, ptr, len)
            }) {
                Some(bytes) => bytes,
                None => return GUEST_SDK_STATUS_INVALID_ARGS,
            };
        let Ok(envelope) = GuestSwapEnvelope::decode_bytes(&raw_bytes) else {
            return GUEST_SDK_STATUS_DECODE_ERROR;
        };
        let mut app_box: Box<dyn Any> =
            match GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let mut state: RefMut<'_, GuestSdkHarnessState> = cell.try_borrow_mut().ok()?;
                state.app.take()
            }) {
                Some(boxed) => boxed,
                None => return GUEST_SDK_STATUS_NOT_INITIALIZED,
            };
        let status: i32 = if let Some(guest) = app_box.downcast_mut::<A>() {
            if guest.restore_state(envelope).is_ok() {
                GUEST_SDK_STATUS_OK
            } else {
                GUEST_SDK_STATUS_RESTORE_ERROR
            }
        } else {
            GUEST_SDK_STATUS_NOT_INITIALIZED
        };
        GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
            if let Ok(mut state) = cell.try_borrow_mut()
                && state.app.is_none()
            {
                state.app = Some(app_box);
            }
        });
        status
    }

    /// Drops the active guest app `A` and clears cached harness buffers cleanly.
    pub fn shutdown<A>()
    where
        A: GuestApp + 'static,
    {
        let taken: Option<Box<dyn Any>> =
            GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let Ok(mut state) = cell.try_borrow_mut() else {
                    return None;
                };
                let matches_type: bool = state
                    .app
                    .as_ref()
                    .is_some_and(|boxed: &Box<dyn Any>| boxed.is::<A>());
                let dropped: Option<Box<dyn Any>> =
                    if matches_type { state.app.take() } else { None };
                state.display_list.reset(Size::default(), 1.0);
                state.render_buf.clear();
                state.snapshot_buf.clear();
                dropped
            });
        drop(taken);
        GUEST_TEXT_CACHE.with(|cell: &RefCell<GuestTextMeasureCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.clear();
            }
        });
    }

    /// Measures UTF-8 text via the guest-side LRU cache and `"euv_host::measure_text"` import (or local fallback on native).
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text string to measure.
    /// - `&TextStyle` - Typography style descriptor.
    /// - `f32` - Maximum line wrap width (`<= 0.0` or non-finite means unconstrained).
    ///
    /// # Returns
    ///
    /// - `Size` - Measured logical `(width, height)`.
    pub fn host_measure_text(text: &str, style: &TextStyle, max_width: f32) -> Size {
        let mut style_bytes: Vec<u8> = Vec::with_capacity(64);
        let _: Result<(), GuestAbiError> =
            DisplayListWireCodec::encode_text_style(style, &mut style_bytes);
        let key: GuestTextMeasureKey =
            GuestTextMeasureCache::key_for(text, &style_bytes, max_width);
        let cached: Option<Size> =
            GUEST_TEXT_CACHE.with(|cell: &RefCell<GuestTextMeasureCache>| {
                cell.try_borrow_mut()
                    .ok()
                    .and_then(|mut cache: RefMut<'_, GuestTextMeasureCache>| cache.get(key))
            });
        if let Some(hit) = cached {
            return hit;
        }
        let measured: Size = {
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            {
                let mut out_w: f32 = 0.0;
                let mut out_h: f32 = 0.0;
                let status: u32 = unsafe {
                    guest_host_measure_text(
                        text.as_ptr() as usize as u32,
                        text.len() as u32,
                        style_bytes.as_ptr() as usize as u32,
                        style_bytes.len() as u32,
                        max_width,
                        (&mut out_w as *mut f32) as usize as u32,
                        (&mut out_h as *mut f32) as usize as u32,
                    )
                };
                if status == 0 && out_w.is_finite() && out_h.is_finite() {
                    Size::new(out_w.max(0.0), out_h.max(0.0))
                } else {
                    Self::fallback_measure_text(text, style, max_width)
                }
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            {
                Self::fallback_measure_text(text, style, max_width)
            }
        };
        GUEST_TEXT_CACHE.with(|cell: &RefCell<GuestTextMeasureCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.insert(key, measured);
            }
        });
        measured
    }

    /// Deterministic fallback text measurement used on native tests or when host measurement returns an error.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text string.
    /// - `&TextStyle` - Typography style.
    /// - `f32` - Maximum wrap width constraint.
    ///
    /// # Returns
    ///
    /// - `Size` - Estimated logical `(width, height)`.
    fn fallback_measure_text(text: &str, style: &TextStyle, max_width: f32) -> Size {
        let font_sz: f32 = style.get_font_size().max(1.0);
        let line_h: f32 = font_sz * style.get_line_height().max(1.0);
        let raw_w: f32 = (text.chars().count() as f32) * font_sz * 0.6;
        if max_width.is_finite() && max_width > 0.0 && raw_w > max_width {
            let lines: f32 = (raw_w / max_width).ceil().max(1.0);
            Size::new(max_width, lines * line_h)
        } else {
            Size::new(raw_w, line_h)
        }
    }

    /// Clears the guest-side text measurement cache.
    pub fn clear_text_measure_cache() {
        GUEST_TEXT_CACHE.with(|cell: &RefCell<GuestTextMeasureCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.clear();
            }
        });
    }

    /// Returns `(entries, hits, misses)` telemetry for the guest-side text measurement cache.
    ///
    /// # Returns
    ///
    /// - `(usize, u64, u64)` - Tuple of `(cached_entries, hits, misses)`.
    pub fn text_measure_cache_stats() -> (usize, u64, u64) {
        GUEST_TEXT_CACHE.with(|cell: &RefCell<GuestTextMeasureCache>| {
            let Ok(cache) = cell.try_borrow() else {
                return (0, 0, 0);
            };
            let (hits, misses): (u64, u64) = cache.stats();
            (cache.len(), hits, misses)
        })
    }

    /// Returns host wall-clock Unix epoch milliseconds via `"euv_host::now_unix_ms"` (or system time on native).
    ///
    /// # Returns
    ///
    /// - `u64` - Unix epoch milliseconds.
    pub fn host_now_unix_ms() -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe { guest_host_now_unix_ms() }
        }
        #[cfg(all(not(target_arch = "wasm32"), not(feature = "guest-wasm")))]
        {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|dur: Duration| dur.as_millis() as u64)
                .unwrap_or(0)
        }
        #[cfg(all(not(target_arch = "wasm32"), feature = "guest-wasm"))]
        {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|dur: Duration| dur.as_millis() as u64)
                .unwrap_or(0)
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            0
        }
    }

    /// Returns host monotonic clock nanoseconds via `"euv_host::now_monotonic_ns"`.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic nanoseconds.
    pub fn host_now_monotonic_ns() -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe { guest_host_now_monotonic_ns() }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            Self::host_now_unix_ms().saturating_mul(1_000_000)
        }
    }

    /// Fills `dest` with host-supplied random bytes via `"euv_host::random_fill"`.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Destination byte buffer.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when filled cleanly.
    pub fn host_random_fill(dest: &mut [u8]) -> bool {
        if dest.is_empty() {
            return true;
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_random_fill(dest.as_mut_ptr() as usize as u32, dest.len() as u32) == 0
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let mut state: u64 = Self::host_now_monotonic_ns() ^ 0x9e37_79b9_7f4a_7c15u64;
            for byte in dest.iter_mut() {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005u64)
                    .wrapping_add(1_442_695_040_888_963_407u64);
                *byte = (state >> 56) as u8;
            }
            true
        }
    }

    /// Emits a structured log line to the host via `"euv_host::log"`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Severity level code.
    /// - `&str` - UTF-8 log text.
    pub fn host_log(level: u32, message: &str) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        unsafe {
            guest_host_log(
                level,
                message.as_ptr() as usize as u32,
                message.len() as u32,
            );
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: (u32, &str) = (level, message);
        }
    }

    /// Updates the host window cursor icon via `"euv_host::set_cursor"`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Cursor icon discriminant code.
    pub fn host_set_cursor(cursor_code: u32) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        unsafe {
            guest_host_set_cursor(cursor_code);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: u32 = cursor_code;
        }
    }

    /// Updates the host IME candidate rectangle via `"euv_host::set_ime_rect"`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical IME caret/input rectangle.
    pub fn host_set_ime_rect(rect: Rect) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        unsafe {
            guest_host_set_ime_rect(
                rect.get_x(),
                rect.get_y(),
                rect.get_width(),
                rect.get_height(),
            );
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: Rect = rect;
        }
    }

    /// Forwards a serialized host window command via `"euv_host::push_window_command"`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Serialized window command bytes.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when accepted by the host.
    pub fn host_push_window_command(payload: &[u8]) -> bool {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_push_window_command(
                    payload.as_ptr() as usize as u32,
                    payload.len() as u32,
                ) == 0
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: &[u8] = payload;
            true
        }
    }

    /// Sends a structured `GuestUpdaterCommand` from a running guest WASM module to the host shell via `euv_host::push_window_command`.
    ///
    /// # Arguments
    ///
    /// - `&GuestUpdaterCommand` - Updater or proxy control command to execute on the host.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the host accepted the command payload.
    pub fn host_send_updater_command(cmd: &GuestUpdaterCommand) -> bool {
        let Ok(encoded) = cmd.encode_window_command() else {
            return false;
        };
        Self::host_push_window_command(&encoded)
    }

    /// Requests an immediate host frame wakeup via `"euv_host::request_frame_wakeup"`.
    pub fn host_request_frame_wakeup() {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        unsafe {
            guest_host_request_frame_wakeup();
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            notify_frame_needed();
        }
    }

    /// Writes UTF-8 text to the host clipboard via `"euv_host::clipboard_write"`.
    ///
    /// # Arguments
    ///
    /// - `&str` - UTF-8 text to copy.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on success.
    pub fn host_clipboard_write(text: &str) -> bool {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_clipboard_write(text.as_ptr() as usize as u32, text.len() as u32) == 0
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            SystemCapabilities::write_clipboard(text)
        }
    }

    /// Opens an external HTTP/HTTPS URL via `"euv_host::open_external_url"`.
    ///
    /// # Arguments
    ///
    /// - `&str` - External URL string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on success.
    pub fn host_open_external_url(url: &str) -> bool {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_open_external_url(url.as_ptr() as usize as u32, url.len() as u32) == 0
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            SystemCapabilities::open_external_url(url)
        }
    }

    /// Starts an asynchronous host HTTP request via `"euv_host::http_start"`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded HTTP request descriptor bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero request handle on success, or `0` when unsupported.
    pub fn host_http_start(req_bytes: &[u8]) -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_http_start(req_bytes.as_ptr() as usize as u32, req_bytes.len() as u32)
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: &[u8] = req_bytes;
            0
        }
    }

    /// Cancels an active asynchronous host HTTP request via `"euv_host::http_cancel"`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Active request handle returned by `host_http_start`.
    pub fn host_http_cancel(req_id: u64) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        unsafe {
            guest_host_http_cancel(req_id);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: u64 = req_id;
        }
    }

    /// Enqueues a persistent storage operation via `"euv_host::storage_op"`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded storage operation bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Operation handle ID (`0` when unsupported).
    pub fn host_storage_op(op_bytes: &[u8]) -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_storage_op(op_bytes.as_ptr() as usize as u32, op_bytes.len() as u32)
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: &[u8] = op_bytes;
            0
        }
    }

    /// Decodes and caches a host `GuestHostEvent::StorageResult` response correlated by `op_id`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Operation handle returned by `host_storage_op`.
    /// - `bool` - Whether the host returned a stored value.
    /// - `&[u8]` - Raw UTF-8 value payload bytes.
    pub(crate) fn ingest_storage_result(op_id: u64, ok: bool, payload: &[u8]) {
        GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                let _: Option<(String, Option<String>)> =
                    cache.record_storage_result(op_id, ok, payload);
            }
        });
    }

    /// Returns cached entries already synchronized for `namespace` in the guest storage mirror.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sanitized key-value store namespace.
    ///
    /// # Returns
    ///
    /// - `HashMap<String, String>` - Pre-hydrated entries for `namespace`.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn guest_storage_hydrate_namespace(namespace: &str) -> HashMap<String, String> {
        GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            cell.try_borrow()
                .map(|cache: Ref<'_, GuestStorageCache>| cache.hydrate_namespace(namespace))
                .unwrap_or_default()
        })
    }

    /// Resolves `full_key` from the guest storage mirror or dispatches a tracked `GET` operation via `dispatch`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full namespaced key (`"{namespace}:{key}"`).
    /// - `DispatchFn` - Host `storage_op` dispatcher returning a non-zero operation handle.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Decoded UTF-8 value when present in the guest mirror or resolved inline.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn guest_storage_get_with<DispatchFn>(
        full_key: &str,
        dispatch: DispatchFn,
    ) -> Option<String>
    where
        DispatchFn: FnOnce(&[u8]) -> u64,
    {
        let cached: Option<Option<String>> =
            GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
                cell.try_borrow()
                    .ok()
                    .and_then(|cache: Ref<'_, GuestStorageCache>| cache.lookup(full_key))
            });
        if let Some(resolved) = cached {
            return resolved;
        }
        let in_flight: bool = GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            cell.try_borrow()
                .map(|cache: Ref<'_, GuestStorageCache>| cache.is_in_flight(full_key))
                .unwrap_or(false)
        });
        if !in_flight {
            let payload: Vec<u8> = encode_guest_storage_op(KV_GUEST_STORAGE_OP_GET, full_key, "");
            let op_id: u64 = dispatch(&payload);
            if op_id != 0 {
                GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
                    if let Ok(mut cache) = cell.try_borrow_mut()
                        && cache.lookup(full_key).is_none()
                    {
                        cache.record_pending_get(op_id, full_key.to_string());
                    }
                });
            }
        }
        GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            cell.try_borrow()
                .ok()
                .and_then(|cache: Ref<'_, GuestStorageCache>| cache.lookup(full_key))
                .flatten()
        })
    }

    /// Updates the guest storage mirror for `full_key` and dispatches a `SET` operation via `dispatch`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full namespaced key (`"{namespace}:{key}"`).
    /// - `&str` - UTF-8 value to store.
    /// - `DispatchFn` - Host `storage_op` dispatcher.
    ///
    /// # Returns
    ///
    /// - `u64` - Operation handle returned by `dispatch`.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    pub(crate) fn guest_storage_set_with<DispatchFn>(
        full_key: &str,
        value: &str,
        dispatch: DispatchFn,
    ) -> u64
    where
        DispatchFn: FnOnce(&[u8]) -> u64,
    {
        GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.record_set(full_key, value);
            }
        });
        let payload: Vec<u8> = encode_guest_storage_op(KV_GUEST_STORAGE_OP_SET, full_key, value);
        dispatch(&payload)
    }

    /// Removes `full_key` from the guest storage mirror and dispatches a `REMOVE` operation via `dispatch`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Full namespaced key (`"{namespace}:{key}"`).
    /// - `DispatchFn` - Host `storage_op` dispatcher.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Previously cached value in the guest mirror, if present.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    pub(crate) fn guest_storage_remove_with<DispatchFn>(
        full_key: &str,
        dispatch: DispatchFn,
    ) -> Option<String>
    where
        DispatchFn: FnOnce(&[u8]) -> u64,
    {
        let prev: Option<String> = GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            cell.try_borrow_mut()
                .ok()
                .and_then(|mut cache: RefMut<'_, GuestStorageCache>| cache.record_remove(full_key))
        });
        let payload: Vec<u8> = encode_guest_storage_op(KV_GUEST_STORAGE_OP_REMOVE, full_key, "");
        let _: u64 = dispatch(&payload);
        prev
    }

    /// Clears matching namespace entries from the guest storage mirror and dispatches a `CLEAR` operation via `dispatch`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Namespace prefix (`"{namespace}:"`) or empty string.
    /// - `DispatchFn` - Host `storage_op` dispatcher.
    ///
    /// # Returns
    ///
    /// - `u64` - Operation handle returned by `dispatch`.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    pub(crate) fn guest_storage_clear_with<DispatchFn>(prefix: &str, dispatch: DispatchFn) -> u64
    where
        DispatchFn: FnOnce(&[u8]) -> u64,
    {
        GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.record_clear_prefix(prefix);
            }
        });
        let payload: Vec<u8> = encode_guest_storage_op(KV_GUEST_STORAGE_OP_CLEAR, prefix, "");
        dispatch(&payload)
    }

    /// Enqueues a sandboxed filesystem operation via `"euv_host::fs_op"`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded filesystem operation bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Operation handle ID (`0` when unsupported).
    pub fn host_fs_op(op_bytes: &[u8]) -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe { guest_host_fs_op(op_bytes.as_ptr() as usize as u32, op_bytes.len() as u32) }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: &[u8] = op_bytes;
            0
        }
    }

    /// Starts an asynchronous host subprocess via `"euv_host::exec_start"`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded command descriptor bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Subprocess handle ID (`0` when unsupported).
    pub fn host_exec_start(cmd_bytes: &[u8]) -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_exec_start(cmd_bytes.as_ptr() as usize as u32, cmd_bytes.len() as u32)
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: &[u8] = cmd_bytes;
            0
        }
    }

    /// Cancels a running host subprocess via `"euv_host::exec_cancel"`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Subprocess handle ID.
    pub fn host_exec_cancel(proc_id: u64) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        unsafe {
            guest_host_exec_cancel(proc_id);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: u64 = proc_id;
        }
    }

    /// Executes a host audio engine operation via `"euv_host::audio_op"`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Encoded audio operation bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Audio operation handle ID (`0` when unsupported).
    pub fn host_audio_op(op_bytes: &[u8]) -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe { guest_host_audio_op(op_bytes.as_ptr() as usize as u32, op_bytes.len() as u32) }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: &[u8] = op_bytes;
            0
        }
    }

    /// Initiates an asynchronous host clipboard read via `"euv_host::clipboard_read"`.
    ///
    /// # Returns
    ///
    /// - `u64` - Request handle ID delivered via `GuestHostEvent::ClipboardData`.
    pub fn host_clipboard_read() -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe { guest_host_clipboard_read() }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            0
        }
    }

    /// Posts an OS-level notification via `"euv_host::notify"`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Serialized notification payload bytes.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` on success.
    pub fn host_notify(payload: &[u8]) -> bool {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_notify(payload.as_ptr() as usize as u32, payload.len() as u32) == 0
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: &[u8] = payload;
            true
        }
    }

    /// Triggers a tactile haptic pattern via `"euv_host::haptic"`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Haptic pattern discriminant code.
    pub fn host_haptic(kind: u32) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        unsafe {
            guest_host_haptic(kind);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: u32 = kind;
        }
    }

    /// Registers an RGBA8 image texture in the host cache via `"euv_host::register_image"`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Image width in pixels.
    /// - `u32` - Image height in pixels.
    /// - `&[u8]` - Tightly packed RGBA8 pixel slice (`width * height * 4`).
    ///
    /// # Returns
    ///
    /// - `u64` - Non-zero host image handle on success, or `0` on failure.
    pub fn host_register_image(width: u32, height: u32, rgba: &[u8]) -> u64 {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            unsafe {
                guest_host_register_image(
                    width,
                    height,
                    rgba.as_ptr() as usize as u32,
                    rgba.len() as u32,
                )
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: (u32, u32, &[u8]) = (width, height, rgba);
            0
        }
    }

    /// Releases a previously registered host image texture via `"euv_host::release_image"`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Host image handle returned by `host_register_image`.
    pub fn host_release_image(image_id: u64) {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        unsafe {
            guest_host_release_image(image_id);
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            let _: u64 = image_id;
        }
    }

    /// Writes `bytes` into an offset allocated by `GuestSdkHost::alloc` on native test targets (`false` on WebAssembly).
    ///
    /// # Arguments
    ///
    /// - `i32` - Arena offset returned by `GuestSdkHost::alloc`.
    /// - `&[u8]` - Source bytes to copy.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when written cleanly.
    pub fn native_write_bytes(ptr: i32, bytes: &[u8]) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if ptr <= 0 {
                return false;
            }
            GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                cell.try_borrow_mut()
                    .map(|mut state: RefMut<'_, GuestSdkHarnessState>| {
                        state.native_arena.write_bytes(ptr as u32, bytes)
                    })
                    .unwrap_or(false)
            })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (i32, &[u8]) = (ptr, bytes);
            false
        }
    }

    /// Reads `len` bytes from an offset inside the native test arena (`None` on WebAssembly).
    ///
    /// # Arguments
    ///
    /// - `i32` - Source arena offset.
    /// - `usize` - Byte length to read.
    ///
    /// # Returns
    ///
    /// - `Option<Vec<u8>>` - Copied bytes when in bounds.
    pub fn native_read_bytes(ptr: i32, len: usize) -> Option<Vec<u8>> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if ptr <= 0 && len > 0 {
                return None;
            }
            GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let state: Ref<'_, GuestSdkHarnessState> = cell.try_borrow().ok()?;
                state
                    .native_arena
                    .read_bytes(ptr as u32, len)
                    .map(|slice: &[u8]| slice.to_vec())
            })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: (i32, usize) = (ptr, len);
            None
        }
    }

    /// Reads a little-endian `u32` from an offset inside the native test arena (`None` on WebAssembly).
    ///
    /// # Arguments
    ///
    /// - `i32` - Source arena offset.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Decoded `u32` value when in bounds.
    pub fn native_read_u32(ptr: i32) -> Option<u32> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if ptr <= 0 {
                return None;
            }
            GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let state: Ref<'_, GuestSdkHarnessState> = cell.try_borrow().ok()?;
                state.native_arena.read_u32(ptr as u32)
            })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: i32 = ptr;
            None
        }
    }

    /// Resets the harness arena, app slot, and cached buffers cleanly between test cases across all targets.
    pub fn native_reset() {
        let dropped: Option<Box<dyn Any>> =
            GUEST_SDK_HARNESS.with(|cell: &RefCell<GuestSdkHarnessState>| {
                let Ok(mut state) = cell.try_borrow_mut() else {
                    return None;
                };
                let taken: Option<Box<dyn Any>> = state.app.take();
                state.display_list.reset(Size::default(), 1.0);
                state.render_buf.clear();
                state.snapshot_buf.clear();
                #[cfg(not(target_arch = "wasm32"))]
                state.native_arena.reset();
                #[cfg(target_arch = "wasm32")]
                state.wasm_allocs.clear();
                taken
            });
        drop(dropped);
        GUEST_TEXT_CACHE.with(|cell: &RefCell<GuestTextMeasureCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.clear();
            }
        });
        GUEST_STORAGE_CACHE.with(|cell: &RefCell<GuestStorageCache>| {
            if let Ok(mut cache) = cell.try_borrow_mut() {
                cache.clear();
            }
        });
    }
}
