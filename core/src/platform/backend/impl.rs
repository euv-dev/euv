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
    /// Clears per-frame instance, batch, material, skinning, morph, local light, and mip-upload buffers while retaining heap capacity.
    pub fn clear_frame_payloads(&mut self) {
        self.get_mut_materials().clear();
        self.get_mut_instances().clear();
        self.get_mut_draw_batches().clear();
        self.get_mut_bone_matrices().clear();
        self.get_mut_morph_weights().clear();
        self.get_mut_local_lights().clear();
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

    /// Creates a persistent disk-backed atomic JSON storage handle using the OS standard preferences location (or `EUV_PREFS_PATH`).
    ///
    /// # Returns
    ///
    /// - `Self` - Disk-backed JSON storage handle.
    #[cfg(not(target_arch = "wasm32"))]
    #[must_use]
    pub fn disk_json() -> Self {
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
    pub fn disk_json_at(path: PathBuf) -> Self {
        Self {
            backend: PlatformStorageBackend::DiskJson(Some(path)),
        }
    }

    /// Creates a browser `window.localStorage` storage handle with automatic in-memory fallback when restricted.
    ///
    /// # Returns
    ///
    /// - `Self` - Web `localStorage` storage handle.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn web_local_storage() -> Self {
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
    pub fn apple_user_defaults() -> Self {
        Self {
            backend: PlatformStorageBackend::AppleUserDefaults(Arc::new(RwLock::new(
                HashMap::new(),
            ))),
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
            #[cfg(target_arch = "wasm32")]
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
            #[cfg(target_arch = "wasm32")]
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
            #[cfg(target_arch = "wasm32")]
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
            #[cfg(target_arch = "wasm32")]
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
        }
    }
}
