use super::*;

/// Display formatting for `PlatformError`.
impl fmt::Display for PlatformError {
    /// Formats `PlatformError` into a human-readable diagnostic message.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error value.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, factor_val: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::WindowNotFound(id) => write!(factor_val, "{ERR_WINDOW_NOT_FOUND}: {id}"),
            Self::InitializationFailed(msg) => {
                write!(factor_val, "{ERR_NATIVE_INIT_FAILED}: {msg}")
            }
            Self::SurfaceError(msg) => write!(factor_val, "{ERR_SURFACE_UNAVAILABLE}: {msg}"),
            Self::Unsupported(msg) => write!(factor_val, "{msg}"),
        }
    }
}

/// Standard `Error` marker implementation for `PlatformError`.
impl Error for PlatformError {}

/// Panic-safe teardown restoring the previous thread-local live-resize trampoline on drop.
impl Drop for LiveResizeTrampolineGuard {
    /// Restores the previously installed thread-local live-resize callback unconditionally.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dropping trampoline guard.
    fn drop(&mut self) {
        let Self { previous } = self;
        let prev: Option<LiveResizeTrampolineEntry> = *previous;
        LIVE_RESIZE_TRAMPOLINE.with(|slot: &Cell<Option<LiveResizeTrampolineEntry>>| {
            slot.set(prev);
        });
    }
}

/// Helper accessors for `GpuFrameSubmission`.
impl GpuFrameSubmission {
    /// Returns a borrowed reference to the optional R8 glyph atlas upload payload.
    ///
    /// # Returns
    ///
    /// - `Option<&DirectGpuAtlasUpload>` - Borrowed R8 glyph atlas payload when present.
    #[must_use]
    pub fn glyph_atlas_r8_ref(&self) -> Option<&DirectGpuAtlasUpload> {
        let Self { glyph_atlas_r8, .. } = self;
        glyph_atlas_r8.as_ref()
    }

    /// Returns a borrowed reference to the optional packed RGBA8 image atlas upload payload.
    ///
    /// # Returns
    ///
    /// - `Option<&DirectGpuAtlasUpload>` - Borrowed RGBA8 image atlas payload when present.
    #[must_use]
    pub fn image_atlas_rgba8_ref(&self) -> Option<&DirectGpuAtlasUpload> {
        let Self {
            image_atlas_rgba8, ..
        } = self;
        image_atlas_rgba8.as_ref()
    }

    /// Returns a borrowed reference to the optional hardware GPU offscreen scene pass (`OceanFluid` or `World3d`).
    ///
    /// # Returns
    ///
    /// - `Option<&DirectGpuScenePass>` - Borrowed offscreen GPU scene pass when present.
    #[must_use]
    pub fn gpu_scene_pass_ref(&self) -> Option<&DirectGpuScenePass> {
        let Self { gpu_scene_pass, .. } = self;
        gpu_scene_pass.as_ref()
    }

    /// Attaches an optional hardware GPU offscreen scene pass (`OceanFluid` or `World3d`).
    ///
    /// # Arguments
    ///
    /// - `Option<DirectGpuScenePass>` - Offscreen GPU scene pass executed before UI compositing.
    pub fn set_gpu_scene_pass(&mut self, pass: Option<DirectGpuScenePass>) {
        let Self { gpu_scene_pass, .. } = self;
        *gpu_scene_pass = pass;
    }

    /// Attaches an optional R8 glyph atlas upload payload and its dirty sub-rectangles.
    ///
    /// # Arguments
    ///
    /// - `Option<DirectGpuAtlasUpload>` - Backing R8 glyph atlas upload payload.
    /// - `Vec<PixelDirtyRect>` - Dirty sub-rectangles pending GPU upload.
    pub fn set_glyph_atlas_payload(
        &mut self,
        atlas: Option<DirectGpuAtlasUpload>,
        dirty_rects: Vec<PixelDirtyRect>,
    ) {
        let Self {
            glyph_atlas_r8,
            glyph_dirty_rects,
            ..
        } = self;
        *glyph_atlas_r8 = atlas;
        *glyph_dirty_rects = dirty_rects;
    }

    /// Attaches an optional RGBA8 image atlas upload payload and its dirty sub-rectangles.
    ///
    /// # Arguments
    ///
    /// - `Option<DirectGpuAtlasUpload>` - Backing RGBA8 image atlas upload payload.
    /// - `Vec<PixelDirtyRect>` - Dirty sub-rectangles pending GPU upload.
    pub fn set_image_atlas_payload(
        &mut self,
        atlas: Option<DirectGpuAtlasUpload>,
        dirty_rects: Vec<PixelDirtyRect>,
    ) {
        let Self {
            image_atlas_rgba8,
            image_dirty_rects,
            ..
        } = self;
        *image_atlas_rgba8 = atlas;
        *image_dirty_rects = dirty_rects;
    }

    /// Returns total 64-byte primitive instance count across all queued `GpuBatch` records.
    ///
    /// # Returns
    ///
    /// - `usize` - Total primitive instance count.
    #[must_use]
    pub fn total_primitive_count(&self) -> usize {
        self.get_batches()
            .iter()
            .map(|batch: &GpuBatch| {
                batch
                    .get_primitives()
                    .len()
                    .max(batch.get_instances().len())
            })
            .sum()
    }

    /// Converts this `GpuFrameSubmission` into a flattened `DirectGpuFrameBatch` for DXGI/D3D11 and EGL/GLES3 direct presentation.
    ///
    /// # Returns
    ///
    /// - `DirectGpuFrameBatch` - Flattened 64-byte primitive and atlas batch ready for native GPU submission.
    #[must_use]
    pub fn to_direct_gpu_frame_batch(&self) -> DirectGpuFrameBatch {
        let viewport_width: u32 = self.get_width().max(1);
        let viewport_height: u32 = self.get_height().max(1);
        let clear: Color = self.get_clear_color();
        let clear_rgba: [f32; 4] = [
            f32::from(clear.get_red()) / 255.0,
            f32::from(clear.get_green()) / 255.0,
            f32::from(clear.get_blue()) / 255.0,
            f32::from(clear.get_alpha()) / 255.0,
        ];
        let total_prims: usize = self.total_primitive_count();
        let mut primitives: Vec<GpuPrimitiveInstance> = Vec::with_capacity(total_prims);
        let mut draw_ranges: Vec<DirectGpuBatchRange> =
            Vec::with_capacity(self.get_batches().len());
        for batch in self.get_batches() {
            let batch_prims: &[GpuPrimitiveInstance] = batch.get_primitives().as_slice();
            if batch_prims.is_empty() {
                continue;
            }
            let base_instance: u32 = primitives.len() as u32;
            let instance_count: u32 = batch_prims.len() as u32;
            primitives.extend_from_slice(batch_prims);
            let (scissor_x, scissor_y, scissor_w, scissor_h): (u32, u32, u32, u32) =
                compute_clamped_scissor_rect(batch.get_scissor(), viewport_width, viewport_height);
            let scroll: [f32; 2] = batch.get_scroll_offset();
            draw_ranges.push(DirectGpuBatchRange {
                base_instance,
                instance_count,
                scissor_x,
                scissor_y,
                scissor_w,
                scissor_h,
                scroll_x: scroll[0],
                scroll_y: scroll[1],
                texture_slot: batch.get_texture_slot(),
                layer_id: batch.get_layer_id(),
                pad: [0, 0],
            });
        }
        let glyph_r8_atlas: Option<DirectGpuAtlasUpload> = self.glyph_atlas_r8_ref().cloned();
        let image_rgba8_atlas: Option<DirectGpuAtlasUpload> = self.image_atlas_rgba8_ref().cloned();
        let glyph_bytes: usize = glyph_r8_atlas
            .as_ref()
            .map_or(0, |atlas: &DirectGpuAtlasUpload| atlas.get_pixels().len());
        let image_bytes: usize = image_rgba8_atlas
            .as_ref()
            .map_or(0, |atlas: &DirectGpuAtlasUpload| atlas.get_pixels().len());
        let instance_upload_bytes: usize = primitives
            .len()
            .saturating_mul(size_of::<GpuPrimitiveInstance>())
            .saturating_add(glyph_bytes)
            .saturating_add(image_bytes);
        DirectGpuFrameBatch {
            viewport_width,
            viewport_height,
            clear_rgba,
            primitives,
            draw_ranges,
            backdrop_blurs: self.get_blur_passes().clone(),
            glyph_r8_atlas,
            image_rgba8_atlas,
            instance_upload_bytes,
            cpu_mirror_active: false,
            upload_strategy: MobileUploadStrategy::DirectGpu,
        }
    }
}

/// Zero-allocation frame payload reset helpers for `GpuPbrScenePass`.
impl GpuPbrScenePass {
    /// Clears per-frame instance, batch, material, skinning, morph, local light, and mip-upload buffers while retaining heap capacity and invalidating revision-cached table stamps.
    pub fn clear_frame_payloads(&mut self) {
        self.get_mut_materials().clear();
        self.get_mut_instances().clear();
        self.get_mut_draw_batches().clear();
        self.get_mut_bone_matrices().clear();
        self.get_mut_morph_weights().clear();
        self.get_mut_local_lights().clear();
        self.get_mut_texture_uploads().clear();
        self.set_stats(GpuPbrCullStats::default());
        self.set_tables_revision_valid(false);
    }

    /// Clears only transient per-frame draw payloads while preserving revision-cached `materials` and `local_lights` tables across frames.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable PBR scene pass reference.
    pub(crate) fn clear_transient_draw_payloads(&mut self) {
        self.get_mut_instances().clear();
        self.get_mut_draw_batches().clear();
        self.get_mut_bone_matrices().clear();
        self.get_mut_morph_weights().clear();
        self.get_mut_texture_uploads().clear();
        self.set_stats(GpuPbrCullStats::default());
    }
}

/// Default isolated in-memory storage handle for `PlatformStorageHandle`.
impl Default for PlatformStorageHandle {
    /// Creates an isolated empty in-memory `PlatformStorageHandle`.
    ///
    /// # Returns
    ///
    /// - `Self` - Isolated in-memory storage handle.
    fn default() -> Self {
        Self::in_memory()
    }
}

/// Cross-platform persistent key-value storage constructors and operations for `PlatformStorageHandle`.
impl PlatformStorageHandle {
    /// Creates an isolated thread-safe in-memory key-value storage handle (ideal for `HeadlessPlatform` and unit tests).
    ///
    /// # Returns
    ///
    /// - `Self` - New in-memory storage handle.
    #[must_use]
    pub fn in_memory() -> Self {
        Self {
            backend: PlatformStorageBackend::InMemory(Arc::new(RwLock::new(HashMap::new()))),
        }
    }

    /// Creates a storage handle sharing an existing `Arc<RwLock<HashMap<String, String>>>` mirror map.
    ///
    /// # Arguments
    ///
    /// - `Arc<RwLock<HashMap<String, String>>>` - Shared backing key-value map.
    ///
    /// # Returns
    ///
    /// - `Self` - Shared in-memory storage handle.
    #[must_use]
    pub fn from_shared_map(map: Arc<RwLock<HashMap<String, String>>>) -> Self {
        Self {
            backend: PlatformStorageBackend::InMemory(map),
        }
    }

    /// Creates the unified default persistent storage handle for the active host platform without any target `#[cfg]` code in apps.
    ///
    /// # Returns
    ///
    /// - `Self` - Platform-appropriate persistent storage handle (`NSUserDefaults` on iOS, `localStorage` on Web, atomic JSON on Desktop/Android/HarmonyOS).
    #[must_use]
    pub fn platform_default() -> Self {
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            Self::web_local_storage()
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            Self::guest_host()
        }
        #[cfg(target_os = "ios")]
        {
            Self::apple_user_defaults()
        }
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "ios")))]
        {
            Self::disk_json()
        }
    }

    /// Creates a unified persistent storage handle scoped to `namespace` across all platforms.
    ///
    /// # Arguments
    ///
    /// - `&str` - Logical storage namespace identifier (e.g. `"euv-app"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Persistent storage handle for `namespace`.
    #[must_use]
    pub fn persistent(namespace: &str) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let clean_ns: String = namespace
                .trim()
                .chars()
                .map(|c: char| {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let safe_ns: &str = if clean_ns.is_empty() {
                STORAGE_DEFAULT_NAMESPACE
            } else {
                clean_ns.as_str()
            };
            let base_dir: PathBuf = resolve_default_prefs_path()
                .and_then(|p: PathBuf| p.parent().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."));
            let scoped: PathBuf = base_dir.join(format!("{safe_ns}.json"));
            Self::disk_json_at(scoped)
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let _: &str = namespace;
            Self::web_local_storage()
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: &str = namespace;
            Self::guest_host()
        }
    }

    /// Creates a unified persistent storage handle targeting an explicit filesystem `path` on native hosts (falling back to platform web storage on `wasm32`).
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Explicit storage file path on native targets.
    ///
    /// # Returns
    ///
    /// - `Self` - Persistent storage handle.
    #[must_use]
    pub fn persistent_at(path: PathBuf) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::disk_json_at(path)
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let _: PathBuf = path;
            Self::web_local_storage()
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            let _: PathBuf = path;
            Self::guest_host()
        }
    }

    /// Creates a persistent disk-backed atomic JSON storage handle using the OS standard preferences location (or `EUV_PREFS_PATH`).
    ///
    /// # Returns
    ///
    /// - `Self` - Disk-backed JSON storage handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub(crate) fn disk_json() -> Self {
        Self {
            backend: PlatformStorageBackend::DiskJson(None),
        }
    }

    /// Creates a persistent disk-backed atomic JSON storage handle targeting an explicit file `path`.
    ///
    /// # Arguments
    ///
    /// - `PathBuf` - Explicit JSON file path to read and atomically write.
    ///
    /// # Returns
    ///
    /// - `Self` - Disk-backed JSON storage handle targeting `path`.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub(crate) fn disk_json_at(path: PathBuf) -> Self {
        Self {
            backend: PlatformStorageBackend::DiskJson(Some(path)),
        }
    }

    /// Creates a browser `window.localStorage` storage handle with automatic in-memory fallback when restricted.
    ///
    /// # Returns
    ///
    /// - `Self` - Web `localStorage` storage handle.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn web_local_storage() -> Self {
        Self {
            backend: PlatformStorageBackend::WebLocalStorage(Arc::new(RwLock::new(HashMap::new()))),
        }
    }

    /// Creates an iOS `NSUserDefaults.standardUserDefaults` storage handle with automatic in-memory fallback.
    ///
    /// # Returns
    ///
    /// - `Self` - Apple `NSUserDefaults` storage handle.
    #[cfg(target_os = "ios")]
    #[must_use]
    pub(crate) fn apple_user_defaults() -> Self {
        Self {
            backend: PlatformStorageBackend::AppleUserDefaults(Arc::new(RwLock::new(
                HashMap::new(),
            ))),
        }
    }

    /// Creates a guest WASM storage handle mirroring mutations to the host's persistent storage via `GuestSdkHost::host_storage_op`.
    ///
    /// # Returns
    ///
    /// - `Self` - Host-mirrored guest storage handle.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    #[must_use]
    pub(crate) fn guest_host() -> Self {
        Self {
            backend: PlatformStorageBackend::GuestHost(Arc::new(RwLock::new(HashMap::new()))),
        }
    }

    /// Reads a UTF-8 value associated with `key` from persistent storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Storage handle reference.
    /// - `&str` - Preference key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<String> {
        let Self { backend } = self;
        match backend {
            PlatformStorageBackend::InMemory(map) => safe_rwlock_read(map).and_then(
                |guard: RwLockReadGuard<'_, HashMap<String, String>>| guard.get(key).cloned(),
            ),
            #[cfg(not(target_arch = "wasm32"))]
            PlatformStorageBackend::DiskJson(custom_path) => {
                disk_prefs_get(custom_path.as_deref(), key)
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            PlatformStorageBackend::WebLocalStorage(fallback) => web_local_storage_get(key)
                .or_else(|| {
                    safe_rwlock_read(fallback).and_then(
                        |guard: RwLockReadGuard<'_, HashMap<String, String>>| {
                            guard.get(key).cloned()
                        },
                    )
                }),
            #[cfg(target_os = "ios")]
            PlatformStorageBackend::AppleUserDefaults(fallback) => ios_user_defaults_get(key)
                .or_else(|| {
                    safe_rwlock_read(fallback).and_then(
                        |guard: RwLockReadGuard<'_, HashMap<String, String>>| {
                            guard.get(key).cloned()
                        },
                    )
                }),
            #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
            PlatformStorageBackend::GuestHost(cache) => {
                if let Some(found) =
                    GuestSdkHost::guest_storage_get_with(key, GuestSdkHost::host_storage_op)
                {
                    if let Some(guard) = safe_rwlock_write(cache) {
                        let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                        let _: Option<String> = guard.insert(key.to_string(), found.clone());
                    }
                    return Some(found);
                }
                if let Some(guard) = safe_rwlock_write(cache) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.remove(key);
                }
                None
            }
        }
    }

    /// Persists a UTF-8 `value` under `key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Storage handle reference.
    /// - `&str` - Preference key.
    /// - `&str` - Preference value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    pub fn set(&self, key: &str, value: &str) -> Result<(), PlatformError> {
        let Self { backend } = self;
        match backend {
            PlatformStorageBackend::InMemory(map) => {
                if let Some(guard) = safe_rwlock_write(map) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.insert(key.to_string(), value.to_string());
                }
                Ok(())
            }
            #[cfg(not(target_arch = "wasm32"))]
            PlatformStorageBackend::DiskJson(custom_path) => {
                disk_prefs_set(custom_path.as_deref(), key, value)
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            PlatformStorageBackend::WebLocalStorage(fallback) => {
                if let Some(guard) = safe_rwlock_write(fallback) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.insert(key.to_string(), value.to_string());
                }
                let _: bool = web_local_storage_set(key, value);
                Ok(())
            }
            #[cfg(target_os = "ios")]
            PlatformStorageBackend::AppleUserDefaults(fallback) => {
                if let Some(guard) = safe_rwlock_write(fallback) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.insert(key.to_string(), value.to_string());
                }
                let _: bool = ios_user_defaults_set(key, value);
                Ok(())
            }
            #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
            PlatformStorageBackend::GuestHost(cache) => {
                if let Some(guard) = safe_rwlock_write(cache) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.insert(key.to_string(), value.to_string());
                }
                let _: u64 =
                    GuestSdkHost::guest_storage_set_with(key, value, GuestSdkHost::host_storage_op);
                Ok(())
            }
        }
    }

    /// Removes `key` from persistent storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Storage handle reference.
    /// - `&str` - Preference key to remove.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    pub fn remove(&self, key: &str) -> Result<(), PlatformError> {
        let Self { backend } = self;
        match backend {
            PlatformStorageBackend::InMemory(map) => {
                if let Some(guard) = safe_rwlock_write(map) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.remove(key);
                }
                Ok(())
            }
            #[cfg(not(target_arch = "wasm32"))]
            PlatformStorageBackend::DiskJson(custom_path) => {
                disk_prefs_remove(custom_path.as_deref(), key)
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            PlatformStorageBackend::WebLocalStorage(fallback) => {
                if let Some(guard) = safe_rwlock_write(fallback) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.remove(key);
                }
                let _: bool = web_local_storage_remove(key);
                Ok(())
            }
            #[cfg(target_os = "ios")]
            PlatformStorageBackend::AppleUserDefaults(fallback) => {
                if let Some(guard) = safe_rwlock_write(fallback) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.remove(key);
                }
                let _: bool = ios_user_defaults_remove(key);
                Ok(())
            }
            #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
            PlatformStorageBackend::GuestHost(cache) => {
                if let Some(guard) = safe_rwlock_write(cache) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    let _: Option<String> = guard.remove(key);
                }
                let _: Option<String> =
                    GuestSdkHost::guest_storage_remove_with(key, GuestSdkHost::host_storage_op);
                Ok(())
            }
        }
    }

    /// Removes all keys from persistent storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Storage handle reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    pub fn clear(&self) -> Result<(), PlatformError> {
        let Self { backend } = self;
        match backend {
            PlatformStorageBackend::InMemory(map) => {
                if let Some(guard) = safe_rwlock_write(map) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    guard.clear();
                }
                Ok(())
            }
            #[cfg(not(target_arch = "wasm32"))]
            PlatformStorageBackend::DiskJson(custom_path) => {
                disk_prefs_clear(custom_path.as_deref())
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            PlatformStorageBackend::WebLocalStorage(fallback) => {
                if let Some(guard) = safe_rwlock_write(fallback) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    guard.clear();
                }
                let _: bool = web_local_storage_clear();
                Ok(())
            }
            #[cfg(target_os = "ios")]
            PlatformStorageBackend::AppleUserDefaults(fallback) => {
                if let Some(guard) = safe_rwlock_write(fallback) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    guard.clear();
                }
                Ok(())
            }
            #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
            PlatformStorageBackend::GuestHost(cache) => {
                if let Some(guard) = safe_rwlock_write(cache) {
                    let mut guard: RwLockWriteGuard<'_, HashMap<String, String>> = guard;
                    guard.clear();
                }
                let _: u64 =
                    GuestSdkHost::guest_storage_clear_with("", GuestSdkHost::host_storage_op);
                Ok(())
            }
        }
    }
}

/// Extended static associated API wrappers on `GpuFrameSubmission`.
impl GpuFrameSubmission {
    /// Detects the compile-time target `PlatformKind` for the current binary.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - Active platform kind (`iPadOS` is refined dynamically on iOS via `UIDevice`).
    #[must_use]
    pub fn detect_current_platform() -> PlatformKind {
        detect_current_platform()
    }

    /// Instantiates a ready-to-use `PlatformBackend` for any explicit `PlatformKind` uniformly across all hosts.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Target execution platform kind.
    ///
    /// # Returns
    ///
    /// - `Box<dyn PlatformBackend>` - Concrete native, adaptive, or emulated platform backend.
    #[must_use]
    pub fn create_platform_for_kind(kind: PlatformKind) -> Box<dyn PlatformBackend> {
        create_platform_for_kind(kind)
    }

    /// Packs a sub-rectangle of an RGBA8 `Framebuffer` into tightly contiguous BGRA8 (or opaque BGRX8) bytes reusing `out`'s buffer capacity.
    ///
    /// # Arguments
    ///
    /// - `&Framebuffer` - Source RGBA8 framebuffer.
    /// - `u32` - Inclusive left pixel coordinate.
    /// - `u32` - Inclusive top pixel coordinate.
    /// - `u32` - Sub-rectangle width in pixels.
    /// - `u32` - Sub-rectangle height in pixels.
    /// - `bool` - When `true`, forces output alpha channel to `0xFF` (`XRGB8888`).
    /// - `&mut Vec<u8>` - Reusable destination staging buffer filled in place.
    pub fn pack_rgba_subrect_to_bgra_into(
        framebuffer: &Framebuffer,
        x0: u32,
        y0: u32,
        width: u32,
        height: u32,
        opaque_alpha: bool,
        out: &mut Vec<u8>,
    ) {
        pack_rgba_subrect_to_bgra_into(framebuffer, x0, y0, width, height, opaque_alpha, out)
    }

    /// Normalizes a `DamageRegion` into clamped non-empty physical pixel rectangles `(x, y, width, height)`, reusing `out`'s allocation.
    ///
    /// # Arguments
    ///
    /// - `&Framebuffer` - Source RGBA8 framebuffer providing physical bounds.
    /// - `DamageRegion` - Frame damage region (empty, partial multi-rect, or full-frame).
    /// - `&mut Vec<(u32, u32, u32, u32)>` - Reusable output vector cleared and populated in place.
    pub fn normalize_damage_rects_into(
        framebuffer: &Framebuffer,
        damage: DamageRegion,
        out: &mut Vec<(u32, u32, u32, u32)>,
    ) {
        normalize_damage_rects_into(framebuffer, damage, out)
    }

    /// Packs PBR morph target `[dx, dy, dz, dn]` deltas into a 256-texel-wide `RGBA32F` staging buffer for GLES3/WebGL2 data textures.
    ///
    /// # Arguments
    ///
    /// - `&[[f32; 4]]` - Source morph target vertex deltas.
    /// - `&mut Vec<f32>` - Reusable float staging buffer resized to `rows * 256 * 4`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of 256-texel texture rows populated (`0` when `morph_deltas` is empty).
    #[must_use]
    pub fn pack_pbr_morph_deltas_into(morph_deltas: &[[f32; 4]], out: &mut Vec<f32>) -> usize {
        pack_pbr_morph_deltas_into(morph_deltas, out)
    }

    /// Packs PBR skeletal skinning `4x4` bone matrices into a 256-texel-wide `RGBA32F` staging buffer (`64` bones/row) for GLES3/WebGL2 data textures.
    ///
    /// # Arguments
    ///
    /// - `&[[f32; 16]]` - Source column-major bone matrices.
    /// - `&mut Vec<f32>` - Reusable float staging buffer resized to `rows * 256 * 4`.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of 256-texel texture rows populated (`0` when `bones` is empty).
    #[must_use]
    pub fn pack_pbr_bone_matrices_into(bones: &[[f32; 16]], out: &mut Vec<f32>) -> usize {
        pack_pbr_bone_matrices_into(bones, out)
    }

    /// Flattens `GpuBatch` primitive instances and per-batch scissor/scroll/blur metadata into reusable scratch vectors with zero steady-state allocations.
    ///
    /// # Arguments
    ///
    /// - `&[GpuBatch]` - Ordered direct-GPU draw batches.
    /// - `&mut Vec<GpuPrimitiveInstance>` - Reusable flattened primitive instance buffer.
    /// - `&mut Vec<(u32, u32, Rect, [f32; 2], bool)>` - Reusable `(base_instance, count, scissor, scroll_offset, has_blur)` draw-range buffer.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any batch contains a `PrimKind::BackdropBlur` primitive.
    #[must_use]
    pub fn flatten_gpu_batches_into(
        batches: &[GpuBatch],
        out_prims: &mut Vec<GpuPrimitiveInstance>,
        out_ranges: &mut Vec<(u32, u32, Rect, [f32; 2], bool)>,
    ) -> bool {
        flatten_gpu_batches_into(batches, out_prims, out_ranges)
    }

    /// Parses GTK `settings.ini` contents for `gtk-application-prefer-dark-theme`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw UTF-8 contents of `settings.ini`.
    ///
    /// # Returns
    ///
    /// - `Option<ThemeMode>` - Parsed dark or light preference when declared.
    #[must_use]
    pub fn parse_gtk_settings_ini_theme(contents: &str) -> Option<ThemeMode> {
        parse_gtk_settings_ini_theme(contents)
    }

    /// Resolves Linux desktop appearance from fast non-blocking environment and GTK config hints.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - `EUV_SYSTEM_THEME` override value.
    /// - `Option<&str>` - `GTK_THEME` environment value.
    /// - `Option<&str>` - Secondary desktop hint (`ADW_DEBUG_COLOR_SCHEME` / `QT_STYLE_OVERRIDE` / `KDE_COLOR_SCHEME`).
    /// - `Option<&str>` - Optional contents of `gtk-3.0/settings.ini` or `gtk-4.0/settings.ini`.
    /// - `Option<&str>` - Optional `COLORFGBG` environment value.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Resolved Linux appearance mode (`ThemeMode::Light` fallback).
    #[must_use]
    pub fn parse_linux_theme_hints(
        euv_theme: Option<&str>,
        gtk_theme: Option<&str>,
        desktop_hint: Option<&str>,
        gtk_ini: Option<&str>,
        colorfgbg: Option<&str>,
    ) -> ThemeMode {
        parse_linux_theme_hints(euv_theme, gtk_theme, desktop_hint, gtk_ini, colorfgbg)
    }

    /// Converts an optional Windows `AppsUseLightTheme` `REG_DWORD` registry value into `ThemeMode` (`Some(0) => Dark`, otherwise `=> Light`).
    ///
    /// # Arguments
    ///
    /// - `Option<u32>` - Registry value read from `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Resolved Windows appearance mode.
    #[must_use]
    pub fn parse_windows_light_theme_registry(reg_value: Option<u32>) -> ThemeMode {
        parse_windows_light_theme_registry(reg_value)
    }

    /// Detects active Linux desktop light/dark appearance via fast non-blocking environment and GTK config inspection (`ThemeMode::Light` fallback on WebAssembly).
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Detected Linux appearance mode.
    #[must_use]
    pub fn detect_linux_system_theme() -> ThemeMode {
        #[cfg(not(target_arch = "wasm32"))]
        {
            detect_linux_system_theme()
        }
        #[cfg(target_arch = "wasm32")]
        {
            ThemeMode::Light
        }
    }

    /// Decodes one Win32 `WM_CHAR` UTF-16 code unit into a Unicode scalar, buffering high surrogates (`0xD800..=0xDBFF`) until the matching low surrogate (`0xDC00..=0xDFFF`) arrives.
    ///
    /// # Arguments
    ///
    /// - `&mut Option<u16>` - Pending high surrogate slot carried across consecutive `WM_CHAR` messages.
    /// - `u16` - Incoming UTF-16 code unit from Win32 `WM_CHAR` `wParam`.
    ///
    /// # Returns
    ///
    /// - `Option<char>` - Decoded non-control Unicode scalar (including supplementary-plane emoji), or `None` when awaiting a trailing surrogate or filtering control codes.
    #[must_use]
    pub fn decode_utf16_wm_char(pending_high: &mut Option<u16>, code_unit: u16) -> Option<char> {
        decode_utf16_wm_char(pending_high, code_unit)
    }
}
