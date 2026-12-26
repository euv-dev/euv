use super::*;

/// Probes the host OS for a physical GPU adapter, compiles or loads cached native UI pipelines, and returns handles.
///
/// # Arguments
///
/// - `GraphicsBackend` - Requested graphics backend.
///
/// # Returns
///
/// - `(GpuAdapterInfo, usize, usize, usize)` - Adapter info plus `(device, queue, library)` raw handles.
#[must_use]
pub(crate) fn probe_native_gpu(backend: GraphicsBackend) -> (GpuAdapterInfo, usize, usize, usize) {
    let probed: NativeGpuProbeOutput = probe_native_gpu_full(backend);
    (
        probed.adapter,
        probed.device_handle,
        probed.queue_handle,
        probed.library_handle,
    )
}

/// Probes the host OS for a physical GPU adapter, cached uber-shader & blur pipelines, and fallback textures.
///
/// # Arguments
///
/// - `GraphicsBackend` - Requested graphics backend.
///
/// # Returns
///
/// - `NativeGpuProbeOutput` - Adapter info plus retained device, queue, library, pipeline, and dummy texture handles.
#[must_use]
pub(crate) fn probe_native_gpu_full(backend: GraphicsBackend) -> NativeGpuProbeOutput {
    if backend == GraphicsBackend::Headless || backend == GraphicsBackend::SoftwareCpu {
        return NativeGpuProbeOutput {
            adapter: GpuAdapterInfo::new(backend, GPU_DEVICE_FALLBACK.to_string(), false, false),
            device_handle: 0,
            queue_handle: 0,
            library_handle: 0,
            pipeline_handle: 0,
            blur_pipeline_handle: 0,
            blur_up_pipeline_handle: 0,
            engine3d_pipeline_handle: 0,
            ocean_pipeline_handle: 0,
            scene_ocean_pipeline_handle: 0,
            scene_ocean_sky_pipeline_handle: 0,
            scene_boat_pipeline_handle: 0,
            scene_3d_sky_pipeline_handle: 0,
            scene_3d_mesh_pipeline_handle: 0,
            scene_3d_mesh_alpha_pipeline_handle: 0,
            scene_depth_stencil_handle: 0,
            dummy_r8_tex: 0,
            dummy_rgba8_tex: 0,
            scene_pbr_pipelines: [0; 5],
            #[cfg(any(target_os = "macos", target_os = "ios"))]
            scene_msaa_samples: 1,
        };
    }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        if backend == GraphicsBackend::Metal {
            probe_apple_metal_full(backend)
        } else {
            NativeGpuProbeOutput {
                adapter: GpuAdapterInfo::new(
                    backend,
                    GPU_DEVICE_FALLBACK.to_string(),
                    false,
                    false,
                ),
                device_handle: 0,
                queue_handle: 0,
                library_handle: 0,
                pipeline_handle: 0,
                blur_pipeline_handle: 0,
                blur_up_pipeline_handle: 0,
                engine3d_pipeline_handle: 0,
                ocean_pipeline_handle: 0,
                scene_ocean_pipeline_handle: 0,
                scene_ocean_sky_pipeline_handle: 0,
                scene_boat_pipeline_handle: 0,
                scene_3d_sky_pipeline_handle: 0,
                scene_3d_mesh_pipeline_handle: 0,
                scene_3d_mesh_alpha_pipeline_handle: 0,
                scene_depth_stencil_handle: 0,
                dummy_r8_tex: 0,
                dummy_rgba8_tex: 0,
                scene_pbr_pipelines: [0; 5],
                scene_msaa_samples: 1,
            }
        }
    }
    #[cfg(target_os = "windows")]
    {
        let (adapter, device_handle, queue_handle, library_handle): (
            GpuAdapterInfo,
            usize,
            usize,
            usize,
        ) = probe_windows_d3d12(backend);
        NativeGpuProbeOutput {
            adapter,
            device_handle,
            queue_handle,
            library_handle,
            pipeline_handle: 0,
            blur_pipeline_handle: 0,
            blur_up_pipeline_handle: 0,
            engine3d_pipeline_handle: 0,
            ocean_pipeline_handle: 0,
            scene_ocean_pipeline_handle: 0,
            scene_ocean_sky_pipeline_handle: 0,
            scene_boat_pipeline_handle: 0,
            scene_3d_sky_pipeline_handle: 0,
            scene_3d_mesh_pipeline_handle: 0,
            scene_3d_mesh_alpha_pipeline_handle: 0,
            scene_depth_stencil_handle: 0,
            dummy_r8_tex: 0,
            dummy_rgba8_tex: 0,
            scene_pbr_pipelines: [0; 5],
        }
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        let (adapter, device_handle, queue_handle, library_handle): (
            GpuAdapterInfo,
            usize,
            usize,
            usize,
        ) = probe_vulkan_runtime(backend);
        NativeGpuProbeOutput {
            adapter,
            device_handle,
            queue_handle,
            library_handle,
            pipeline_handle: 0,
            blur_pipeline_handle: 0,
            blur_up_pipeline_handle: 0,
            engine3d_pipeline_handle: 0,
            ocean_pipeline_handle: 0,
            scene_ocean_pipeline_handle: 0,
            scene_ocean_sky_pipeline_handle: 0,
            scene_boat_pipeline_handle: 0,
            scene_3d_sky_pipeline_handle: 0,
            scene_3d_mesh_pipeline_handle: 0,
            scene_3d_mesh_alpha_pipeline_handle: 0,
            scene_depth_stencil_handle: 0,
            dummy_r8_tex: 0,
            dummy_rgba8_tex: 0,
            scene_pbr_pipelines: [0; 5],
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        NativeGpuProbeOutput {
            adapter: GpuAdapterInfo::new(backend, GPU_DEVICE_WEB.to_string(), true, false),
            device_handle: 0,
            queue_handle: 0,
            library_handle: 0,
            pipeline_handle: 0,
            blur_pipeline_handle: 0,
            blur_up_pipeline_handle: 0,
            engine3d_pipeline_handle: 0,
            ocean_pipeline_handle: 0,
            scene_ocean_pipeline_handle: 0,
            scene_ocean_sky_pipeline_handle: 0,
            scene_boat_pipeline_handle: 0,
            scene_3d_sky_pipeline_handle: 0,
            scene_3d_mesh_pipeline_handle: 0,
            scene_3d_mesh_alpha_pipeline_handle: 0,
            scene_depth_stencil_handle: 0,
            dummy_r8_tex: 0,
            dummy_rgba8_tex: 0,
            scene_pbr_pipelines: [0; 5],
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "windows")))]
    #[cfg(not(any(target_os = "linux", target_os = "android", target_arch = "wasm32")))]
    {
        NativeGpuProbeOutput {
            adapter: GpuAdapterInfo::new(backend, GPU_DEVICE_FALLBACK.to_string(), false, false),
            device_handle: 0,
            queue_handle: 0,
            library_handle: 0,
            pipeline_handle: 0,
            blur_pipeline_handle: 0,
            blur_up_pipeline_handle: 0,
            engine3d_pipeline_handle: 0,
            ocean_pipeline_handle: 0,
            scene_ocean_pipeline_handle: 0,
            scene_ocean_sky_pipeline_handle: 0,
            scene_boat_pipeline_handle: 0,
            scene_3d_sky_pipeline_handle: 0,
            scene_3d_mesh_pipeline_handle: 0,
            scene_3d_mesh_alpha_pipeline_handle: 0,
            scene_depth_stencil_handle: 0,
            dummy_r8_tex: 0,
            dummy_rgba8_tex: 0,
            scene_pbr_pipelines: [0; 5],
        }
    }
}

/// Uploads instanced quad buffers and submits a command buffer to the active physical GPU.
///
/// # Arguments
///
/// - `usize` - Raw OS device handle.
/// - `usize` - Raw OS command queue handle.
/// - `&[GpuBatch]` - Compiled instanced draw batches.
///
/// # Returns
///
/// - `usize` - Total GPU instances uploaded and submitted.
pub(crate) fn submit_native_gpu_batches(
    device_handle: usize,
    queue_handle: usize,
    batches: &[GpuBatch],
) -> usize {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        metal_submit_batches(device_handle, queue_handle, batches)
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: (usize, usize) = (device_handle, queue_handle);
        batches
            .iter()
            .map(|blue_val: &GpuBatch| {
                blue_val
                    .get_primitives()
                    .len()
                    .max(blue_val.get_instances().len())
            })
            .sum()
    }
}

/// Uploads packed 64-byte `GpuPrimitiveInstance` streams into a fenced 3-slot ring, encodes real instanced draw calls when a `CAMetalLayer` is bound, and commits.
///
/// # Arguments
///
/// - `&mut NativeGpuDriver` - Mutable GPU driver holding ring slots, pipelines, textures, and surface handle.
/// - `u32` - Physical surface width in pixels.
/// - `u32` - Physical surface height in pixels.
/// - `Color` - Surface clear color.
/// - `&[GpuBatch]` - Ordered instanced draw batches.
/// - `Option<&DirectGpuScenePass>` - Optional borrowed offscreen scene pass overriding staged pass without cloning.
///
/// # Returns
///
/// - `Result<usize, PlatformError>` - Total 64-byte `GpuPrimitiveInstance` records uploaded and submitted, or a transient surface error when presentation cannot be encoded.
pub(crate) fn submit_native_gpu_ring_frame(
    driver: &mut NativeGpuDriver,
    width: u32,
    height: u32,
    clear_color: Color,
    batches: &[GpuBatch],
    scene_pass: Option<&DirectGpuScenePass>,
) -> Result<usize, PlatformError> {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        metal_submit_ring_frame(driver, width, height, clear_color, batches, scene_pass)
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: (
            &mut NativeGpuDriver,
            u32,
            u32,
            Color,
            Option<&DirectGpuScenePass>,
        ) = (driver, width, height, clear_color, scene_pass);
        Ok(batches
            .iter()
            .map(|blue_val: &GpuBatch| {
                blue_val
                    .get_primitives()
                    .len()
                    .max(blue_val.get_instances().len())
            })
            .sum())
    }
}

/// Executes Pass 3 Dual-Kawase `blur_down` + `blur_up` ping-pong passes on the active hardware GPU.
///
/// # Arguments
///
/// - `&mut NativeGpuDriver` - Mutable hardware GPU driver owning both blur pipelines and ping-pong textures.
/// - `u32` - Physical surface width in pixels.
/// - `u32` - Physical surface height in pixels.
/// - `&[GpuBackdropBlurPass]` - Active Dual-Kawase backdrop blur regions.
///
/// # Returns
///
/// - `usize` - Number of blur regions executed on hardware GPU (`0` when unsupported).
pub(crate) fn execute_native_dual_kawase_blur_passes(
    driver: &mut NativeGpuDriver,
    width: u32,
    height: u32,
    blur_passes: &[GpuBackdropBlurPass],
) -> usize {
    if blur_passes.is_empty() || !driver.supports_backdrop_blur_pass() {
        return 0;
    }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        metal_execute_dual_kawase_blur_passes(driver, width, height, blur_passes)
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: (&mut NativeGpuDriver, u32, u32) = (driver, width, height);
        0
    }
}

/// Configures a native `CAMetalLayer` for triple-buffered direct-draw presentation (`framebufferOnly = YES`, `maximumDrawableCount = 3`).
///
/// # Arguments
///
/// - `usize` - Raw OS device handle (`id<MTLDevice>`).
/// - `usize` - Raw `CAMetalLayer*` pointer.
pub(crate) fn configure_native_metal_layer(device_handle: usize, layer_handle: usize) {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        metal_configure_layer(device_handle, layer_handle);
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: (usize, usize) = (device_handle, layer_handle);
    }
}

/// Configures `CAMetalLayer.displaySyncEnabled` on Apple platforms (`false` unlocks uncapped non-blocking hardware presentation on macOS).
///
/// # Arguments
///
/// - `usize` - Raw `CAMetalLayer*` pointer.
/// - `bool` - `true` to enable hardware VRR display sync; `false` for uncapped non-blocking presentation.
pub(crate) fn configure_native_metal_display_sync(layer_handle: usize, enabled: bool) {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        metal_set_layer_display_sync(layer_handle, enabled);
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: (usize, bool) = (layer_handle, enabled);
    }
}

/// Configures `CAMetalLayer.presentsWithTransaction` on Apple platforms so live window resizes commit frames atomically with CoreAnimation transactions.
///
/// # Arguments
///
/// - `usize` - Raw `CAMetalLayer*` pointer.
/// - `bool` - `true` while live resize is active; `false` for uncapped asynchronous submission.
pub(crate) fn configure_native_metal_presents_with_transaction(layer_handle: usize, enabled: bool) {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        metal_set_layer_presents_with_transaction(layer_handle, enabled);
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: (usize, bool) = (layer_handle, enabled);
    }
}

/// Uploads a dirty sub-rectangle of R8 or RGBA8 texels into a resident native GPU texture without full-texture reallocation.
///
/// # Arguments
///
/// - `usize` - Raw OS GPU device handle.
/// - `&mut usize` - Resident native texture handle (`0` triggers lazy creation).
/// - `GpuAtlasPixelFormat` - Target texture format (`R8Unorm` or `Rgba8Unorm`).
/// - `(u32, u32)` - Full backing texture dimensions `(tex_w, tex_h)`.
/// - `(u32, u32, u32, u32)` - Dirty rectangle `(x, y, width, height)`.
/// - `&[u8]` - Tightly or stride-packed source texel bytes.
/// - `usize` - Row stride in bytes of `bytes`.
///
/// # Returns
///
/// - `bool` - `true` when the dirty sub-rectangle was uploaded cleanly.
pub(crate) fn upload_native_texture_dirty_rect(
    device_handle: usize,
    texture_handle: &mut usize,
    format: GpuAtlasPixelFormat,
    tex_dims: (u32, u32),
    dirty_rect: (u32, u32, u32, u32),
    bytes: &[u8],
    bytes_per_row: usize,
) -> bool {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        metal_upload_texture_dirty_rect(
            device_handle,
            texture_handle,
            format,
            tex_dims,
            dirty_rect,
            bytes,
            bytes_per_row,
        )
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: usize = device_handle;
        let _: &mut usize = texture_handle;
        let _: GpuAtlasPixelFormat = format;
        let _: (u32, u32) = tex_dims;
        let _: (u32, u32, u32, u32) = dirty_rect;
        let _: &[u8] = bytes;
        let _: usize = bytes_per_row;
        false
    }
}

/// Retains a single native GPU object handle cleanly so each owning slot holds an independent reference.
///
/// # Arguments
///
/// - `usize` - Raw OS GPU object handle (`0` returns `0`).
///
/// # Returns
///
/// - `usize` - Independently retained GPU object handle.
pub(crate) fn retain_native_gpu_object(handle: usize) -> usize {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        mtl_retain_handle(handle)
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        handle
    }
}

/// Releases a single retained native GPU object handle cleanly on teardown.
///
/// # Arguments
///
/// - `usize` - Retained OS GPU handle (`0` is a no-op).
pub(crate) fn release_native_gpu_object(handle: usize) {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        if handle != 0 {
            let sel: &MetalSelectors = cached_metal_selectors();
            mtl_send_void0(handle as *mut c_void, sel.release as *mut c_void);
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: usize = handle;
    }
}

/// Releases native GPU handles on driver teardown.
///
/// # Arguments
///
/// - `usize` - Raw device handle.
/// - `usize` - Raw command queue handle.
/// - `usize` - Raw shader library handle.
pub(crate) fn release_native_gpu_handles(
    device_handle: usize,
    queue_handle: usize,
    library_handle: usize,
) {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        metal_release_handles(device_handle, queue_handle, library_handle);
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        let _: (usize, usize, usize) = (device_handle, queue_handle, library_handle);
    }
}

/// Returns the latest hardware presentation timestamp in nanoseconds recorded by the GPU driver.
///
/// # Returns
///
/// - `u64` - Presentation timestamp in nanoseconds (`0` before first hardware present).
#[must_use]
pub(crate) fn native_gpu_last_presented_ns() -> u64 {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        METAL_LAST_PRESENTED_NS.load(Ordering::Relaxed)
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        0
    }
}

/// Returns the latest hardware GPU command execution duration in nanoseconds.
///
/// # Returns
///
/// - `u64` - GPU execution duration in nanoseconds (`0` before first completed GPU command buffer).
#[must_use]
pub(crate) fn native_gpu_last_exec_ns() -> u64 {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        METAL_LAST_GPU_EXEC_NS.load(Ordering::Relaxed)
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios")))]
    {
        0
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[link(name = "Metal", kind = "framework")]
unsafe extern "C" {
    /// Creates the default Apple Metal GPU device handle.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `id<MTLDevice>` pointer or null.
    fn MTLCreateSystemDefaultDevice() -> *mut c_void;
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[link(name = "objc")]
unsafe extern "C" {
    /// Looks up an Objective-C class pointer by null-terminated C name.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Null-terminated class name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Objective-C class pointer or null.
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    /// Registers an Objective-C selector by null-terminated C name.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Null-terminated selector name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Registered selector pointer.
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    /// Pushes a scoped Objective-C autorelease pool frame.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Autorelease pool token to pop via `objc_autoreleasePoolPop`.
    pub(crate) fn objc_autoreleasePoolPush() -> *mut c_void;
    /// Pops and drains a scoped Objective-C autorelease pool frame.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Pool token returned by `objc_autoreleasePoolPush`.
    pub(crate) fn objc_autoreleasePoolPop(pool: *mut c_void);
    /// Objective-C dynamic message dispatch entry point.
    pub(crate) fn objc_msgSend();
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
unsafe extern "C" {
    /// Standard Apple `libSystem` class symbol identifying static global Objective-C blocks.
    pub(crate) static _NSConcreteGlobalBlock: c_void;
}

/// Registers an Objective-C selector from a static null-terminated string literal.
///
/// # Arguments
///
/// - `&'static str` - Null-terminated selector name.
///
/// # Returns
///
/// - `*mut c_void` - Registered Objective-C selector pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_sel_cstr(name: &'static str) -> *mut c_void {
    unsafe { sel_registerName(name.as_ptr().cast::<c_char>()) }
}

/// Looks up an Objective-C class from a static null-terminated string literal.
///
/// # Arguments
///
/// - `&'static str` - Null-terminated class name.
///
/// # Returns
///
/// - `*mut c_void` - Objective-C class pointer or null.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_cls_cstr(name: &'static str) -> *mut c_void {
    unsafe { objc_getClass(name.as_ptr().cast::<c_char>()) }
}

/// Allocates an autoreleased `NSString` from a UTF-8 Rust slice.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string.
///
/// # Returns
///
/// - `*mut c_void` - Objective-C `NSString` pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_ns_string(text: &str) -> *mut c_void {
    let Ok(c_text) = CString::new(text) else {
        return null_mut();
    };
    unsafe {
        let cls: *mut c_void = mtl_cls_cstr(MTL_CLS_NS_STRING);
        if cls.is_null() {
            return null_mut();
        }
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        send(cls, mtl_sel_cstr(MTL_SEL_STRING_UTF8), c_text.as_ptr())
    }
}

/// Sends a zero-argument Objective-C message returning a pointer.
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector pointer.
///
/// # Returns
///
/// - `*mut c_void` - Returned Objective-C object pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_send_ptr0(obj: *mut c_void, sel: *mut c_void) -> *mut c_void {
    if obj.is_null() || sel.is_null() {
        return null_mut();
    }
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        send(obj, sel)
    }
}

/// Sends a one-pointer-argument Objective-C message returning a pointer.
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector pointer.
/// - `*mut c_void` - Pointer argument.
///
/// # Returns
///
/// - `*mut c_void` - Returned Objective-C object pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_send_ptr1(obj: *mut c_void, sel: *mut c_void, arg0: *mut c_void) -> *mut c_void {
    if obj.is_null() || sel.is_null() {
        return null_mut();
    }
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        send(obj, sel, arg0)
    }
}

/// Sends a zero-argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_send_void0(obj: *mut c_void, sel: *mut c_void) {
    if obj.is_null() || sel.is_null() {
        return;
    }
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void) =
            transmute(objc_msgSend as *const c_void);
        send(obj, sel);
    }
}

/// Sends a one-pointer-argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector pointer.
/// - `*mut c_void` - Pointer argument.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_send_void_ptr1(obj: *mut c_void, sel: *mut c_void, arg0: *mut c_void) {
    if obj.is_null() || sel.is_null() {
        return;
    }
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
            transmute(objc_msgSend as *const c_void);
        send(obj, sel, arg0);
    }
}

/// Sends a one-`usize`-argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector pointer.
/// - `usize` - Unsigned integer argument (`NSUInteger`).
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_send_void_usize(obj: *mut c_void, sel: *mut c_void, val: usize) {
    if obj.is_null() || sel.is_null() {
        return;
    }
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) =
            transmute(objc_msgSend as *const c_void);
        send(obj, sel, val);
    }
}

/// Sends a one-boolean Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector pointer.
/// - `bool` - Boolean flag converted to Objective-C `BOOL`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_send_void_bool(obj: *mut c_void, sel: *mut c_void, val: bool) {
    if obj.is_null() || sel.is_null() {
        return;
    }
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void, i8) =
            transmute(objc_msgSend as *const c_void);
        send(obj, sel, if val { 1 } else { 0 });
    }
}

/// Sends a zero-argument Objective-C message returning `usize` (`NSUInteger`).
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector pointer.
///
/// # Returns
///
/// - `usize` - Returned `NSUInteger`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_send_usize0(obj: *mut c_void, sel: *mut c_void) -> usize {
    if obj.is_null() || sel.is_null() {
        return 0;
    }
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize =
            transmute(objc_msgSend as *const c_void);
        send(obj, sel)
    }
}

/// Sends a zero-argument Objective-C message returning `f64` (`CFTimeInterval`).
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector pointer.
///
/// # Returns
///
/// - `f64` - Returned floating-point timestamp or duration in seconds.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_send_f64_0(obj: *mut c_void, sel: *mut c_void) -> f64 {
    if obj.is_null() || sel.is_null() {
        return 0.0;
    }
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void) -> f64 =
            transmute(objc_msgSend as *const c_void);
        send(obj, sel)
    }
}

/// Checks whether an Objective-C object responds to `sel`.
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object.
/// - `*mut c_void` - Selector to query.
///
/// # Returns
///
/// - `bool` - `true` when the object implements `sel`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_responds_to_sel(obj: *mut c_void, sel: *mut c_void) -> bool {
    if obj.is_null() || sel.is_null() {
        return false;
    }
    let responds_sel: *mut c_void = cached_metal_selectors().responds_to_sel as *mut c_void;
    unsafe {
        let send: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i8 =
            transmute(objc_msgSend as *const c_void);
        send(obj, responds_sel, sel) != 0
    }
}

/// Retains a non-zero Objective-C handle and returns it as `usize`.
///
/// # Arguments
///
/// - `usize` - Raw Objective-C object handle (`0` returns `0`).
///
/// # Returns
///
/// - `usize` - Retained handle.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn mtl_retain_handle(handle: usize) -> usize {
    if handle == 0 {
        return 0;
    }
    let sel_retain: *mut c_void = cached_metal_selectors().retain as *mut c_void;
    mtl_send_ptr0(handle as *mut c_void, sel_retain) as usize
}

/// Objective-C global block callback invoked by `-[MTLDrawable addPresentedHandler:]` upon display scan-out.
///
/// # Arguments
///
/// - `*mut c_void` - Global block pointer (unused).
/// - `*mut c_void` - Presented `id<MTLDrawable>` pointer.
#[cfg(all(any(target_os = "macos", target_os = "ios"), not(target_abi = "sim")))]
unsafe extern "C" fn metal_presented_handler_invoke(_block: *mut c_void, drawable: *mut c_void) {
    if drawable.is_null() {
        return;
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    let presented_secs: f64 = mtl_send_f64_0(drawable, sel.presented_time as *mut c_void);
    if presented_secs.is_finite() && presented_secs > 0.0 {
        let ns: u64 = (presented_secs * 1_000_000_000.0).round() as u64;
        METAL_LAST_PRESENTED_NS.store(ns, Ordering::Relaxed);
    }
}

/// Objective-C global block callback invoked by `-[MTLCommandBuffer addCompletedHandler:]` on GPU completion.
///
/// # Arguments
///
/// - `*mut c_void` - Global block pointer (unused).
/// - `*mut c_void` - Completed `id<MTLCommandBuffer>` pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
unsafe extern "C" fn metal_completed_handler_invoke(_block: *mut c_void, cmd_buf: *mut c_void) {
    if cmd_buf.is_null() {
        return;
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    let start_s: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_start_time as *mut c_void);
    let end_s: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_end_time as *mut c_void);
    if start_s.is_finite() && end_s.is_finite() && end_s >= start_s {
        let exec_ns: u64 = ((end_s - start_s) * 1_000_000_000.0).round() as u64;
        METAL_LAST_GPU_EXEC_NS.store(exec_ns, Ordering::Relaxed);
        LAST_GPU_RENDER_NS.store(exec_ns, Ordering::Relaxed);
    }
    let _: u64 = COMPLETED_GPU_FENCE.fetch_add(1, Ordering::Release);
}

/// Returns the process-lifetime pinned global Objective-C block pointer for `addPresentedHandler:`.
///
/// # Returns
///
/// - `*mut c_void` - Pointer to static `ObjcGlobalBlock`.
#[cfg(all(any(target_os = "macos", target_os = "ios"), not(target_abi = "sim")))]
fn metal_presented_block_ptr() -> *mut c_void {
    let addr: usize = *METAL_PRESENTED_BLOCK_ADDR.get_or_init(|| {
        let block: Box<ObjcGlobalBlock> = Box::new(ObjcGlobalBlock {
            isa: unsafe { &_NSConcreteGlobalBlock as *const c_void },
            flags: OBJC_BLOCK_IS_GLOBAL,
            reserved: 0,
            invoke: metal_presented_handler_invoke,
            descriptor: &METAL_BLOCK_DESCRIPTOR,
        });
        Box::into_raw(block) as usize
    });
    addr as *mut c_void
}

/// Returns the process-lifetime pinned global Objective-C block pointer for `addCompletedHandler:`.
///
/// # Returns
///
/// - `*mut c_void` - Pointer to static `ObjcGlobalBlock`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_completed_block_ptr() -> *mut c_void {
    let addr: usize = *METAL_COMPLETED_BLOCK_ADDR.get_or_init(|| {
        let block: Box<ObjcGlobalBlock> = Box::new(ObjcGlobalBlock {
            isa: unsafe { &_NSConcreteGlobalBlock as *const c_void },
            flags: OBJC_BLOCK_IS_GLOBAL,
            reserved: 0,
            invoke: metal_completed_handler_invoke,
            descriptor: &METAL_BLOCK_DESCRIPTOR,
        });
        Box::into_raw(block) as usize
    });
    addr as *mut c_void
}

/// Computes a deterministic 64-bit FNV-1a cache key over an archive tag, GPU device name, and shader source slices.
///
/// # Arguments
///
/// - `&str` - Probed Metal GPU device name.
/// - `&str` - Distinct archive partition tag (`"ui-v2"` or `"scene3d-v2"`).
/// - `&[&[u8]]` - Ordered shader source and configuration salt byte slices.
///
/// # Returns
///
/// - `u64` - Deterministic cache key hash.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_pipeline_cache_hash(device_name: &str, archive_tag: &str, chunks: &[&[u8]]) -> u64 {
    let mut hash: u64 = FNV1A_OFFSET_BASIS;
    for chunk in [device_name.as_bytes(), archive_tag.as_bytes()].iter() {
        for &byte in chunk.iter() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(FNV1A_PRIME);
        }
    }
    for chunk in chunks.iter() {
        for &byte in chunk.iter() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(FNV1A_PRIME);
        }
    }
    hash
}

/// Creates a Metal `MTLTexture` (`R8Unorm` or `RGBA8Unorm`) with explicit dimensions for atlases or fallback slots.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `GpuAtlasPixelFormat` - Pixel format to allocate.
/// - `u32` - Texture width in pixels.
/// - `u32` - Texture height in pixels.
///
/// # Returns
///
/// - `usize` - Retained `id<MTLTexture>` pointer or `0` on failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_create_texture(
    device: *mut c_void,
    format: GpuAtlasPixelFormat,
    width: u32,
    height: u32,
) -> usize {
    if device.is_null() {
        return 0;
    }
    let px_fmt: usize = match format {
        GpuAtlasPixelFormat::R8Unorm => MTL_PIXEL_FORMAT_R8_UNORM,
        GpuAtlasPixelFormat::Rgba8Unorm => MTL_PIXEL_FORMAT_RGBA8_UNORM,
    };
    let cls_desc: *mut c_void = mtl_cls_cstr(MTL_CLS_TEX_DESC);
    if cls_desc.is_null() {
        return 0;
    }
    unsafe {
        let send_desc: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
            usize,
            i8,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let desc: *mut c_void = send_desc(
            cls_desc,
            mtl_sel_cstr(MTL_SEL_TEX_2D_DESC),
            px_fmt,
            width.clamp(1, MTL_MAX_TEXTURE_DIM) as usize,
            height.clamp(1, MTL_MAX_TEXTURE_DIM) as usize,
            0,
        );
        if desc.is_null() {
            return 0;
        }
        mtl_send_void_usize(desc, mtl_sel_cstr(MTL_SEL_SET_USAGE), 1);
        let tex: *mut c_void = mtl_send_ptr1(device, mtl_sel_cstr(MTL_SEL_NEW_TEXTURE), desc);
        tex as usize
    }
}

/// Builds a real `MTLRenderPipelineState` with optional `MTLBinaryArchive` disk caching and straight-alpha blending.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `*mut c_void` - Compiled `id<MTLLibrary>` handle.
/// - `&str` - Vertex shader entry function name.
/// - `&str` - Fragment shader entry function name.
/// - `*mut c_void` - Optional `id<MTLBinaryArchive>` handle (null if unsupported).
/// - `bool` - Whether alpha blending should be enabled on color attachment 0.
///
/// # Returns
///
/// - `(usize, bool)` - Tuple `(pipeline_state_handle, functions_found)`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_build_render_pipeline(
    device: *mut c_void,
    library: *mut c_void,
    vs_name: &str,
    fs_name: &str,
    archive: *mut c_void,
    enable_blend: bool,
) -> (usize, bool) {
    metal_build_render_pipeline_with_depth(
        device,
        library,
        vs_name,
        fs_name,
        archive,
        (enable_blend, 0, 1),
    )
}

/// Returns whether the active Metal `MTLDevice` supports hardware multisampling at `sample_count`.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `usize` - Requested MSAA sample count (e.g. `4`).
///
/// # Returns
///
/// - `bool` - `true` when `supportsTextureSampleCount:` reports support.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_device_supports_sample_count(device: *mut c_void, sample_count: usize) -> bool {
    if device.is_null() || sample_count <= 1 {
        return sample_count == 1;
    }
    let sel_check: *mut c_void = mtl_sel_cstr(MTL_SEL_SUPPORTS_TEXTURE_SAMPLE_COUNT);
    if !mtl_responds_to_sel(device, sel_check) {
        return false;
    }
    unsafe {
        let send_check: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> i8 =
            transmute(objc_msgSend as *const c_void);
        send_check(device, sel_check, sample_count) != 0
    }
}

/// Builds a Metal `MTLRenderPipelineState` with optional alpha blending, depth attachment format (`0` = none), and MSAA sample count (`1` or `4`).
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `*mut c_void` - Compiled `id<MTLLibrary>` handle.
/// - `&str` - Vertex shader entry function name.
/// - `&str` - Fragment shader entry function name.
/// - `*mut c_void` - Optional `id<MTLBinaryArchive>` handle.
/// - `(bool, usize, usize)` - Tuple `(enable_blend, depth_pixel_format, sample_count)`.
///
/// # Returns
///
/// - `(usize, bool)` - Tuple `(pipeline_state_handle, functions_found)`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_build_render_pipeline_with_depth(
    device: *mut c_void,
    library: *mut c_void,
    vs_name: &str,
    fs_name: &str,
    archive: *mut c_void,
    pass_cfg: (bool, usize, usize),
) -> (usize, bool) {
    let (enable_blend, depth_pixel_format, sample_count): (bool, usize, usize) = pass_cfg;
    if device.is_null() || library.is_null() {
        return (0, false);
    }
    let sel_rel: *mut c_void = mtl_sel_cstr(MTL_SEL_RELEASE);
    let vs_fn: *mut c_void = mtl_send_ptr1(
        library,
        mtl_sel_cstr(MTL_SEL_NEW_FUNCTION),
        mtl_ns_string(vs_name),
    );
    let fs_fn: *mut c_void = mtl_send_ptr1(
        library,
        mtl_sel_cstr(MTL_SEL_NEW_FUNCTION),
        mtl_ns_string(fs_name),
    );
    let functions_ok: bool = !vs_fn.is_null() && !fs_fn.is_null();
    if !functions_ok {
        if !vs_fn.is_null() {
            mtl_send_void0(vs_fn, sel_rel);
        }
        if !fs_fn.is_null() {
            mtl_send_void0(fs_fn, sel_rel);
        }
        return (0, false);
    }
    let desc_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_PIPELINE_DESC);
    let desc_alloc: *mut c_void = mtl_send_ptr0(desc_cls, mtl_sel_cstr(MTL_SEL_ALLOC));
    let desc: *mut c_void = mtl_send_ptr0(desc_alloc, mtl_sel_cstr(MTL_SEL_INIT));
    if desc.is_null() {
        mtl_send_void0(vs_fn, sel_rel);
        mtl_send_void0(fs_fn, sel_rel);
        return (0, functions_ok);
    }
    mtl_send_void_ptr1(desc, mtl_sel_cstr(MTL_SEL_SET_VERTEX_FUNCTION), vs_fn);
    mtl_send_void_ptr1(desc, mtl_sel_cstr(MTL_SEL_SET_FRAGMENT_FUNCTION), fs_fn);
    let color_atts: *mut c_void = mtl_send_ptr0(desc, mtl_sel_cstr(MTL_SEL_COLOR_ATTACHMENTS));
    let att0: *mut c_void = unsafe {
        let send_idx: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        send_idx(color_atts, mtl_sel_cstr(MTL_SEL_OBJECT_AT_INDEX), 0)
    };
    if !att0.is_null() {
        mtl_send_void_usize(
            att0,
            mtl_sel_cstr(MTL_SEL_SET_PIXEL_FORMAT),
            MTL_PIXEL_FORMAT_BGRA8_UNORM,
        );
        if enable_blend {
            mtl_send_void_bool(att0, mtl_sel_cstr(MTL_SEL_SET_BLENDING_ENABLED), true);
            mtl_send_void_usize(att0, mtl_sel_cstr(MTL_SEL_SET_RGB_BLEND_OP), 0);
            mtl_send_void_usize(att0, mtl_sel_cstr(MTL_SEL_SET_ALPHA_BLEND_OP), 0);
            mtl_send_void_usize(
                att0,
                mtl_sel_cstr(MTL_SEL_SET_SRC_RGB_BLEND),
                MTL_BLEND_FACTOR_SRC_ALPHA,
            );
            mtl_send_void_usize(
                att0,
                mtl_sel_cstr(MTL_SEL_SET_DST_RGB_BLEND),
                MTL_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
            );
            mtl_send_void_usize(
                att0,
                mtl_sel_cstr(MTL_SEL_SET_SRC_ALPHA_BLEND),
                MTL_BLEND_FACTOR_ONE,
            );
            mtl_send_void_usize(
                att0,
                mtl_sel_cstr(MTL_SEL_SET_DST_ALPHA_BLEND),
                MTL_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
            );
        }
    }
    if depth_pixel_format != 0 {
        mtl_send_void_usize(
            desc,
            mtl_sel_cstr(MTL_SEL_SET_DEPTH_ATTACHMENT_PIXEL_FORMAT),
            depth_pixel_format,
        );
    }
    if sample_count > 1 {
        let sel_raster: *mut c_void = mtl_sel_cstr(MTL_SEL_SET_RASTER_SAMPLE_COUNT);
        if mtl_responds_to_sel(desc, sel_raster) {
            mtl_send_void_usize(desc, sel_raster, sample_count);
        } else {
            mtl_send_void_usize(desc, mtl_sel_cstr(MTL_SEL_SET_SAMPLE_COUNT), sample_count);
        }
    }
    if !archive.is_null() && mtl_responds_to_sel(desc, mtl_sel_cstr(MTL_SEL_SET_BINARY_ARCHIVES)) {
        let arr_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_NS_ARRAY);
        let arr: *mut c_void =
            mtl_send_ptr1(arr_cls, mtl_sel_cstr(MTL_SEL_ARRAY_WITH_OBJECT), archive);
        if !arr.is_null() {
            mtl_send_void_ptr1(desc, mtl_sel_cstr(MTL_SEL_SET_BINARY_ARCHIVES), arr);
        }
    }
    let mut err_ptr: *mut c_void = null_mut();
    let pipeline: *mut c_void = unsafe {
        let send_pso: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut *mut c_void,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        send_pso(
            device,
            mtl_sel_cstr(MTL_SEL_NEW_PIPELINE_STATE),
            desc,
            &mut err_ptr,
        )
    };
    if !archive.is_null() && !pipeline.is_null() {
        let mut add_err: *mut c_void = null_mut();
        unsafe {
            let send_add: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut *mut c_void,
            ) -> i8 = transmute(objc_msgSend as *const c_void);
            let _: i8 = send_add(
                archive,
                mtl_sel_cstr(MTL_SEL_ADD_PIPELINE_TO_ARCHIVE),
                desc,
                &mut add_err,
            );
        }
    }
    mtl_send_void0(desc, sel_rel);
    mtl_send_void0(vs_fn, sel_rel);
    mtl_send_void0(fs_fn, sel_rel);
    (pipeline as usize, functions_ok)
}

/// Builds a real `MTLRenderPipelineState` with `MTLVertexDescriptor` (`float3 position`, `float3 normal`, stride 24 at buffer 2) for `MSL_ENGINE3D_PBR_SHADER`.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `*mut c_void` - Compiled 3D PBR `id<MTLLibrary>` handle.
/// - `*mut c_void` - Optional `id<MTLBinaryArchive>` handle (null if unsupported).
///
/// # Returns
///
/// - `(usize, bool)` - Tuple `(pipeline_state_handle, functions_found)`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_build_render_pipeline_3d(
    device: *mut c_void,
    library: *mut c_void,
    archive: *mut c_void,
) -> (usize, bool) {
    if device.is_null() || library.is_null() {
        return (0, false);
    }
    let sel_rel: *mut c_void = mtl_sel_cstr(MTL_SEL_RELEASE);
    let vs_fn: *mut c_void = mtl_send_ptr1(
        library,
        mtl_sel_cstr(MTL_SEL_NEW_FUNCTION),
        mtl_ns_string(MTL_FN_3D_VERTEX),
    );
    let fs_fn: *mut c_void = mtl_send_ptr1(
        library,
        mtl_sel_cstr(MTL_SEL_NEW_FUNCTION),
        mtl_ns_string(MTL_FN_3D_FRAGMENT),
    );
    let functions_ok: bool = !vs_fn.is_null() && !fs_fn.is_null();
    if !functions_ok {
        if !vs_fn.is_null() {
            mtl_send_void0(vs_fn, sel_rel);
        }
        if !fs_fn.is_null() {
            mtl_send_void0(fs_fn, sel_rel);
        }
        return (0, false);
    }
    let desc_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_PIPELINE_DESC);
    let desc_alloc: *mut c_void = mtl_send_ptr0(desc_cls, mtl_sel_cstr(MTL_SEL_ALLOC));
    let desc: *mut c_void = mtl_send_ptr0(desc_alloc, mtl_sel_cstr(MTL_SEL_INIT));
    if desc.is_null() {
        mtl_send_void0(vs_fn, sel_rel);
        mtl_send_void0(fs_fn, sel_rel);
        return (0, functions_ok);
    }
    mtl_send_void_ptr1(desc, mtl_sel_cstr(MTL_SEL_SET_VERTEX_FUNCTION), vs_fn);
    mtl_send_void_ptr1(desc, mtl_sel_cstr(MTL_SEL_SET_FRAGMENT_FUNCTION), fs_fn);
    let vdesc_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_VERTEX_DESC);
    let vdesc_alloc: *mut c_void = mtl_send_ptr0(vdesc_cls, mtl_sel_cstr(MTL_SEL_ALLOC));
    let vdesc: *mut c_void = mtl_send_ptr0(vdesc_alloc, mtl_sel_cstr(MTL_SEL_INIT));
    if !vdesc.is_null() {
        let send_idx: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
            unsafe { transmute(objc_msgSend as *const c_void) };
        let sel_idx: *mut c_void = mtl_sel_cstr(MTL_SEL_OBJECT_AT_INDEX);
        let attrs: *mut c_void = mtl_send_ptr0(vdesc, mtl_sel_cstr(MTL_SEL_ATTRIBUTES));
        let attr0: *mut c_void = unsafe { send_idx(attrs, sel_idx, 0) };
        let attr1: *mut c_void = unsafe { send_idx(attrs, sel_idx, 1) };
        if !attr0.is_null() {
            mtl_send_void_usize(
                attr0,
                mtl_sel_cstr(MTL_SEL_SET_FORMAT),
                MTL_VERTEX_FORMAT_FLOAT3,
            );
            mtl_send_void_usize(attr0, mtl_sel_cstr(MTL_SEL_SET_OFFSET), 0);
            mtl_send_void_usize(attr0, mtl_sel_cstr(MTL_SEL_SET_BUFFER_INDEX), 2);
        }
        if !attr1.is_null() {
            mtl_send_void_usize(
                attr1,
                mtl_sel_cstr(MTL_SEL_SET_FORMAT),
                MTL_VERTEX_FORMAT_FLOAT3,
            );
            mtl_send_void_usize(attr1, mtl_sel_cstr(MTL_SEL_SET_OFFSET), 12);
            mtl_send_void_usize(attr1, mtl_sel_cstr(MTL_SEL_SET_BUFFER_INDEX), 2);
        }
        let layouts: *mut c_void = mtl_send_ptr0(vdesc, mtl_sel_cstr(MTL_SEL_LAYOUTS));
        let layout2: *mut c_void = unsafe { send_idx(layouts, sel_idx, 2) };
        if !layout2.is_null() {
            mtl_send_void_usize(layout2, mtl_sel_cstr(MTL_SEL_SET_STRIDE), 24);
            mtl_send_void_usize(
                layout2,
                mtl_sel_cstr(MTL_SEL_SET_STEP_FUNCTION),
                MTL_VERTEX_STEP_PER_VERTEX,
            );
            mtl_send_void_usize(layout2, mtl_sel_cstr(MTL_SEL_SET_STEP_RATE), 1);
        }
        mtl_send_void_ptr1(desc, mtl_sel_cstr(MTL_SEL_SET_VERTEX_DESC), vdesc);
        mtl_send_void0(vdesc, sel_rel);
    }
    let color_atts: *mut c_void = mtl_send_ptr0(desc, mtl_sel_cstr(MTL_SEL_COLOR_ATTACHMENTS));
    let att0: *mut c_void = unsafe {
        let send_idx: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        send_idx(color_atts, mtl_sel_cstr(MTL_SEL_OBJECT_AT_INDEX), 0)
    };
    if !att0.is_null() {
        mtl_send_void_usize(
            att0,
            mtl_sel_cstr(MTL_SEL_SET_PIXEL_FORMAT),
            MTL_PIXEL_FORMAT_BGRA8_UNORM,
        );
    }
    if !archive.is_null() && mtl_responds_to_sel(desc, mtl_sel_cstr(MTL_SEL_SET_BINARY_ARCHIVES)) {
        let arr_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_NS_ARRAY);
        let arr: *mut c_void =
            mtl_send_ptr1(arr_cls, mtl_sel_cstr(MTL_SEL_ARRAY_WITH_OBJECT), archive);
        if !arr.is_null() {
            mtl_send_void_ptr1(desc, mtl_sel_cstr(MTL_SEL_SET_BINARY_ARCHIVES), arr);
        }
    }
    let mut err_ptr: *mut c_void = null_mut();
    let pipeline: *mut c_void = unsafe {
        let send_pso: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut *mut c_void,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        send_pso(
            device,
            mtl_sel_cstr(MTL_SEL_NEW_PIPELINE_STATE),
            desc,
            &mut err_ptr,
        )
    };
    if !archive.is_null() && !pipeline.is_null() {
        let mut add_err: *mut c_void = null_mut();
        unsafe {
            let send_add: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut *mut c_void,
            ) -> i8 = transmute(objc_msgSend as *const c_void);
            let _: i8 = send_add(
                archive,
                mtl_sel_cstr(MTL_SEL_ADD_PIPELINE_TO_ARCHIVE),
                desc,
                &mut add_err,
            );
        }
    }
    mtl_send_void0(desc, sel_rel);
    mtl_send_void0(vs_fn, sel_rel);
    mtl_send_void0(fs_fn, sel_rel);
    (pipeline as usize, functions_ok)
}

/// Creates a Metal `MTLDepthStencilState` configured with `MTLCompareFunctionLess` and `depthWriteEnabled = YES`.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
///
/// # Returns
///
/// - `usize` - Retained `id<MTLDepthStencilState>` pointer, or `0` on failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_create_depth_stencil_state(device: *mut c_void) -> usize {
    if device.is_null() {
        return 0;
    }
    let cls: *mut c_void = mtl_cls_cstr(MTL_CLS_DEPTH_STENCIL_DESC);
    if cls.is_null() {
        return 0;
    }
    let alloc: *mut c_void = mtl_send_ptr0(cls, mtl_sel_cstr(MTL_SEL_ALLOC));
    let desc: *mut c_void = mtl_send_ptr0(alloc, mtl_sel_cstr(MTL_SEL_INIT));
    if desc.is_null() {
        return 0;
    }
    mtl_send_void_usize(
        desc,
        mtl_sel_cstr(MTL_SEL_SET_DEPTH_COMPARE_FN),
        MTL_COMPARE_FUNC_LESS,
    );
    mtl_send_void_bool(desc, mtl_sel_cstr(MTL_SEL_SET_DEPTH_WRITE_ENABLED), true);
    let state: *mut c_void =
        mtl_send_ptr1(device, mtl_sel_cstr(MTL_SEL_NEW_DEPTH_STENCIL_STATE), desc);
    mtl_send_void0(desc, mtl_sel_cstr(MTL_SEL_RELEASE));
    state as usize
}

/// Builds a `MTLDepthStencilState` (`Less`, depth writes disabled) for back-to-front alpha-blended PBR geometry.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
///
/// # Returns
///
/// - `usize` - Retained `id<MTLDepthStencilState>` pointer, or `0` on failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_create_read_only_depth_stencil_state(device: *mut c_void) -> usize {
    if device.is_null() {
        return 0;
    }
    let cls: *mut c_void = mtl_cls_cstr(MTL_CLS_DEPTH_STENCIL_DESC);
    if cls.is_null() {
        return 0;
    }
    let alloc: *mut c_void = mtl_send_ptr0(cls, mtl_sel_cstr(MTL_SEL_ALLOC));
    let desc: *mut c_void = mtl_send_ptr0(alloc, mtl_sel_cstr(MTL_SEL_INIT));
    if desc.is_null() {
        return 0;
    }
    mtl_send_void_usize(
        desc,
        mtl_sel_cstr(MTL_SEL_SET_DEPTH_COMPARE_FN),
        MTL_COMPARE_FUNC_LESS_EQUAL,
    );
    mtl_send_void_bool(desc, mtl_sel_cstr(MTL_SEL_SET_DEPTH_WRITE_ENABLED), false);
    let state: *mut c_void =
        mtl_send_ptr1(device, mtl_sel_cstr(MTL_SEL_NEW_DEPTH_STENCIL_STATE), desc);
    mtl_send_void0(desc, mtl_sel_cstr(MTL_SEL_RELEASE));
    state as usize
}

/// Allocates a mipmapped `RGBA8Unorm` shader-read `MTLTexture` sized `(base_width, base_height)` for progressive mipmap streaming.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `u32` - Base `LOD0` width in texels.
/// - `u32` - Base `LOD0` height in texels.
///
/// # Returns
///
/// - `(usize, u8)` - Tuple `(retained_mtl_texture_handle, allocated_mip_level_count)`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_create_mipmapped_rgba8_texture(
    device: *mut c_void,
    base_width: u32,
    base_height: u32,
) -> (usize, u8) {
    if device.is_null() {
        return (0, 0);
    }
    let cls_desc: *mut c_void = mtl_cls_cstr(MTL_CLS_TEX_DESC);
    if cls_desc.is_null() {
        return (0, 0);
    }
    let w: u32 = base_width.clamp(1, 8192);
    let h: u32 = base_height.clamp(1, 8192);
    let max_dim: u32 = w.max(h);
    let mip_count: u8 = (32u32.saturating_sub(max_dim.leading_zeros())).min(14) as u8;
    unsafe {
        let send_desc: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
            usize,
            i8,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let desc: *mut c_void = send_desc(
            cls_desc,
            mtl_sel_cstr(MTL_SEL_TEX_2D_DESC),
            MTL_PIXEL_FORMAT_RGBA8_UNORM,
            w as usize,
            h as usize,
            1,
        );
        if desc.is_null() {
            return (0, 0);
        }
        mtl_send_void_usize(desc, mtl_sel_cstr(MTL_SEL_SET_USAGE), 1);
        let tex: *mut c_void = mtl_send_ptr1(device, mtl_sel_cstr(MTL_SEL_NEW_TEXTURE), desc);
        (tex as usize, mip_count.max(1))
    }
}

/// Applies incremental `GpuTextureMipUpload` records onto resident mipmapped Metal textures via `replaceRegion` and updates zero-copy `minLodClamp` texture views.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `&mut MetalPbrSceneResources` - Resident PBR texture pool receiving mip uploads.
/// - `&[GpuTextureMipUpload]` - Frame-budgeted incremental mipmap upload records.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_apply_pbr_mip_uploads(
    device: *mut c_void,
    pbr_res: &mut MetalPbrSceneResources,
    uploads: &[GpuTextureMipUpload],
) {
    if device.is_null() || uploads.is_empty() {
        return;
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    for up in uploads.iter() {
        let mip: u8 = up.get_mip_level();
        let shift: u32 = u32::from(mip.min(13));
        let base_w: u32 = up
            .get_width()
            .max(1)
            .checked_shl(shift)
            .unwrap_or(8192)
            .clamp(1, 8192);
        let base_h: u32 = up
            .get_height()
            .max(1)
            .checked_shl(shift)
            .unwrap_or(8192)
            .clamp(1, 8192);
        let slot: u32 = up.get_texture_slot();
        let needs_alloc: bool = match pbr_res.textures.get(&slot) {
            Some(existing) => {
                existing.tex_handle == 0
                    || existing.base_width != base_w
                    || existing.base_height != base_h
            }
            None => true,
        };
        if needs_alloc {
            if let Some(old) = pbr_res.textures.remove(&slot) {
                release_native_gpu_object(old.view_handle);
                release_native_gpu_object(old.tex_handle);
            }
            let (tex_h, total_mips): (usize, u8) =
                metal_create_mipmapped_rgba8_texture(device, base_w, base_h);
            if tex_h == 0 {
                continue;
            }
            let _: Option<MetalResidentMipTexture> = pbr_res.textures.insert(
                slot,
                MetalResidentMipTexture {
                    tex_handle: tex_h,
                    view_handle: 0,
                    base_width: base_w,
                    base_height: base_h,
                    total_mips,
                    min_lod_clamp: total_mips.saturating_sub(1),
                },
            );
        }
        let Some(entry) = pbr_res.textures.get_mut(&slot) else {
            continue;
        };
        if mip >= entry.total_mips {
            continue;
        }
        let mip_w: u32 = (entry.base_width >> shift).max(1);
        let mip_h: u32 = (entry.base_height >> shift).max(1);
        let expected_bytes: usize = (mip_w as usize)
            .saturating_mul(mip_h as usize)
            .saturating_mul(4);
        let rgba8: &[u8] = up.get_rgba8().as_slice();
        if rgba8.len() < expected_bytes {
            continue;
        }
        let region: MtlRegion = MtlRegion {
            origin: MtlOrigin { x: 0, y: 0, z: 0 },
            size: MtlSize {
                width: mip_w as usize,
                height: mip_h as usize,
                depth: 1,
            },
        };
        unsafe {
            let send_rep: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                MtlRegion,
                usize,
                *const c_void,
                usize,
            ) = transmute(objc_msgSend as *const c_void);
            send_rep(
                entry.tex_handle as *mut c_void,
                sel.replace_region as *mut c_void,
                region,
                mip as usize,
                rgba8.as_ptr().cast::<c_void>(),
                (mip_w as usize).saturating_mul(4),
            );
        }
        let next_clamp: u8 = up
            .get_min_lod_clamp()
            .min(mip)
            .min(entry.total_mips.saturating_sub(1));
        if entry.min_lod_clamp != next_clamp || (next_clamp > 0 && entry.view_handle == 0) {
            release_native_gpu_object(entry.view_handle);
            entry.view_handle = 0;
            entry.min_lod_clamp = next_clamp;
            if next_clamp > 0 {
                let len_levels: usize =
                    usize::from(entry.total_mips.saturating_sub(next_clamp)).max(1);
                let level_range: MtlNsRange = MtlNsRange {
                    location: next_clamp as usize,
                    length: len_levels,
                };
                let slice_range: MtlNsRange = MtlNsRange {
                    location: 0,
                    length: 1,
                };
                let view_ptr: *mut c_void = unsafe {
                    let send_view: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        usize,
                        usize,
                        MtlNsRange,
                        MtlNsRange,
                    ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
                    send_view(
                        entry.tex_handle as *mut c_void,
                        sel.new_texture_view as *mut c_void,
                        MTL_PIXEL_FORMAT_RGBA8_UNORM,
                        MTL_TEXTURE_TYPE_2D,
                        level_range,
                        slice_range,
                    )
                };
                entry.view_handle = view_ptr as usize;
            }
        }
    }
}

/// Allocates a private `Depth32Float` render-target `MTLTexture` sized `(width, height)`.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `u32` - Width in physical pixels.
/// - `u32` - Height in physical pixels.
///
/// # Returns
///
/// - `usize` - Retained `id<MTLTexture>` pointer, or `0` on failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_create_depth_texture(device: *mut c_void, width: u32, height: u32) -> usize {
    if device.is_null() {
        return 0;
    }
    let cls_desc: *mut c_void = mtl_cls_cstr(MTL_CLS_TEX_DESC);
    if cls_desc.is_null() {
        return 0;
    }
    unsafe {
        let send_desc: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
            usize,
            bool,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let desc: *mut c_void = send_desc(
            cls_desc,
            mtl_sel_cstr(MTL_SEL_TEX_2D_DESC),
            MTL_PIXEL_FORMAT_DEPTH32_FLOAT,
            width.clamp(1, MTL_MAX_TEXTURE_DIM) as usize,
            height.clamp(1, MTL_MAX_TEXTURE_DIM) as usize,
            false,
        );
        if desc.is_null() {
            return 0;
        }
        mtl_send_void_usize(
            desc,
            mtl_sel_cstr(MTL_SEL_SET_USAGE),
            MTL_TEX_USAGE_RENDER_TARGET_GPU,
        );
        mtl_send_void_usize(
            desc,
            mtl_sel_cstr(MTL_SEL_SET_STORAGE_MODE_GPU),
            MTL_STORAGE_MODE_PRIVATE_GPU,
        );
        mtl_send_ptr1(device, mtl_sel_cstr(MTL_SEL_NEW_TEXTURE), desc) as usize
    }
}

/// Allocates a `MTLTextureType2DMultisample` color or depth render-target `MTLTexture` (`MTLStorageModeMemoryless` on Apple Silicon for zero RAM cost).
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `u32` - Width in physical pixels.
/// - `u32` - Height in physical pixels.
/// - `usize` - Metal pixel format (`MTL_PIXEL_FORMAT_BGRA8_UNORM` or `MTL_PIXEL_FORMAT_DEPTH32_FLOAT`).
/// - `usize` - Hardware MSAA sample count (`4`).
///
/// # Returns
///
/// - `usize` - Retained `id<MTLTexture>` pointer, or `0` on failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_create_msaa_render_texture(
    device: *mut c_void,
    width: u32,
    height: u32,
    pixel_format: usize,
    sample_count: usize,
) -> usize {
    if device.is_null() || sample_count <= 1 {
        return 0;
    }
    let cls_desc: *mut c_void = mtl_cls_cstr(MTL_CLS_TEX_DESC);
    if cls_desc.is_null() {
        return 0;
    }
    unsafe {
        let send_desc: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
            usize,
            bool,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let desc: *mut c_void = send_desc(
            cls_desc,
            mtl_sel_cstr(MTL_SEL_TEX_2D_DESC),
            pixel_format,
            width.clamp(1, MTL_MAX_TEXTURE_DIM) as usize,
            height.clamp(1, MTL_MAX_TEXTURE_DIM) as usize,
            false,
        );
        if desc.is_null() {
            return 0;
        }
        mtl_send_void_usize(
            desc,
            mtl_sel_cstr(MTL_SEL_SET_TEXTURE_TYPE),
            MTL_TEXTURE_TYPE_2D_MULTISAMPLE,
        );
        mtl_send_void_usize(desc, mtl_sel_cstr(MTL_SEL_SET_SAMPLE_COUNT), sample_count);
        mtl_send_void_usize(
            desc,
            mtl_sel_cstr(MTL_SEL_SET_USAGE),
            MTL_TEX_USAGE_RENDER_TARGET_GPU,
        );
        let storage_mode: usize = if cfg!(target_arch = "aarch64") {
            MTL_STORAGE_MODE_MEMORYLESS_GPU
        } else {
            MTL_STORAGE_MODE_PRIVATE_GPU
        };
        mtl_send_void_usize(
            desc,
            mtl_sel_cstr(MTL_SEL_SET_STORAGE_MODE_GPU),
            storage_mode,
        );
        mtl_send_ptr1(device, mtl_sel_cstr(MTL_SEL_NEW_TEXTURE), desc) as usize
    }
}

/// Ensures a grow-only shared-memory Metal buffer can store `bytes.len()` bytes and copies `bytes` into it.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `&mut usize` - Resident `id<MTLBuffer>` handle.
/// - `&mut usize` - Resident buffer byte capacity.
/// - `&[u8]` - Source byte payload to upload.
///
/// # Returns
///
/// - `*mut c_void` - Valid `id<MTLBuffer>` pointer, or null on allocation failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_ensure_and_upload_shared_buffer(
    device: *mut c_void,
    buf_handle: &mut usize,
    buf_capacity: &mut usize,
    bytes: &[u8],
) -> *mut c_void {
    if device.is_null() || bytes.is_empty() {
        return *buf_handle as *mut c_void;
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    if *buf_handle == 0 || *buf_capacity < bytes.len() {
        if *buf_handle != 0 {
            mtl_send_void0(*buf_handle as *mut c_void, sel.release as *mut c_void);
            *buf_handle = 0;
            *buf_capacity = 0;
        }
        let alloc_bytes: usize = bytes.len().max(1024).next_power_of_two();
        unsafe {
            let send_new_len: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                usize,
                usize,
            ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
            let new_buf: *mut c_void = send_new_len(
                device,
                sel.new_buffer_with_length as *mut c_void,
                alloc_bytes,
                0,
            );
            if !new_buf.is_null() {
                *buf_handle = new_buf as usize;
                *buf_capacity = alloc_bytes;
            }
        }
    }
    if *buf_handle == 0 {
        return null_mut();
    }
    let ptr: *mut c_void = mtl_send_ptr0(*buf_handle as *mut c_void, sel.contents as *mut c_void);
    if !ptr.is_null() {
        unsafe {
            ptr.cast::<u8>()
                .copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
        }
    }
    *buf_handle as *mut c_void
}

/// Returns whether disk-backed `MTLBinaryArchive` caching is safe for the active Metal device.
///
/// # Arguments
///
/// - `&str` - Probed Metal GPU device name.
/// - `bool` - `true` when compiled for an Apple Simulator target (`target_abi = "sim"`).
///
/// # Returns
///
/// - `bool` - `true` on real physical Apple GPUs; `false` on simulator or virtualized drivers where `serializeToURL:error:` aborts inside `MTLSimDriver`.
#[cfg(any(target_os = "macos", target_os = "ios", test))]
#[must_use]
pub(crate) fn metal_binary_archive_allowed(device_name: &str, is_simulator: bool) -> bool {
    if is_simulator {
        return false;
    }
    let lower: String = device_name.to_ascii_lowercase();
    !lower.contains(MTL_SIMULATOR_TOKEN) && !lower.contains(MTL_VIRTUAL_TOKEN)
}

/// Opens or initializes a disk-backed `MTLBinaryArchive` keyed by shader source hash and GPU device name.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `&str` - Detected physical GPU device name.
/// - `&str` - Distinct binary archive partition tag.
/// - `u64` - Deterministic FNV-1a shader cache hash.
///
/// # Returns
///
/// - `(*mut c_void, *mut c_void, bool)` - Tuple `(archive_handle, ns_url_handle, existed_on_disk)`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_open_binary_archive(
    device: *mut c_void,
    device_name: &str,
    archive_tag: &str,
    cache_hash: u64,
) -> (*mut c_void, *mut c_void, bool) {
    if !metal_binary_archive_allowed(device_name, cfg!(target_abi = "sim"))
        || !mtl_responds_to_sel(device, mtl_sel_cstr(MTL_SEL_NEW_BINARY_ARCHIVE))
    {
        return (null_mut(), null_mut(), false);
    }
    let arch_desc_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_BINARY_ARCHIVE_DESC);
    if arch_desc_cls.is_null() {
        return (null_mut(), null_mut(), false);
    }
    let archive_path: String = env::temp_dir()
        .join(format!(
            "{MTL_ARCHIVE_FILE_PREFIX}{archive_tag}-{cache_hash:016x}{MTL_ARCHIVE_FILE_SUFFIX}"
        ))
        .to_string_lossy()
        .into_owned();
    let existed: bool = fs::metadata(&archive_path).is_ok();
    let ns_path: *mut c_void = mtl_ns_string(&archive_path);
    let url_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_NS_URL);
    let ns_url: *mut c_void =
        mtl_send_ptr1(url_cls, mtl_sel_cstr(MTL_SEL_FILE_URL_WITH_PATH), ns_path);
    let arch_desc_alloc: *mut c_void = mtl_send_ptr0(arch_desc_cls, mtl_sel_cstr(MTL_SEL_ALLOC));
    let arch_desc: *mut c_void = mtl_send_ptr0(arch_desc_alloc, mtl_sel_cstr(MTL_SEL_INIT));
    if arch_desc.is_null() {
        return (null_mut(), ns_url, existed);
    }
    if existed && !ns_url.is_null() {
        mtl_send_void_ptr1(arch_desc, mtl_sel_cstr(MTL_SEL_SET_URL), ns_url);
    }
    let mut err_ptr: *mut c_void = null_mut();
    let archive: *mut c_void = unsafe {
        let send_new: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut *mut c_void,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        send_new(
            device,
            mtl_sel_cstr(MTL_SEL_NEW_BINARY_ARCHIVE),
            arch_desc,
            &mut err_ptr,
        )
    };
    mtl_send_void0(arch_desc, mtl_sel_cstr(MTL_SEL_RELEASE));
    (archive, ns_url, existed)
}

/// Evaluates whether a newly created `MTLBinaryArchive` should be serialized to disk for `device_name`.
///
/// # Arguments
///
/// - `bool` - Whether the archive already existed on disk before this build.
/// - `bool` - Whether a destination `NSURL` was created.
/// - `bool` - Whether at least one primary pipeline succeeded.
/// - `&str` - Probed Metal GPU device name.
///
/// # Returns
///
/// - `bool` - `true` when serializing the archive to disk is safe and worthwhile.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[must_use]
pub(crate) fn metal_should_serialize_binary_archive(
    archive_existed: bool,
    has_url: bool,
    has_valid_pso: bool,
    device_name: &str,
) -> bool {
    !archive_existed
        && has_url
        && has_valid_pso
        && metal_binary_archive_allowed(device_name, cfg!(target_abi = "sim"))
}

/// Persists a freshly populated `MTLBinaryArchive` to disk when supported on physical hardware and releases it.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLBinaryArchive>` handle.
/// - `*mut c_void` - Autoreleased `NSURL*` destination path.
/// - `bool` - Whether the archive already existed on disk before this build.
/// - `bool` - Whether at least one primary pipeline succeeded and should be serialized.
/// - `&str` - Probed Metal GPU device name.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) unsafe fn metal_finish_binary_archive(
    archive: *mut c_void,
    archive_url: *mut c_void,
    archive_existed: bool,
    has_valid_pso: bool,
    device_name: &str,
) {
    if archive.is_null() {
        return;
    }
    if metal_should_serialize_binary_archive(
        archive_existed,
        !archive_url.is_null(),
        has_valid_pso,
        device_name,
    ) && mtl_responds_to_sel(archive, mtl_sel_cstr(MTL_SEL_SERIALIZE_TO_URL))
    {
        let mut ser_err: *mut c_void = null_mut();
        let send_ser: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut *mut c_void,
        ) -> i8 = unsafe { transmute(objc_msgSend as *const c_void) };
        let _: i8 = unsafe {
            send_ser(
                archive,
                mtl_sel_cstr(MTL_SEL_SERIALIZE_TO_URL),
                archive_url,
                &mut ser_err,
            )
        };
    }
    mtl_send_void0(archive, mtl_sel_cstr(MTL_SEL_RELEASE));
}

/// Initializes or returns the process-wide cached Apple Metal device, command queue, binary-archived UI + Blur shader pipelines, and fallback textures for zero-white-screen startup.
///
/// # Arguments
///
/// - `GraphicsBackend` - Requested graphics backend.
///
/// # Returns
///
/// - `&'static MetalSharedPipelineCache` - Reference to the process-wide shared Metal UI + Blur PSO cache.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn init_apple_metal_shared_cache(
    backend: GraphicsBackend,
) -> &'static MetalSharedPipelineCache {
    METAL_SHARED_PIPELINE.get_or_init(|| {
        let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
        let total_start: Instant = Instant::now();
        let result: MetalSharedPipelineCache = unsafe {
            let device: *mut c_void = MTLCreateSystemDefaultDevice();
            if device.is_null() {
                MetalSharedPipelineCache {
                    adapter: GpuAdapterInfo::new(
                        backend,
                        GPU_DEVICE_FALLBACK.to_string(),
                        false,
                        false,
                    ),
                    device: 0,
                    queue: 0,
                    library: 0,
                    pipeline: 0,
                    blur_pipeline: 0,
                    blur_up_pipeline: 0,
                    binary_archive_enabled: false,
                    binary_archive_hit: false,
                    ui_compile_us: 0,
                    blur_compile_us: 0,
                    total_compile_us: 0,
                    dummy_r8_tex: 0,
                    dummy_rgba8_tex: 0,
                }
            } else {
                let ns_name: *mut c_void = mtl_send_ptr0(device, mtl_sel_cstr(MTL_SEL_NAME));
                let utf8_ptr: *const c_char =
                    mtl_send_ptr0(ns_name, mtl_sel_cstr(MTL_SEL_UTF8_STRING)).cast::<c_char>();
                let device_name: String = if utf8_ptr.is_null() {
                    GPU_DEVICE_APPLE_METAL.to_string()
                } else {
                    CStr::from_ptr(utf8_ptr).to_string_lossy().into_owned()
                };
                let queue: *mut c_void = mtl_send_ptr0(device, mtl_sel_cstr(MTL_SEL_NEW_CMD_QUEUE));
                let ui_hash: u64 = metal_pipeline_cache_hash(
                    &device_name,
                    MTL_ARCHIVE_TAG_UI,
                    &[
                        MSL_UI_SHADER.as_bytes(),
                        MSL_BACKDROP_BLUR_SHADER.as_bytes(),
                    ],
                );
                let (archive, archive_url, archive_existed): (*mut c_void, *mut c_void, bool) =
                    metal_open_binary_archive(device, &device_name, MTL_ARCHIVE_TAG_UI, ui_hash);
                let archive_enabled: bool = !archive.is_null();
                let send_lib: unsafe extern "C" fn(
                    *mut c_void,
                    *mut c_void,
                    *mut c_void,
                    *mut c_void,
                    *mut *mut c_void,
                ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
                let ui_start: Instant = Instant::now();
                let mut err_ptr: *mut c_void = null_mut();
                let library: *mut c_void = send_lib(
                    device,
                    mtl_sel_cstr(MTL_SEL_NEW_LIBRARY),
                    mtl_ns_string(MSL_UI_SHADER),
                    null_mut(),
                    &mut err_ptr,
                );
                let (pipeline, ui_fns_ok): (usize, bool) = metal_build_render_pipeline(
                    device,
                    library,
                    MTL_FN_VERTEX,
                    MTL_FN_FRAGMENT,
                    archive,
                    true,
                );
                let ui_compile_us: u64 = ui_start.elapsed().as_micros() as u64;
                let blur_start: Instant = Instant::now();
                let mut blur_err: *mut c_void = null_mut();
                let blur_lib: *mut c_void = send_lib(
                    device,
                    mtl_sel_cstr(MTL_SEL_NEW_LIBRARY),
                    mtl_ns_string(MSL_BACKDROP_BLUR_SHADER),
                    null_mut(),
                    &mut blur_err,
                );
                let (blur_pipeline, _): (usize, bool) = metal_build_render_pipeline(
                    device,
                    blur_lib,
                    MTL_FN_BLUR_VERTEX,
                    MTL_FN_BLUR_DOWN,
                    archive,
                    false,
                );
                let (blur_up_pipeline, _): (usize, bool) = metal_build_render_pipeline(
                    device,
                    blur_lib,
                    MTL_FN_BLUR_VERTEX,
                    MTL_FN_BLUR_UP,
                    archive,
                    false,
                );
                if !blur_lib.is_null() {
                    mtl_send_void0(blur_lib, mtl_sel_cstr(MTL_SEL_RELEASE));
                }
                let blur_compile_us: u64 = blur_start.elapsed().as_micros() as u64;
                metal_finish_binary_archive(
                    archive,
                    archive_url,
                    archive_existed,
                    pipeline != 0,
                    &device_name,
                );
                let dummy_r8_tex: usize =
                    metal_create_texture(device, GpuAtlasPixelFormat::R8Unorm, 1, 1);
                let dummy_rgba8_tex: usize =
                    metal_create_texture(device, GpuAtlasPixelFormat::Rgba8Unorm, 1, 1);
                let shader_compiled: bool = ui_fns_ok && pipeline != 0;
                let total_compile_us: u64 = total_start.elapsed().as_micros() as u64;
                MetalSharedPipelineCache {
                    adapter: GpuAdapterInfo::new(
                        GraphicsBackend::Metal,
                        device_name,
                        !queue.is_null(),
                        shader_compiled,
                    ),
                    device: device as usize,
                    queue: queue as usize,
                    library: library as usize,
                    pipeline,
                    blur_pipeline,
                    blur_up_pipeline,
                    binary_archive_enabled: archive_enabled,
                    binary_archive_hit: archive_enabled && archive_existed,
                    ui_compile_us,
                    blur_compile_us,
                    total_compile_us,
                    dummy_r8_tex,
                    dummy_rgba8_tex,
                }
            }
        };
        unsafe { objc_autoreleasePoolPop(pool) };
        result
    })
}

/// Lazily compiles and caches all heavy Apple Metal 3D PBR, Fluid Ocean, GPU Scene, and Blender PBR render pipelines on demand or on a background worker thread.
///
/// # Arguments
///
/// - `GraphicsBackend` - Requested graphics backend.
///
/// # Returns
///
/// - `&'static MetalScene3dPipelineCache` - Reference to the process-wide shared Metal 3D/scene PSO cache.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn init_apple_metal_scene_3d_cache(
    backend: GraphicsBackend,
) -> &'static MetalScene3dPipelineCache {
    METAL_SHARED_SCENE_3D_PIPELINE.get_or_init(|| {
        let base: &MetalSharedPipelineCache = init_apple_metal_shared_cache(backend);
        if base.device == 0 {
            return MetalScene3dPipelineCache {
                scene_msaa_samples: 1,
                ..MetalScene3dPipelineCache::default()
            };
        }
        let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
        let total_start: Instant = Instant::now();
        let result: MetalScene3dPipelineCache = unsafe {
            let device: *mut c_void = base.device as *mut c_void;
            let device_name: &str = base.adapter.get_device_name().as_str();
            let scene_hash: u64 = metal_pipeline_cache_hash(
                device_name,
                MTL_ARCHIVE_TAG_SCENE3D,
                &[
                    MSL_ENGINE3D_PBR_SHADER.as_bytes(),
                    MSL_FLUID_OCEAN_SHADER.as_bytes(),
                    MSL_GPU_SCENE_SHADER.as_bytes(),
                    MSL_PBR_SCENE_SHADER.as_bytes(),
                    MTL_PIPELINE_CACHE_MSAA_SALT,
                ],
            );
            let (archive, archive_url, archive_existed): (*mut c_void, *mut c_void, bool) =
                metal_open_binary_archive(device, device_name, MTL_ARCHIVE_TAG_SCENE3D, scene_hash);
            let archive_enabled: bool = !archive.is_null();
            let send_lib: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut *mut c_void,
            ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
            let pbr_start: Instant = Instant::now();
            let mut pbr_err: *mut c_void = null_mut();
            let pbr_lib: *mut c_void = send_lib(
                device,
                mtl_sel_cstr(MTL_SEL_NEW_LIBRARY),
                mtl_ns_string(MSL_ENGINE3D_PBR_SHADER),
                null_mut(),
                &mut pbr_err,
            );
            let (engine3d_pipeline, _): (usize, bool) =
                metal_build_render_pipeline_3d(device, pbr_lib, archive);
            if !pbr_lib.is_null() {
                mtl_send_void0(pbr_lib, mtl_sel_cstr(MTL_SEL_RELEASE));
            }
            let engine3d_compile_us: u64 = pbr_start.elapsed().as_micros() as u64;
            let ocean_start: Instant = Instant::now();
            let mut ocean_err: *mut c_void = null_mut();
            let ocean_lib: *mut c_void = send_lib(
                device,
                mtl_sel_cstr(MTL_SEL_NEW_LIBRARY),
                mtl_ns_string(MSL_FLUID_OCEAN_SHADER),
                null_mut(),
                &mut ocean_err,
            );
            let (ocean_pipeline, _): (usize, bool) = metal_build_render_pipeline(
                device,
                ocean_lib,
                MTL_FN_OCEAN_VERTEX,
                MTL_FN_OCEAN_FRAGMENT,
                archive,
                false,
            );
            if !ocean_lib.is_null() {
                mtl_send_void0(ocean_lib, mtl_sel_cstr(MTL_SEL_RELEASE));
            }
            let ocean_compile_us: u64 = ocean_start.elapsed().as_micros() as u64;
            let mut scene_err: *mut c_void = null_mut();
            let scene_lib: *mut c_void = send_lib(
                device,
                mtl_sel_cstr(MTL_SEL_NEW_LIBRARY),
                mtl_ns_string(MSL_GPU_SCENE_SHADER),
                null_mut(),
                &mut scene_err,
            );
            let scene_msaa_samples: usize =
                if metal_device_supports_sample_count(device, MTL_SCENE_MSAA_SAMPLES) {
                    MTL_SCENE_MSAA_SAMPLES
                } else {
                    1
                };
            let (scene_ocean_pipeline, _): (usize, bool) = metal_build_render_pipeline_with_depth(
                device,
                scene_lib,
                MTL_FN_SCENE_OCEAN_VERT,
                MTL_FN_SCENE_OCEAN_FRAG,
                archive,
                (false, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, 1),
            );
            let (scene_ocean_sky_pipeline, _): (usize, bool) =
                metal_build_render_pipeline_with_depth(
                    device,
                    scene_lib,
                    MTL_FN_SCENE_OCEAN_VERT,
                    MTL_FN_SCENE_OCEAN_SKY_BAKE_FRAG,
                    archive,
                    (false, 0, 1),
                );
            let (scene_boat_pipeline, _): (usize, bool) = metal_build_render_pipeline_with_depth(
                device,
                scene_lib,
                MTL_FN_SCENE_BOAT_VERT,
                MTL_FN_SCENE_BOAT_FRAG,
                archive,
                (false, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, 1),
            );
            let (scene_3d_sky_pipeline, _): (usize, bool) = metal_build_render_pipeline_with_depth(
                device,
                scene_lib,
                MTL_FN_SCENE_3D_SKY_VERT,
                MTL_FN_SCENE_3D_SKY_FRAG,
                archive,
                (false, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, scene_msaa_samples),
            );
            let (scene_3d_mesh_pipeline, _): (usize, bool) = metal_build_render_pipeline_with_depth(
                device,
                scene_lib,
                MTL_FN_SCENE_3D_MESH_VERT,
                MTL_FN_SCENE_3D_MESH_FRAG,
                archive,
                (false, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, scene_msaa_samples),
            );
            let (scene_3d_mesh_alpha_pipeline, _): (usize, bool) =
                metal_build_render_pipeline_with_depth(
                    device,
                    scene_lib,
                    MTL_FN_SCENE_3D_MESH_VERT,
                    MTL_FN_SCENE_3D_MESH_FRAG,
                    archive,
                    (true, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, scene_msaa_samples),
                );
            if !scene_lib.is_null() {
                mtl_send_void0(scene_lib, mtl_sel_cstr(MTL_SEL_RELEASE));
            }
            let mut pbr_scene_err: *mut c_void = null_mut();
            let pbr_scene_lib: *mut c_void = send_lib(
                device,
                mtl_sel_cstr(MTL_SEL_NEW_LIBRARY),
                mtl_ns_string(MSL_PBR_SCENE_SHADER),
                null_mut(),
                &mut pbr_scene_err,
            );
            let (scene_pbr_sky_pso, _): (usize, bool) = metal_build_render_pipeline_with_depth(
                device,
                pbr_scene_lib,
                MTL_FN_SCENE_PBR_SKY_VERT,
                MTL_FN_SCENE_PBR_SKY_FRAG,
                archive,
                (false, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, scene_msaa_samples),
            );
            let (scene_pbr_opaque_pso, _): (usize, bool) = metal_build_render_pipeline_with_depth(
                device,
                pbr_scene_lib,
                MTL_FN_SCENE_PBR_VERT,
                MTL_FN_SCENE_PBR_FRAG,
                archive,
                (false, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, scene_msaa_samples),
            );
            let (scene_pbr_skinned_pso, _): (usize, bool) = metal_build_render_pipeline_with_depth(
                device,
                pbr_scene_lib,
                MTL_FN_SCENE_PBR_SKINNED_VERT,
                MTL_FN_SCENE_PBR_FRAG,
                archive,
                (false, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, scene_msaa_samples),
            );
            let (scene_pbr_alpha_pso, _): (usize, bool) = metal_build_render_pipeline_with_depth(
                device,
                pbr_scene_lib,
                MTL_FN_SCENE_PBR_VERT,
                MTL_FN_SCENE_PBR_FRAG,
                archive,
                (true, MTL_PIXEL_FORMAT_DEPTH32_FLOAT, scene_msaa_samples),
            );
            if !pbr_scene_lib.is_null() {
                mtl_send_void0(pbr_scene_lib, mtl_sel_cstr(MTL_SEL_RELEASE));
            }
            let scene_depth_stencil: usize = metal_create_depth_stencil_state(device);
            let scene_depth_ro_stencil: usize = metal_create_read_only_depth_stencil_state(device);
            let scene_pbr_pipelines: [usize; 5] = [
                scene_pbr_sky_pso,
                scene_pbr_opaque_pso,
                scene_pbr_skinned_pso,
                scene_pbr_alpha_pso,
                scene_depth_ro_stencil,
            ];
            metal_finish_binary_archive(
                archive,
                archive_url,
                archive_existed,
                engine3d_pipeline != 0 || scene_3d_mesh_pipeline != 0,
                device_name,
            );
            let total_compile_us: u64 = total_start.elapsed().as_micros() as u64;
            MetalScene3dPipelineCache {
                engine3d_pipeline,
                ocean_pipeline,
                scene_ocean_pipeline,
                scene_ocean_sky_pipeline,
                scene_boat_pipeline,
                scene_3d_sky_pipeline,
                scene_3d_mesh_pipeline,
                scene_3d_mesh_alpha_pipeline,
                scene_depth_stencil,
                scene_pbr_pipelines,
                scene_msaa_samples,
                binary_archive_hit: archive_enabled && archive_existed,
                engine3d_compile_us,
                ocean_compile_us,
                total_compile_us,
            }
        };
        unsafe { objc_autoreleasePoolPop(pool) };
        result
    })
}

/// Hydrates lazy 3D/Ocean/PBR scene pipeline handles onto `driver` on the first frame that actually submits a `DirectGpuScenePass`.
///
/// # Arguments
///
/// - `&mut NativeGpuDriver` - Live Metal driver requiring 3D/scene pipelines.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn hydrate_metal_scene_3d_pipelines_if_needed(driver: &mut NativeGpuDriver) {
    if driver.get_scene_depth_stencil_handle() != 0 {
        return;
    }
    let scene3d: &MetalScene3dPipelineCache =
        init_apple_metal_scene_3d_cache(GraphicsBackend::Metal);
    let NativeGpuDriver {
        engine3d_pipeline_handle,
        ocean_pipeline_handle,
        scene_ocean_pipeline_handle,
        scene_ocean_sky_pipeline_handle,
        scene_boat_pipeline_handle,
        scene_3d_sky_pipeline_handle,
        scene_3d_mesh_pipeline_handle,
        scene_3d_mesh_alpha_pipeline_handle,
        scene_depth_stencil_handle,
        scene_msaa_samples,
        pbr_scene_resources,
        ..
    } = driver;
    let mut targets: [(&mut usize, usize); 9] = [
        (engine3d_pipeline_handle, scene3d.engine3d_pipeline),
        (ocean_pipeline_handle, scene3d.ocean_pipeline),
        (scene_ocean_pipeline_handle, scene3d.scene_ocean_pipeline),
        (
            scene_ocean_sky_pipeline_handle,
            scene3d.scene_ocean_sky_pipeline,
        ),
        (scene_boat_pipeline_handle, scene3d.scene_boat_pipeline),
        (scene_3d_sky_pipeline_handle, scene3d.scene_3d_sky_pipeline),
        (
            scene_3d_mesh_pipeline_handle,
            scene3d.scene_3d_mesh_pipeline,
        ),
        (
            scene_3d_mesh_alpha_pipeline_handle,
            scene3d.scene_3d_mesh_alpha_pipeline,
        ),
        (scene_depth_stencil_handle, scene3d.scene_depth_stencil),
    ];
    for (slot, src) in targets.iter_mut() {
        if **slot != 0 {
            release_native_gpu_object(**slot);
        }
        **slot = mtl_retain_handle(*src);
    }
    for idx in 0..5 {
        let slot: &mut usize = &mut pbr_scene_resources.pipelines[idx];
        if *slot != 0 {
            release_native_gpu_object(*slot);
        }
        *slot = mtl_retain_handle(scene3d.scene_pbr_pipelines[idx]);
    }
    *scene_msaa_samples = scene3d.scene_msaa_samples;
}

/// Retains and returns handles from the process-wide Apple Metal shared UI + Blur pipeline cache (plus already-warm 3D/scene handles if precompiled) for a new `NativeGpuDriver`.
///
/// # Arguments
///
/// - `GraphicsBackend` - Requested graphics backend.
///
/// # Returns
///
/// - `NativeGpuProbeOutput` - Retained device, queue, library, pipelines, and dummy texture handles.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn probe_apple_metal_full(backend: GraphicsBackend) -> NativeGpuProbeOutput {
    let cached: &MetalSharedPipelineCache = init_apple_metal_shared_cache(backend);
    let scene3d: Option<&MetalScene3dPipelineCache> = METAL_SHARED_SCENE_3D_PIPELINE.get();
    NativeGpuProbeOutput {
        adapter: cached.adapter.clone(),
        device_handle: mtl_retain_handle(cached.device),
        queue_handle: mtl_retain_handle(cached.queue),
        library_handle: mtl_retain_handle(cached.library),
        pipeline_handle: mtl_retain_handle(cached.pipeline),
        blur_pipeline_handle: mtl_retain_handle(cached.blur_pipeline),
        blur_up_pipeline_handle: mtl_retain_handle(cached.blur_up_pipeline),
        engine3d_pipeline_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.engine3d_pipeline))
            .unwrap_or(0),
        ocean_pipeline_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.ocean_pipeline))
            .unwrap_or(0),
        scene_ocean_pipeline_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.scene_ocean_pipeline))
            .unwrap_or(0),
        scene_ocean_sky_pipeline_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.scene_ocean_sky_pipeline))
            .unwrap_or(0),
        scene_boat_pipeline_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.scene_boat_pipeline))
            .unwrap_or(0),
        scene_3d_sky_pipeline_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.scene_3d_sky_pipeline))
            .unwrap_or(0),
        scene_3d_mesh_pipeline_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.scene_3d_mesh_pipeline))
            .unwrap_or(0),
        scene_3d_mesh_alpha_pipeline_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.scene_3d_mesh_alpha_pipeline))
            .unwrap_or(0),
        scene_depth_stencil_handle: scene3d
            .map(|s: &MetalScene3dPipelineCache| mtl_retain_handle(s.scene_depth_stencil))
            .unwrap_or(0),
        dummy_r8_tex: mtl_retain_handle(cached.dummy_r8_tex),
        dummy_rgba8_tex: mtl_retain_handle(cached.dummy_rgba8_tex),
        scene_pbr_pipelines: match scene3d {
            Some(s) => [
                mtl_retain_handle(s.scene_pbr_pipelines[0]),
                mtl_retain_handle(s.scene_pbr_pipelines[1]),
                mtl_retain_handle(s.scene_pbr_pipelines[2]),
                mtl_retain_handle(s.scene_pbr_pipelines[3]),
                mtl_retain_handle(s.scene_pbr_pipelines[4]),
            ],
            None => [0; 5],
        },
        scene_msaa_samples: scene3d
            .map(|s: &MetalScene3dPipelineCache| s.scene_msaa_samples)
            .unwrap_or(1),
    }
}

/// Returns the process-wide `OnceLock`-cached Objective-C selector pointers for Metal hot-path submission and encoding.
///
/// # Returns
///
/// - `&'static MetalSelectors` - Cached Metal selector addresses.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn cached_metal_selectors() -> &'static MetalSelectors {
    METAL_SELECTORS.get_or_init(|| MetalSelectors {
        retain: mtl_sel_cstr(MTL_SEL_RETAIN) as usize,
        new_buffer_with_bytes: mtl_sel_cstr(MTL_SEL_NEW_BUFFER) as usize,
        new_buffer_with_length: mtl_sel_cstr(MTL_SEL_NEW_BUFFER_LENGTH) as usize,
        contents: mtl_sel_cstr(MTL_SEL_CONTENTS) as usize,
        command_buffer: mtl_sel_cstr(MTL_SEL_CMD_BUFFER) as usize,
        render_encoder: mtl_sel_cstr(MTL_SEL_RENDER_ENCODER) as usize,
        set_pipeline_state: mtl_sel_cstr(MTL_SEL_SET_PIPELINE_STATE) as usize,
        set_vertex_buffer: mtl_sel_cstr(MTL_SEL_SET_VERTEX_BUFFER) as usize,
        set_vertex_bytes: mtl_sel_cstr(MTL_SEL_SET_VERTEX_BYTES) as usize,
        set_fragment_texture: mtl_sel_cstr(MTL_SEL_SET_FRAGMENT_TEXTURE) as usize,
        set_fragment_bytes: mtl_sel_cstr(MTL_SEL_SET_FRAGMENT_BYTES) as usize,
        set_scissor_rect: mtl_sel_cstr(MTL_SEL_SET_SCISSOR_RECT) as usize,
        set_viewport: mtl_sel_cstr(MTL_SEL_SET_VIEWPORT) as usize,
        set_front_facing_winding: mtl_sel_cstr(MTL_SEL_SET_FRONT_FACING_WINDING) as usize,
        draw_primitives_instanced: mtl_sel_cstr(MTL_SEL_DRAW_PRIMITIVES_INSTANCED) as usize,
        end_encoding: mtl_sel_cstr(MTL_SEL_END_ENCODING) as usize,
        present_drawable: mtl_sel_cstr(MTL_SEL_PRESENT_DRAWABLE) as usize,
        #[cfg(not(target_abi = "sim"))]
        add_presented_handler: mtl_sel_cstr(MTL_SEL_ADD_PRESENTED_HANDLER) as usize,
        add_completed_handler: mtl_sel_cstr(MTL_SEL_ADD_COMPLETED_HANDLER) as usize,
        #[cfg(not(target_abi = "sim"))]
        presented_time: mtl_sel_cstr(MTL_SEL_PRESENTED_TIME) as usize,
        responds_to_sel: mtl_sel_cstr(MTL_SEL_RESPONDS_TO_SEL) as usize,
        status: mtl_sel_cstr(MTL_SEL_STATUS) as usize,
        wait_until_completed: mtl_sel_cstr(MTL_SEL_WAIT_UNTIL_COMPLETED) as usize,
        wait_until_scheduled: mtl_sel_cstr(MTL_SEL_WAIT_UNTIL_SCHEDULED) as usize,
        present: mtl_sel_cstr(MTL_SEL_PRESENT) as usize,
        gpu_start_time: mtl_sel_cstr(MTL_SEL_GPU_START_TIME) as usize,
        gpu_end_time: mtl_sel_cstr(MTL_SEL_GPU_END_TIME) as usize,
        next_drawable: mtl_sel_cstr(MTL_SEL_NEXT_DRAWABLE) as usize,
        set_drawable_size: mtl_sel_cstr(MTL_SEL_SET_DRAWABLE_SIZE) as usize,
        texture: mtl_sel_cstr(MTL_SEL_TEXTURE) as usize,
        width: mtl_sel_cstr(MTL_SEL_WIDTH) as usize,
        height: mtl_sel_cstr(MTL_SEL_HEIGHT) as usize,
        render_pass_desc: mtl_sel_cstr(MTL_SEL_RENDER_PASS_DESC) as usize,
        color_attachments: mtl_sel_cstr(MTL_SEL_COLOR_ATTACHMENTS) as usize,
        object_at_index: mtl_sel_cstr(MTL_SEL_OBJECT_AT_INDEX) as usize,
        set_texture: mtl_sel_cstr(MTL_SEL_SET_TEXTURE) as usize,
        set_resolve_texture: mtl_sel_cstr(MTL_SEL_SET_RESOLVE_TEXTURE) as usize,
        set_load_action: mtl_sel_cstr(MTL_SEL_SET_LOAD_ACTION) as usize,
        set_store_action: mtl_sel_cstr(MTL_SEL_SET_STORE_ACTION) as usize,
        set_clear_color: mtl_sel_cstr(MTL_SEL_SET_CLEAR_COLOR) as usize,
        depth_attachment: mtl_sel_cstr(MTL_SEL_DEPTH_ATTACHMENT) as usize,
        set_clear_depth: mtl_sel_cstr(MTL_SEL_SET_CLEAR_DEPTH) as usize,
        set_depth_stencil_state: mtl_sel_cstr(MTL_SEL_SET_DEPTH_STENCIL_STATE) as usize,
        replace_region: mtl_sel_cstr(MTL_SEL_REPLACE_REGION) as usize,
        set_fragment_buffer: mtl_sel_cstr(MTL_SEL_SET_FRAGMENT_BUFFER) as usize,
        draw_indexed_instanced: mtl_sel_cstr(MTL_SEL_DRAW_INDEXED_INSTANCED) as usize,
        new_texture_view: mtl_sel_cstr(MTL_SEL_NEW_TEXTURE_VIEW) as usize,
        commit: mtl_sel_cstr(MTL_SEL_COMMIT) as usize,
        release: mtl_sel_cstr(MTL_SEL_RELEASE) as usize,
    })
}

/// Resolves whether macOS `CAMetalLayer.displaySyncEnabled` should be active for `mode` (`Immediate`/`Mailbox` default `false` for uncapped throughput; env overrides respected).
///
/// # Arguments
///
/// - `PresentMode` - Requested swapchain presentation synchronization mode.
///
/// # Returns
///
/// - `bool` - `true` for hardware display VSync; `false` for uncapped non-blocking presentation.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[must_use]
pub(crate) fn metal_preferred_display_sync_enabled_for_mode(mode: PresentMode) -> bool {
    if let Ok(val) = env::var(ENV_UNCAPPED_PRESENT) {
        let trimmed: &str = val.trim();
        if trimmed == MTL_ENV_VALUE_ON || trimmed.eq_ignore_ascii_case(MTL_ENV_VALUE_TRUE) {
            return false;
        }
        if trimmed == MTL_ENV_VALUE_OFF || trimmed.eq_ignore_ascii_case(MTL_ENV_VALUE_FALSE) {
            return true;
        }
    }
    if let Ok(val) = env::var(ENV_METAL_DISPLAY_SYNC) {
        let trimmed: &str = val.trim();
        if trimmed == MTL_ENV_VALUE_OFF || trimmed.eq_ignore_ascii_case(MTL_ENV_VALUE_FALSE) {
            return false;
        }
        if trimmed == MTL_ENV_VALUE_ON || trimmed.eq_ignore_ascii_case(MTL_ENV_VALUE_TRUE) {
            return true;
        }
    }
    mode == PresentMode::VSync
}

/// Resolves whether macOS `CAMetalLayer.displaySyncEnabled` should be active by default (`false` for uncapped default `PresentMode::Immediate`).
///
/// # Returns
///
/// - `bool` - `true` when display sync is explicitly forced; `false` for uncapped non-blocking presentation.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[must_use]
pub(crate) fn metal_preferred_display_sync_enabled() -> bool {
    metal_preferred_display_sync_enabled_for_mode(PresentMode::default())
}

/// Applies `CAMetalLayer.displaySyncEnabled` when supported by the host Apple OS layer (macOS).
///
/// # Arguments
///
/// - `usize` - Target `CAMetalLayer*` pointer.
/// - `bool` - `true` for hardware display sync; `false` for uncapped non-blocking throughput.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_set_layer_display_sync(layer_handle: usize, enabled: bool) {
    if layer_handle == 0 {
        return;
    }
    let layer: *mut c_void = layer_handle as *mut c_void;
    let sel_sync: *mut c_void = mtl_sel_cstr(MTL_SEL_SET_DISPLAY_SYNC);
    if mtl_responds_to_sel(layer, sel_sync) {
        mtl_send_void_bool(layer, sel_sync, enabled);
    }
}

/// Updates `CAMetalLayer.presentsWithTransaction` directly on an attached Apple Metal layer.
///
/// # Arguments
///
/// - `usize` - Target `CAMetalLayer*` pointer.
/// - `bool` - `true` for synchronous CoreAnimation live-resize transaction commits; `false` for uncapped async draws.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_set_layer_presents_with_transaction(layer_handle: usize, enabled: bool) {
    if layer_handle == 0 {
        return;
    }
    let layer: *mut c_void = layer_handle as *mut c_void;
    let sel_tx: *mut c_void = mtl_sel_cstr(MTL_SEL_SET_PRESENTS_WITH_TRANSACTION);
    if mtl_responds_to_sel(layer, sel_tx) {
        mtl_send_void_bool(layer, sel_tx, enabled);
    }
}

/// Configures a `CAMetalLayer*` for direct triple-buffered GPU draw (`BGRA8Unorm`, `framebufferOnly = YES`, `maximumDrawableCount = 3`).
///
/// # Arguments
///
/// - `usize` - Retained `id<MTLDevice>` handle.
/// - `usize` - Target `CAMetalLayer*` pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_configure_layer(device_handle: usize, layer_handle: usize) {
    if device_handle == 0 || layer_handle == 0 {
        return;
    }
    let layer: *mut c_void = layer_handle as *mut c_void;
    mtl_send_void_ptr1(
        layer,
        mtl_sel_cstr(MTL_SEL_SET_DEVICE),
        device_handle as *mut c_void,
    );
    mtl_send_void_usize(
        layer,
        mtl_sel_cstr(MTL_SEL_SET_PIXEL_FORMAT),
        MTL_PIXEL_FORMAT_BGRA8_UNORM,
    );
    mtl_send_void_bool(layer, mtl_sel_cstr(MTL_SEL_SET_FRAMEBUFFER_ONLY), true);
    #[cfg(target_os = "macos")]
    {
        let srgb_space: usize = macos_create_device_rgb_space();
        if srgb_space != 0 {
            let sel_cs: *mut c_void = mtl_sel_cstr(OBJC_SEL_SET_COLORSPACE);
            if mtl_responds_to_sel(layer, sel_cs) {
                mtl_send_void_ptr1(layer, sel_cs, srgb_space as *mut c_void);
            }
            macos_release_color_space(srgb_space);
        }
    }
    let sel_max: *mut c_void = mtl_sel_cstr(MTL_SEL_SET_MAX_DRAWABLE_COUNT);
    if mtl_responds_to_sel(layer, sel_max) {
        mtl_send_void_usize(layer, sel_max, GPU_DRIVER_RING_SLOTS);
    }
    metal_set_layer_display_sync(layer_handle, metal_preferred_display_sync_enabled());
}

/// Uploads a dirty R8 or RGBA8 sub-rectangle into a Metal `MTLTexture` via `replaceRegion:mipmapLevel:withBytes:bytesPerRow:`.
///
/// # Arguments
///
/// - `usize` - Retained `id<MTLDevice>` handle.
/// - `&mut usize` - Resident `id<MTLTexture>` handle (`0` lazily allocates a new texture).
/// - `GpuAtlasPixelFormat` - Target Metal pixel format.
/// - `(u32, u32)` - Backing texture dimensions `(width, height)`.
/// - `(u32, u32, u32, u32)` - Dirty sub-region `(x, y, width, height)`.
/// - `&[u8]` - Source pixel slice.
/// - `usize` - Row stride in bytes.
///
/// # Returns
///
/// - `bool` - `true` when the dirty sub-rectangle uploaded cleanly.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_upload_texture_dirty_rect(
    device_handle: usize,
    texture_handle: &mut usize,
    format: GpuAtlasPixelFormat,
    tex_dims: (u32, u32),
    dirty_rect: (u32, u32, u32, u32),
    bytes: &[u8],
    bytes_per_row: usize,
) -> bool {
    if device_handle == 0 || dirty_rect.2 == 0 || dirty_rect.3 == 0 || bytes.is_empty() {
        return false;
    }
    let (tex_w, tex_h): (u32, u32) = (
        tex_dims.0.clamp(1, MTL_MAX_TEXTURE_DIM),
        tex_dims.1.clamp(1, MTL_MAX_TEXTURE_DIM),
    );
    let bpp: usize = match format {
        GpuAtlasPixelFormat::R8Unorm => 1,
        GpuAtlasPixelFormat::Rgba8Unorm => 4,
    };
    let rx: u32 = dirty_rect.0;
    let ry: u32 = dirty_rect.1;
    let rw: u32 = dirty_rect.2;
    let rh: u32 = dirty_rect.3;
    let min_row_bytes: usize = (rw as usize).saturating_mul(bpp);
    let required_bytes: usize = ((rh.saturating_sub(1)) as usize)
        .saturating_mul(bytes_per_row)
        .saturating_add(min_row_bytes);
    if rx.saturating_add(rw) > tex_w
        || ry.saturating_add(rh) > tex_h
        || bytes_per_row < min_row_bytes
        || required_bytes > bytes.len()
    {
        return false;
    }
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let sel: &MetalSelectors = cached_metal_selectors();
    let cur_w: usize = if *texture_handle != 0 {
        mtl_send_usize0(*texture_handle as *mut c_void, sel.width as *mut c_void)
    } else {
        0
    };
    let cur_h: usize = if *texture_handle != 0 {
        mtl_send_usize0(*texture_handle as *mut c_void, sel.height as *mut c_void)
    } else {
        0
    };
    if *texture_handle == 0 || cur_w != tex_w as usize || cur_h != tex_h as usize {
        if *texture_handle != 0 {
            mtl_send_void0(*texture_handle as *mut c_void, sel.release as *mut c_void);
        }
        *texture_handle = metal_create_texture(device_handle as *mut c_void, format, tex_w, tex_h);
    }
    if *texture_handle == 0 {
        unsafe { objc_autoreleasePoolPop(pool) };
        return false;
    }
    let region: MtlRegion = MtlRegion {
        origin: MtlOrigin {
            x: dirty_rect.0 as usize,
            y: dirty_rect.1 as usize,
            z: 0,
        },
        size: MtlSize {
            width: dirty_rect.2 as usize,
            height: dirty_rect.3 as usize,
            depth: 1,
        },
    };
    unsafe {
        let send_replace: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            MtlRegion,
            usize,
            *const c_void,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        send_replace(
            *texture_handle as *mut c_void,
            sel.replace_region as *mut c_void,
            region,
            0,
            bytes.as_ptr().cast::<c_void>(),
            bytes_per_row,
        );
        objc_autoreleasePoolPop(pool);
    }
    true
}

/// Uploads packed 64-byte `GpuPrimitiveInstance` buffers into a 3-slot fenced Metal ring, encodes real instanced `MTLRenderCommandEncoder` draws when a `CAMetalLayer` is bound, and commits with presentation timing handlers.
///
/// # Arguments
///
/// - `&mut NativeGpuDriver` - Mutable GPU driver holding ring slots, pipelines, textures, and layer handle.
/// - `u32` - Physical surface width in pixels.
/// - `u32` - Physical surface height in pixels.
/// - `Color` - Surface clear color.
/// - `&[GpuBatch]` - Ordered GPU batches to encode and submit.
/// - `Option<&DirectGpuScenePass>` - Optional borrowed offscreen scene pass overriding staged pass without cloning.
///
/// # Returns
///
/// - `Result<usize, PlatformError>` - Total 64-byte `GpuPrimitiveInstance` records uploaded and submitted, or a transient surface error when the layer has no drawable.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_submit_ring_frame(
    driver: &mut NativeGpuDriver,
    width: u32,
    height: u32,
    clear_color: Color,
    batches: &[GpuBatch],
    explicit_scene_pass: Option<&DirectGpuScenePass>,
) -> Result<usize, PlatformError> {
    let total_instances: usize = batches
        .iter()
        .map(|blue_val: &GpuBatch| {
            blue_val
                .get_primitives()
                .len()
                .max(blue_val.get_instances().len())
        })
        .sum();
    let device_handle: usize = driver.get_device_handle();
    let queue_handle: usize = driver.get_queue_handle();
    let layer_handle: usize = driver.get_surface_layer_handle();
    if device_handle == 0 || queue_handle == 0 || layer_handle == 0 {
        return Ok(total_instances);
    }
    if explicit_scene_pass.is_some() || driver.pending_gpu_scene_pass.is_some() {
        hydrate_metal_scene_3d_pipelines_if_needed(driver);
    }
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let sel: &MetalSelectors = cached_metal_selectors();
    let sel_rel: *mut c_void = sel.release as *mut c_void;
    let slot_idx: usize = driver.get_ring_cursor() % GPU_DRIVER_RING_SLOTS;
    let device: *mut c_void = device_handle as *mut c_void;
    let queue: *mut c_void = queue_handle as *mut c_void;
    let pipeline: *mut c_void = driver.get_pipeline_handle() as *mut c_void;
    let blur_down_pso: *mut c_void = driver.get_blur_pipeline_handle() as *mut c_void;
    let blur_up_pso: *mut c_void = driver.get_blur_up_pipeline_handle() as *mut c_void;
    let scene_pipelines: [*mut c_void; 7] = [
        driver.get_scene_ocean_pipeline_handle() as *mut c_void,
        driver.get_scene_boat_pipeline_handle() as *mut c_void,
        driver.get_scene_3d_sky_pipeline_handle() as *mut c_void,
        driver.get_scene_3d_mesh_pipeline_handle() as *mut c_void,
        driver.get_scene_depth_stencil_handle() as *mut c_void,
        driver.get_scene_3d_mesh_alpha_pipeline_handle() as *mut c_void,
        driver.get_scene_ocean_sky_pipeline_handle() as *mut c_void,
    ];
    let layer_ptr: *mut c_void = layer_handle as *mut c_void;
    let tex_r8: *mut c_void = driver.get_glyph_r8_texture_handle() as *mut c_void;
    let tex_rgba8: *mut c_void = driver.get_glyph_rgba8_texture_handle() as *mut c_void;
    let tex_img: *mut c_void = driver.get_image_texture_handle() as *mut c_void;
    let raw_ext: usize = driver.get_external_texture_handle();
    let mut tex_ext: *mut c_void = if raw_ext != 0 {
        raw_ext as *mut c_void
    } else {
        tex_rgba8
    };
    let has_blur_batches: bool = !blur_down_pso.is_null()
        && !blur_up_pso.is_null()
        && batches.iter().any(|batch_item: &GpuBatch| {
            batch_item
                .get_primitives()
                .iter()
                .any(|prim_item: &GpuPrimitiveInstance| {
                    prim_item.prim_kind() == PrimKind::BackdropBlur
                })
        });
    let present_with_transaction: bool = driver.get_present_with_transaction();
    #[cfg(not(target_abi = "sim"))]
    let attach_presented_handler: bool = driver.should_attach_presented_handler();
    let total_bytes: usize = total_instances.saturating_mul(size_of::<GpuPrimitiveInstance>());
    let NativeGpuDriver {
        ring_slots,
        ring_cursor,
        staging_buffer_handle,
        staging_contents_ptr,
        staging_buffer_capacity,
        staging_reallocations,
        scratch_primitives,
        blur_scene_texture_handle,
        blur_half_texture_handle,
        blur_full_texture_handle,
        blur_texture_dims,
        scene_color_texture_handle,
        scene_depth_texture_handle,
        scene_color_texture_handles,
        scene_depth_texture_handles,
        scene_texture_dims_slots,
        scene_msaa_samples,
        scene_msaa_color_texture_handles,
        scene_msaa_depth_texture_handles,
        scene_msaa_texture_dims_slots,
        scene_ocean_sky_texture_handle,
        scene_ocean_sky_last_time,
        scene_ocean_sky_last_sun,
        scene_ocean_sky_texture_handles,
        scene_ocean_sky_last_times,
        scene_ocean_sky_last_suns,
        scene_wake_texture_handle,
        scene_wake_texture_handles,
        scene_texture_dims,
        scene_3d_vertex_buffer_handle,
        scene_3d_vertex_revision,
        scene_3d_vertex_capacity,
        scene_3d_instance_buffer_handle,
        scene_3d_instance_capacity,
        scene_3d_instance_buffer_handles,
        scene_3d_instance_capacities,
        scene_boat_buffer_handle,
        scene_boat_capacity,
        scene_boat_buffer_handles,
        scene_boat_capacities,
        pending_gpu_scene_pass,
        pbr_scene_resources,
        cached_drawable_dims,
        ..
    } = driver;
    let taken_scene_pass: Option<DirectGpuScenePass> = pending_gpu_scene_pass.take();
    let frame_scene_pass: Option<&DirectGpuScenePass> =
        explicit_scene_pass.or(taken_scene_pass.as_ref());
    let slot: &mut NativeGpuRingSlot = &mut ring_slots[slot_idx];
    let prev_cmd: usize = slot.get_in_flight_cmd_buffer();
    if prev_cmd != 0 {
        let status: usize = mtl_send_usize0(prev_cmd as *mut c_void, sel.status as *mut c_void);
        if status < MTL_CMD_BUFFER_STATUS_COMPLETED {
            mtl_send_void0(
                prev_cmd as *mut c_void,
                sel.wait_until_completed as *mut c_void,
            );
        }
        mtl_send_void0(prev_cmd as *mut c_void, sel_rel);
        slot.set_in_flight_cmd_buffer(0);
    }
    if total_bytes > 0
        && (slot.get_buffer_handle() == 0
            || slot.get_contents_ptr() == 0
            || total_bytes > slot.get_capacity_bytes())
    {
        if slot.get_buffer_handle() != 0 {
            mtl_send_void0(slot.get_buffer_handle() as *mut c_void, sel_rel);
            slot.set_buffer_handle(0);
            slot.set_contents_ptr(0);
            slot.set_capacity_bytes(0);
        }
        let alloc_bytes: usize = total_bytes.max(4096).next_power_of_two();
        unsafe {
            let send_new_len: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                usize,
                usize,
            ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
            let new_buf: *mut c_void = send_new_len(
                device,
                sel.new_buffer_with_length as *mut c_void,
                alloc_bytes,
                0,
            );
            if !new_buf.is_null() {
                let ptr: *mut c_void = mtl_send_ptr0(new_buf, sel.contents as *mut c_void);
                if !ptr.is_null() {
                    slot.set_buffer_handle(new_buf as usize);
                    slot.set_contents_ptr(ptr as usize);
                    slot.set_capacity_bytes(alloc_bytes);
                    *staging_reallocations = staging_reallocations.wrapping_add(1);
                } else {
                    mtl_send_void0(new_buf, sel_rel);
                }
            }
        }
    }
    let buf_handle: usize = slot.get_buffer_handle();
    let contents_ptr: usize = slot.get_contents_ptr();
    let capacity_bytes: usize = slot.get_capacity_bytes();
    *staging_buffer_handle = buf_handle;
    *staging_contents_ptr = contents_ptr;
    *staging_buffer_capacity = capacity_bytes;
    if contents_ptr != 0 && total_bytes > 0 && total_bytes <= capacity_bytes {
        unsafe {
            let mut dst: *mut u8 = (contents_ptr as *mut c_void).cast::<u8>();
            for batch in batches.iter() {
                let prims: &[GpuPrimitiveInstance] = batch.get_primitives();
                if !prims.is_empty() {
                    let byte_len: usize = size_of_val(prims);
                    dst.copy_from_nonoverlapping(prims.as_ptr().cast::<u8>(), byte_len);
                    dst = dst.add(byte_len);
                } else if !batch.get_instances().is_empty() {
                    scratch_primitives.clear();
                    for quad in batch.get_instances().iter() {
                        scratch_primitives.push(GpuPrimitiveInstance::from_quad_instance(
                            quad,
                            batch.get_texture_slot(),
                            batch.get_layer_id(),
                        ));
                    }
                    let byte_len: usize = size_of_val(scratch_primitives.as_slice());
                    dst.copy_from_nonoverlapping(
                        scratch_primitives.as_ptr().cast::<u8>(),
                        byte_len,
                    );
                    dst = dst.add(byte_len);
                }
            }
        }
    }
    let cmd_buf: *mut c_void = mtl_send_ptr0(queue, sel.command_buffer as *mut c_void);
    if !cmd_buf.is_null() {
        let sel_completed: *mut c_void = sel.add_completed_handler as *mut c_void;
        if mtl_responds_to_sel(cmd_buf, sel_completed) {
            mtl_send_void_ptr1(cmd_buf, sel_completed, metal_completed_block_ptr());
        }
        let mut sync_present_drawable: *mut c_void = null_mut();
        if !layer_ptr.is_null() && !pipeline.is_null() {
            if width > 0
                && height > 0
                && *cached_drawable_dims != (width, height)
                && mtl_responds_to_sel(layer_ptr, sel.set_drawable_size as *mut c_void)
            {
                let target_w: f64 = f64::from(width.clamp(1, MTL_MAX_TEXTURE_DIM));
                let target_h: f64 = f64::from(height.clamp(1, MTL_MAX_TEXTURE_DIM));
                // SAFETY: `-[CAMetalLayer setDrawableSize:]` takes a single `CGSize` (`{ f64, f64 }`) value.
                unsafe {
                    let set_size: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlCgSize) =
                        transmute(objc_msgSend as *const c_void);
                    set_size(
                        layer_ptr,
                        sel.set_drawable_size as *mut c_void,
                        MtlCgSize {
                            width: target_w,
                            height: target_h,
                        },
                    );
                }
                *cached_drawable_dims = (width, height);
            }
            let drawable: *mut c_void = mtl_send_ptr0(layer_ptr, sel.next_drawable as *mut c_void);
            if drawable.is_null() {
                if explicit_scene_pass.is_none() {
                    *pending_gpu_scene_pass = taken_scene_pass;
                }
                unsafe { objc_autoreleasePoolPop(pool) };
                return Err(PlatformError::SurfaceError(
                    ERR_METAL_DRAWABLE_UNAVAILABLE.to_string(),
                ));
            }
            {
                let drawable_tex: *mut c_void = mtl_send_ptr0(drawable, sel.texture as *mut c_void);
                let pass_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_PASS_DESC);
                if !drawable_tex.is_null() && !pass_cls.is_null() {
                    let tex_w: usize = mtl_send_usize0(drawable_tex, sel.width as *mut c_void);
                    let tex_h: usize = mtl_send_usize0(drawable_tex, sel.height as *mut c_void);
                    let draw_w: usize = if tex_w > 0 {
                        tex_w
                    } else {
                        width.max(1) as usize
                    };
                    let draw_h: usize = if tex_h > 0 {
                        tex_h
                    } else {
                        height.max(1) as usize
                    };
                    let clear_rgba: [f32; 4] = clear_color.to_f32_array();
                    let mtl_clear: MtlClearColor = MtlClearColor {
                        red: clear_rgba[0] as f64,
                        green: clear_rgba[1] as f64,
                        blue: clear_rgba[2] as f64,
                        alpha: clear_rgba[3] as f64,
                    };
                    let mut use_blur_offscreen: bool = false;
                    let mut scene_tex_ptr: *mut c_void = null_mut();
                    let mut half_tex_ptr: *mut c_void = null_mut();
                    let mut full_tex_ptr: *mut c_void = null_mut();
                    let half_w_u32: u32 = ((draw_w as u32) / 2).max(1);
                    let half_h_u32: u32 = ((draw_h as u32) / 2).max(1);
                    if has_blur_batches {
                        let target_dims: (u32, u32) = (draw_w as u32, draw_h as u32);
                        if *blur_scene_texture_handle == 0
                            || *blur_half_texture_handle == 0
                            || *blur_full_texture_handle == 0
                            || *blur_texture_dims != target_dims
                        {
                            release_native_gpu_object(*blur_scene_texture_handle);
                            release_native_gpu_object(*blur_half_texture_handle);
                            release_native_gpu_object(*blur_full_texture_handle);
                            let unified_mem: bool = cfg!(target_arch = "aarch64");
                            *blur_scene_texture_handle = metal_create_offscreen_render_texture(
                                device_handle,
                                target_dims.0,
                                target_dims.1,
                                unified_mem,
                            );
                            *blur_half_texture_handle = metal_create_offscreen_render_texture(
                                device_handle,
                                half_w_u32,
                                half_h_u32,
                                unified_mem,
                            );
                            *blur_full_texture_handle = metal_create_offscreen_render_texture(
                                device_handle,
                                target_dims.0,
                                target_dims.1,
                                unified_mem,
                            );
                            *blur_texture_dims = target_dims;
                        }
                        scene_tex_ptr = *blur_scene_texture_handle as *mut c_void;
                        half_tex_ptr = *blur_half_texture_handle as *mut c_void;
                        full_tex_ptr = *blur_full_texture_handle as *mut c_void;
                        use_blur_offscreen = !scene_tex_ptr.is_null()
                            && !half_tex_ptr.is_null()
                            && !full_tex_ptr.is_null();
                    }
                    let primary_target: *mut c_void = if use_blur_offscreen {
                        scene_tex_ptr
                    } else {
                        drawable_tex
                    };
                    if let Some(scene_pass) = frame_scene_pass {
                        let mut scene_tex_handles: [usize; 5] = [
                            scene_color_texture_handles[slot_idx],
                            scene_depth_texture_handles[slot_idx],
                            scene_wake_texture_handles[slot_idx],
                            scene_msaa_color_texture_handles[slot_idx],
                            scene_msaa_depth_texture_handles[slot_idx],
                        ];
                        let mut scene_tex_dims_pair: [(u32, u32); 2] = [
                            scene_texture_dims_slots[slot_idx],
                            scene_msaa_texture_dims_slots[slot_idx],
                        ];
                        let mut scene_buf_handles: [usize; 6] = [
                            *scene_3d_vertex_buffer_handle,
                            *scene_3d_vertex_capacity,
                            scene_3d_instance_buffer_handles[slot_idx],
                            scene_3d_instance_capacities[slot_idx],
                            scene_boat_buffer_handles[slot_idx],
                            scene_boat_capacities[slot_idx],
                        ];
                        let maybe_scene_tex: Option<*mut c_void> = metal_encode_gpu_scene_pass(
                            [cmd_buf, pass_cls, device],
                            scene_pipelines,
                            (
                                &mut scene_tex_handles,
                                &mut scene_tex_dims_pair,
                                *scene_msaa_samples,
                            ),
                            (
                                &mut scene_ocean_sky_texture_handles[slot_idx],
                                &mut scene_ocean_sky_last_times[slot_idx],
                                &mut scene_ocean_sky_last_suns[slot_idx],
                            ),
                            (&mut scene_buf_handles, scene_3d_vertex_revision),
                            (pbr_scene_resources, slot_idx, tex_rgba8),
                            scene_pass,
                        );
                        scene_color_texture_handles[slot_idx] = scene_tex_handles[0];
                        scene_depth_texture_handles[slot_idx] = scene_tex_handles[1];
                        scene_wake_texture_handles[slot_idx] = scene_tex_handles[2];
                        scene_msaa_color_texture_handles[slot_idx] = scene_tex_handles[3];
                        scene_msaa_depth_texture_handles[slot_idx] = scene_tex_handles[4];
                        scene_texture_dims_slots[slot_idx] = scene_tex_dims_pair[0];
                        scene_msaa_texture_dims_slots[slot_idx] = scene_tex_dims_pair[1];
                        *scene_color_texture_handle = scene_color_texture_handles[slot_idx];
                        *scene_depth_texture_handle = scene_depth_texture_handles[slot_idx];
                        *scene_texture_dims = scene_texture_dims_slots[slot_idx];
                        *scene_ocean_sky_texture_handle = scene_ocean_sky_texture_handles[slot_idx];
                        *scene_ocean_sky_last_time = scene_ocean_sky_last_times[slot_idx];
                        *scene_ocean_sky_last_sun = scene_ocean_sky_last_suns[slot_idx];
                        *scene_wake_texture_handle = scene_wake_texture_handles[slot_idx];
                        *scene_3d_vertex_buffer_handle = scene_buf_handles[0];
                        *scene_3d_vertex_capacity = scene_buf_handles[1];
                        scene_3d_instance_buffer_handles[slot_idx] = scene_buf_handles[2];
                        scene_3d_instance_capacities[slot_idx] = scene_buf_handles[3];
                        scene_boat_buffer_handles[slot_idx] = scene_buf_handles[4];
                        scene_boat_capacities[slot_idx] = scene_buf_handles[5];
                        *scene_3d_instance_buffer_handle = scene_buf_handles[2];
                        *scene_3d_instance_capacity = scene_buf_handles[3];
                        *scene_boat_buffer_handle = scene_buf_handles[4];
                        *scene_boat_capacity = scene_buf_handles[5];
                        if let Some(rendered_scene_tex) = maybe_scene_tex {
                            tex_ext = rendered_scene_tex;
                        }
                    }
                    let mut active_encoder: *mut c_void = metal_begin_ui_render_encoder(
                        cmd_buf,
                        pass_cls,
                        primary_target,
                        (MTL_LOAD_ACTION_CLEAR, mtl_clear),
                        (draw_w, draw_h),
                        (pipeline, buf_handle as *mut c_void),
                        [tex_r8, tex_rgba8, tex_img, tex_ext],
                    );
                    let mut base_instance: usize = 0;
                    for batch in batches.iter() {
                        let count: usize = batch
                            .get_primitives()
                            .len()
                            .max(batch.get_instances().len());
                        if count == 0 || buf_handle == 0 {
                            continue;
                        }
                        let is_blur_batch: bool = use_blur_offscreen
                            && batch.get_primitives().iter().any(
                                |prim_item: &GpuPrimitiveInstance| {
                                    prim_item.prim_kind() == PrimKind::BackdropBlur
                                },
                            );
                        if is_blur_batch {
                            if !active_encoder.is_null() {
                                mtl_send_void0(active_encoder, sel.end_encoding as *mut c_void);
                            }
                            let blur_prim_opt: Option<&GpuPrimitiveInstance> = batch
                                .get_primitives()
                                .iter()
                                .find(|prim_item: &&GpuPrimitiveInstance| {
                                    prim_item.prim_kind() == PrimKind::BackdropBlur
                                });
                            let blur_offset: f32 = blur_prim_opt
                                .map_or(2.5, |prim_item: &GpuPrimitiveInstance| {
                                    prim_item.backdrop_blur_offset()
                                });
                            let clip_uv: [f32; 4] = blur_prim_opt.map_or(
                                [0.0; 4],
                                |prim_item: &GpuPrimitiveInstance| {
                                    prim_item.backdrop_blur_clip_uv(
                                        (draw_w as f32, draw_h as f32),
                                        [0.0, 0.0],
                                        false,
                                    )
                                },
                            );
                            let down_uniform: GpuBlurUniforms = GpuBlurUniforms::new(
                                [1.0 / (draw_w.max(1) as f32), 1.0 / (draw_h.max(1) as f32)],
                                blur_offset,
                                GPU_BLUR_PASS_MODE_DOWN,
                                clip_uv,
                            );
                            let up_uniform: GpuBlurUniforms = GpuBlurUniforms::new(
                                [1.0 / (half_w_u32 as f32), 1.0 / (half_h_u32 as f32)],
                                blur_offset,
                                GPU_BLUR_PASS_MODE_UP,
                                clip_uv,
                            );
                            let _: bool = metal_encode_fullscreen_blur_pass(
                                cmd_buf,
                                pass_cls,
                                half_tex_ptr,
                                blur_down_pso,
                                scene_tex_ptr,
                                &down_uniform,
                            );
                            let _: bool = metal_encode_fullscreen_blur_pass(
                                cmd_buf,
                                pass_cls,
                                full_tex_ptr,
                                blur_up_pso,
                                half_tex_ptr,
                                &up_uniform,
                            );
                            active_encoder = metal_begin_ui_render_encoder(
                                cmd_buf,
                                pass_cls,
                                scene_tex_ptr,
                                (MTL_LOAD_ACTION_LOAD, mtl_clear),
                                (draw_w, draw_h),
                                (pipeline, buf_handle as *mut c_void),
                                [tex_r8, tex_rgba8, tex_img, full_tex_ptr],
                            );
                        }
                        if !active_encoder.is_null() {
                            metal_encode_ui_batch_draw(
                                active_encoder,
                                (draw_w, draw_h),
                                batch,
                                count,
                                base_instance,
                            );
                            if is_blur_batch && !tex_ext.is_null() {
                                unsafe {
                                    let send_ftex: unsafe extern "C" fn(
                                        *mut c_void,
                                        *mut c_void,
                                        *mut c_void,
                                        usize,
                                    ) = transmute(objc_msgSend as *const c_void);
                                    send_ftex(
                                        active_encoder,
                                        sel.set_fragment_texture as *mut c_void,
                                        tex_ext,
                                        3,
                                    );
                                }
                            }
                        }
                        base_instance = base_instance.saturating_add(count);
                    }
                    if !active_encoder.is_null() {
                        mtl_send_void0(active_encoder, sel.end_encoding as *mut c_void);
                    }
                    if use_blur_offscreen {
                        let copy_uniform: GpuBlurUniforms = GpuBlurUniforms::new(
                            [1.0 / (draw_w.max(1) as f32), 1.0 / (draw_h.max(1) as f32)],
                            0.5,
                            GPU_BLUR_PASS_MODE_COPY,
                            [0.0; 4],
                        );
                        let _: bool = metal_encode_fullscreen_blur_pass(
                            cmd_buf,
                            pass_cls,
                            drawable_tex,
                            blur_up_pso,
                            scene_tex_ptr,
                            &copy_uniform,
                        );
                    }
                    #[cfg(not(target_abi = "sim"))]
                    if attach_presented_handler {
                        let sel_pres: *mut c_void = sel.add_presented_handler as *mut c_void;
                        if mtl_responds_to_sel(drawable, sel_pres) {
                            mtl_send_void_ptr1(drawable, sel_pres, metal_presented_block_ptr());
                        }
                    }
                    if present_with_transaction {
                        sync_present_drawable = drawable;
                    } else {
                        mtl_send_void_ptr1(cmd_buf, sel.present_drawable as *mut c_void, drawable);
                    }
                }
            }
        }
        let retained_cmd: usize = mtl_retain_handle(cmd_buf as usize);
        slot.set_in_flight_cmd_buffer(retained_cmd);
        let _: u64 = SUBMITTED_GPU_FENCE.fetch_add(1, Ordering::AcqRel);
        mtl_send_void0(cmd_buf, sel.commit as *mut c_void);
        if !sync_present_drawable.is_null() {
            mtl_send_void0(cmd_buf, sel.wait_until_scheduled as *mut c_void);
            mtl_send_void0(sync_present_drawable, sel.present as *mut c_void);
        }
    }
    *ring_cursor = (slot_idx + 1) % GPU_DRIVER_RING_SLOTS;
    unsafe { objc_autoreleasePoolPop(pool) };
    Ok(total_instances)
}

/// Executes Dual-Kawase `blur_down` and `blur_up` ping-pong passes on Apple Metal into persistent offscreen textures.
///
/// # Arguments
///
/// - `&mut NativeGpuDriver` - Mutable Apple Metal GPU driver retaining both `blur_pipeline` and `blur_up_pipeline`.
/// - `u32` - Physical surface width in pixels.
/// - `u32` - Physical surface height in pixels.
/// - `&[GpuBackdropBlurPass]` - Active Dual-Kawase blur regions.
///
/// # Returns
///
/// - `usize` - Number of Dual-Kawase blur regions executed on hardware Metal (`0` when unsupported).
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_execute_dual_kawase_blur_passes(
    driver: &mut NativeGpuDriver,
    width: u32,
    height: u32,
    blur_passes: &[GpuBackdropBlurPass],
) -> usize {
    let device_handle: usize = driver.get_device_handle();
    let queue_handle: usize = driver.get_queue_handle();
    let blur_down_pso: usize = driver.get_blur_pipeline_handle();
    let blur_up_pso: usize = driver.get_blur_up_pipeline_handle();
    if device_handle == 0
        || queue_handle == 0
        || blur_down_pso == 0
        || blur_up_pso == 0
        || blur_passes.is_empty()
    {
        return 0;
    }
    let full_w: u32 = width.max(2);
    let full_h: u32 = height.max(2);
    let half_w: u32 = (full_w / 2).max(1);
    let half_h: u32 = (full_h / 2).max(1);
    let src_tex_handle: usize = if driver.get_external_texture_handle() != 0 {
        driver.get_external_texture_handle()
    } else if driver.get_image_texture_handle() != 0 {
        driver.get_image_texture_handle()
    } else {
        driver.get_glyph_rgba8_texture_handle()
    };
    if src_tex_handle == 0 {
        return 0;
    }
    let NativeGpuDriver {
        blur_half_texture_handle,
        blur_full_texture_handle,
        blur_texture_dims,
        ..
    } = driver;
    if *blur_half_texture_handle == 0
        || *blur_full_texture_handle == 0
        || *blur_texture_dims != (full_w, full_h)
    {
        release_native_gpu_object(*blur_half_texture_handle);
        release_native_gpu_object(*blur_full_texture_handle);
        let unified_mem: bool = cfg!(target_arch = "aarch64");
        *blur_half_texture_handle =
            metal_create_offscreen_render_texture(device_handle, half_w, half_h, unified_mem);
        *blur_full_texture_handle =
            metal_create_offscreen_render_texture(device_handle, full_w, full_h, unified_mem);
        *blur_texture_dims = (full_w, full_h);
    }
    let half_tex: *mut c_void = *blur_half_texture_handle as *mut c_void;
    let full_tex: *mut c_void = *blur_full_texture_handle as *mut c_void;
    if half_tex.is_null() || full_tex.is_null() {
        return 0;
    }
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let sel: &MetalSelectors = cached_metal_selectors();
    let queue: *mut c_void = queue_handle as *mut c_void;
    let cmd_buf: *mut c_void = mtl_send_ptr0(queue, sel.command_buffer as *mut c_void);
    if cmd_buf.is_null() {
        unsafe { objc_autoreleasePoolPop(pool) };
        return 0;
    }
    let sel_completed: *mut c_void = sel.add_completed_handler as *mut c_void;
    if mtl_responds_to_sel(cmd_buf, sel_completed) {
        mtl_send_void_ptr1(cmd_buf, sel_completed, metal_completed_block_ptr());
    }
    let pass_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_PASS_DESC);
    let mut executed: usize = 0;
    let max_regions: usize = blur_passes.len().min(RENDER_GRAPH_MAX_BLUR_PASSES);
    for pass in blur_passes.iter().take(max_regions) {
        let blur_offset: f32 = (pass.get_blur_radius() * 0.25).clamp(0.5, 8.0);
        let clip: Rect = pass.get_clip_rect();
        let fw: f32 = full_w as f32;
        let fh: f32 = full_h as f32;
        let u0: f32 = (clip.get_x() / fw).clamp(0.0, 1.0);
        let v0: f32 = (clip.get_y() / fh).clamp(0.0, 1.0);
        let u1: f32 = (clip.right() / fw).clamp(u0, 1.0);
        let v1: f32 = (clip.bottom() / fh).clamp(v0, 1.0);
        let clip_uv: [f32; 4] = if u1 > u0 && v1 > v0 {
            [u0, v0, u1, v1]
        } else {
            [0.0; 4]
        };
        let down_uniform: GpuBlurUniforms = GpuBlurUniforms::new(
            [1.0 / fw, 1.0 / fh],
            blur_offset,
            GPU_BLUR_PASS_MODE_DOWN,
            clip_uv,
        );
        let up_uniform: GpuBlurUniforms = GpuBlurUniforms::new(
            [1.0 / (half_w as f32), 1.0 / (half_h as f32)],
            blur_offset,
            GPU_BLUR_PASS_MODE_UP,
            clip_uv,
        );
        let down_ok: bool = metal_encode_fullscreen_blur_pass(
            cmd_buf,
            pass_cls,
            half_tex,
            blur_down_pso as *mut c_void,
            src_tex_handle as *mut c_void,
            &down_uniform,
        );
        let up_ok: bool = if down_ok {
            metal_encode_fullscreen_blur_pass(
                cmd_buf,
                pass_cls,
                full_tex,
                blur_up_pso as *mut c_void,
                half_tex,
                &up_uniform,
            )
        } else {
            false
        };
        if down_ok && up_ok {
            executed = executed.saturating_add(1);
        }
    }
    let _: u64 = SUBMITTED_GPU_FENCE.fetch_add(1, Ordering::AcqRel);
    mtl_send_void0(cmd_buf, sel.commit as *mut c_void);
    unsafe { objc_autoreleasePoolPop(pool) };
    executed
}

/// Encodes one fullscreen triangle Dual-Kawase blur render pass (`blur_down` or `blur_up`) into `dst_tex`.
///
/// # Arguments
///
/// - `*mut c_void` - Active `id<MTLCommandBuffer>`.
/// - `*mut c_void` - `MTLRenderPassDescriptor` class pointer.
/// - `*mut c_void` - Destination `id<MTLTexture>` render target.
/// - `*mut c_void` - Compiled Dual-Kawase `id<MTLRenderPipelineState>`.
/// - `*mut c_void` - Source `id<MTLTexture>` sampled at fragment texture index `0`.
/// - `&GpuBlurUniforms` - 32-byte `BlurUniforms` payload bound at fragment buffer index `0`.
///
/// # Returns
///
/// - `bool` - `true` when the render pass encoded cleanly.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_encode_fullscreen_blur_pass(
    cmd_buf: *mut c_void,
    pass_cls: *mut c_void,
    dst_tex: *mut c_void,
    pso: *mut c_void,
    src_tex: *mut c_void,
    uniform: &GpuBlurUniforms,
) -> bool {
    let sel: &MetalSelectors = cached_metal_selectors();
    let pass_desc: *mut c_void = mtl_send_ptr0(pass_cls, sel.render_pass_desc as *mut c_void);
    if pass_desc.is_null() {
        return false;
    }
    let color_atts: *mut c_void = mtl_send_ptr0(pass_desc, sel.color_attachments as *mut c_void);
    let att0: *mut c_void = unsafe {
        let send_idx: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        send_idx(color_atts, sel.object_at_index as *mut c_void, 0)
    };
    if att0.is_null() {
        return false;
    }
    mtl_send_void_ptr1(att0, sel.set_texture as *mut c_void, dst_tex);
    mtl_send_void_usize(
        att0,
        sel.set_load_action as *mut c_void,
        MTL_LOAD_ACTION_CLEAR,
    );
    unsafe {
        let send_clear: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlClearColor) =
            transmute(objc_msgSend as *const c_void);
        send_clear(
            att0,
            sel.set_clear_color as *mut c_void,
            MtlClearColor {
                red: 0.0,
                green: 0.0,
                blue: 0.0,
                alpha: 1.0,
            },
        );
    }
    mtl_send_void_usize(
        att0,
        sel.set_store_action as *mut c_void,
        MTL_STORE_ACTION_STORE,
    );
    let encoder: *mut c_void = mtl_send_ptr1(cmd_buf, sel.render_encoder as *mut c_void, pass_desc);
    if encoder.is_null() {
        return false;
    }
    mtl_send_void_ptr1(encoder, sel.set_pipeline_state as *mut c_void, pso);
    unsafe {
        let send_fbytes: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const c_void,
            usize,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        let send_ftex: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, usize) =
            transmute(objc_msgSend as *const c_void);
        let send_draw: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
            usize,
            usize,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        send_fbytes(
            encoder,
            sel.set_fragment_bytes as *mut c_void,
            (uniform as *const GpuBlurUniforms).cast::<c_void>(),
            size_of::<GpuBlurUniforms>(),
            0,
        );
        send_ftex(encoder, sel.set_fragment_texture as *mut c_void, src_tex, 0);
        send_draw(
            encoder,
            sel.draw_primitives_instanced as *mut c_void,
            MTL_PRIMITIVE_TYPE_TRIANGLE,
            0,
            3,
            1,
            0,
        );
    }
    mtl_send_void0(encoder, sel.end_encoding as *mut c_void);
    true
}

/// Encodes an inline offscreen hardware GPU `DirectGpuScenePass` (`OceanFluid`, `World3d`, or `PbrScene`) before UI compositing.
///
/// # Arguments
///
/// - `[*mut c_void; 3]` - Active Metal handles `[cmd_buf, pass_cls, device]`.
/// - `[*mut c_void; 7]` - Pipeline handles `[ocean_pso, boat_pso, sky_pso, mesh_pso, depth_stencil, alpha_mesh_pso, ocean_sky_bake_pso]`.
/// - `(&mut [usize; 5], &mut [(u32, u32); 2], usize)` - Offscreen color/depth/wake/MSAA textures, `(resolved_dims, msaa_dims)`, and sample count.
/// - `(&mut usize, &mut f32, &mut [f32; 3])` - Cached ocean sky-cloud LUT texture handle, last bake timestamp, and sun direction.
/// - `(&mut [usize; 6], &mut u64)` - Legacy `World3d`/boat vertex and instance buffers plus mesh revision.
/// - `(&mut MetalPbrSceneResources, usize, *mut c_void)` - Resident `PbrScene` pipelines/buffers/mip pool, ring slot index, and fallback 1x1 RGBA8 texture.
/// - `&DirectGpuScenePass` - Hardware scene pass payload to encode.
///
/// # Returns
///
/// - `Option<*mut c_void>` - Offscreen rendered color `MTLTexture` bound into UI compositor slot `3`, or `None` on setup failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_encode_gpu_scene_pass(
    mtl_handles: [*mut c_void; 3],
    pipelines: [*mut c_void; 7],
    textures: (&mut [usize; 5], &mut [(u32, u32); 2], usize),
    ocean_sky_cache: (&mut usize, &mut f32, &mut [f32; 3]),
    buffers: (&mut [usize; 6], &mut u64),
    pbr_ctx: (&mut MetalPbrSceneResources, usize, *mut c_void),
    scene_pass: &DirectGpuScenePass,
) -> Option<*mut c_void> {
    let [cmd_buf, pass_cls, device]: [*mut c_void; 3] = mtl_handles;
    let (tex_arr, dims_arr, scene_msaa_samples): (&mut [usize; 5], &mut [(u32, u32); 2], usize) =
        textures;
    let [
        color_tex_h,
        depth_tex_h,
        wake_tex_h,
        msaa_color_h,
        msaa_depth_h,
    ]: &mut [usize; 5] = tex_arr;
    let [tex_dims, msaa_dims]: &mut [(u32, u32); 2] = dims_arr;
    let (sky_tex_h, sky_last_time, sky_last_sun): (&mut usize, &mut f32, &mut [f32; 3]) =
        ocean_sky_cache;
    let (buf_arr, v3d_rev): (&mut [usize; 6], &mut u64) = buffers;
    let [v3d_buf_h, v3d_cap, i3d_buf_h, i3d_cap, boat_buf_h, boat_cap]: &mut [usize; 6] = buf_arr;
    let sel: &MetalSelectors = cached_metal_selectors();
    if let DirectGpuScenePass::OceanFluid(ocean) = scene_pass {
        let sky_pso: *mut c_void = pipelines[6];
        if !sky_pso.is_null() {
            let sun: [f32; 3] = ocean.get_sun_dir();
            let sun_delta: f32 = (sun[0] - sky_last_sun[0]).abs()
                + (sun[1] - sky_last_sun[1]).abs()
                + (sun[2] - sky_last_sun[2]).abs();
            let sim_time: f32 = ocean.get_sim_time();
            if *sky_tex_h == 0 || (sim_time - *sky_last_time).abs() >= 0.015 || sun_delta > 1.0e-3 {
                if *sky_tex_h == 0 {
                    let unified_mem: bool = cfg!(target_arch = "aarch64");
                    *sky_tex_h = metal_create_offscreen_render_texture(
                        device as usize,
                        MTL_OCEAN_SKY_LUT_W,
                        MTL_OCEAN_SKY_LUT_H,
                        unified_mem,
                    );
                }
                let sky_tex: *mut c_void = *sky_tex_h as *mut c_void;
                if !sky_tex.is_null() {
                    let sky_pass_desc: *mut c_void =
                        mtl_send_ptr0(pass_cls, sel.render_pass_desc as *mut c_void);
                    if !sky_pass_desc.is_null() {
                        let sky_atts: *mut c_void =
                            mtl_send_ptr0(sky_pass_desc, sel.color_attachments as *mut c_void);
                        let sky_att0: *mut c_void = unsafe {
                            let send_idx: unsafe extern "C" fn(
                                *mut c_void,
                                *mut c_void,
                                usize,
                            )
                                -> *mut c_void = transmute(objc_msgSend as *const c_void);
                            send_idx(sky_atts, sel.object_at_index as *mut c_void, 0)
                        };
                        if !sky_att0.is_null() {
                            mtl_send_void_ptr1(sky_att0, sel.set_texture as *mut c_void, sky_tex);
                            mtl_send_void_usize(
                                sky_att0,
                                sel.set_load_action as *mut c_void,
                                MTL_LOAD_ACTION_DONT_CARE,
                            );
                            mtl_send_void_usize(
                                sky_att0,
                                sel.set_store_action as *mut c_void,
                                MTL_STORE_ACTION_STORE,
                            );
                            let sky_enc: *mut c_void = mtl_send_ptr1(
                                cmd_buf,
                                sel.render_encoder as *mut c_void,
                                sky_pass_desc,
                            );
                            if !sky_enc.is_null() {
                                let sky_vp: MtlViewport = MtlViewport {
                                    origin_x: 0.0,
                                    origin_y: 0.0,
                                    width: f64::from(MTL_OCEAN_SKY_LUT_W),
                                    height: f64::from(MTL_OCEAN_SKY_LUT_H),
                                    znear: 0.0,
                                    zfar: 1.0,
                                };
                                let sky_uniform: [f32; 16] = [
                                    sim_time,
                                    ocean.get_agitation(),
                                    ocean.get_horizon_v(),
                                    ocean.get_aspect(),
                                    ocean.get_roll_cos(),
                                    ocean.get_roll_sin(),
                                    0.0,
                                    0.0,
                                    sun[0],
                                    sun[1],
                                    sun[2],
                                    0.0,
                                    MTL_OCEAN_SKY_LUT_W as f32,
                                    MTL_OCEAN_SKY_LUT_H as f32,
                                    1.0 / (MTL_OCEAN_SKY_LUT_W as f32),
                                    1.0 / (MTL_OCEAN_SKY_LUT_H as f32),
                                ];
                                mtl_send_void_ptr1(
                                    sky_enc,
                                    sel.set_pipeline_state as *mut c_void,
                                    sky_pso,
                                );
                                unsafe {
                                    let send_vp: unsafe extern "C" fn(
                                        *mut c_void,
                                        *mut c_void,
                                        MtlViewport,
                                    ) = transmute(objc_msgSend as *const c_void);
                                    let send_fbytes: unsafe extern "C" fn(
                                        *mut c_void,
                                        *mut c_void,
                                        *const c_void,
                                        usize,
                                        usize,
                                    ) = transmute(objc_msgSend as *const c_void);
                                    let send_draw: unsafe extern "C" fn(
                                        *mut c_void,
                                        *mut c_void,
                                        usize,
                                        usize,
                                        usize,
                                        usize,
                                        usize,
                                    ) = transmute(objc_msgSend as *const c_void);
                                    send_vp(sky_enc, sel.set_viewport as *mut c_void, sky_vp);
                                    send_fbytes(
                                        sky_enc,
                                        sel.set_fragment_bytes as *mut c_void,
                                        sky_uniform.as_ptr().cast::<c_void>(),
                                        size_of::<[f32; 16]>(),
                                        0,
                                    );
                                    send_draw(
                                        sky_enc,
                                        sel.draw_primitives_instanced as *mut c_void,
                                        MTL_PRIMITIVE_TYPE_TRIANGLE,
                                        0,
                                        3,
                                        1,
                                        0,
                                    );
                                }
                                mtl_send_void0(sky_enc, sel.end_encoding as *mut c_void);
                                *sky_last_time = sim_time;
                                *sky_last_sun = sun;
                            }
                        }
                    }
                }
            }
        }
    }
    let (req_w, req_h, needs_depth): (u32, u32, bool) = match scene_pass {
        DirectGpuScenePass::OceanFluid(ocean) => (
            ocean.get_target_width().clamp(64, 16384),
            ocean.get_target_height().clamp(64, 16384),
            true,
        ),
        DirectGpuScenePass::World3d(world) => (
            world.get_target_width().clamp(64, 16384),
            world.get_target_height().clamp(64, 16384),
            true,
        ),
        DirectGpuScenePass::PbrScene(pbr) => (
            pbr.get_target_width().clamp(64, 16384),
            pbr.get_target_height().clamp(64, 16384),
            true,
        ),
    };
    let want_msaa: bool = matches!(
        scene_pass,
        DirectGpuScenePass::World3d(_) | DirectGpuScenePass::PbrScene(_)
    ) && scene_msaa_samples > 1;
    if *color_tex_h == 0
        || *tex_dims != (req_w, req_h)
        || (needs_depth && !want_msaa && *depth_tex_h == 0)
    {
        release_native_gpu_object(*color_tex_h);
        release_native_gpu_object(*depth_tex_h);
        let unified_mem: bool = cfg!(target_arch = "aarch64");
        *color_tex_h =
            metal_create_offscreen_render_texture(device as usize, req_w, req_h, unified_mem);
        *depth_tex_h = if needs_depth && !want_msaa {
            metal_create_depth_texture(device, req_w, req_h)
        } else {
            0
        };
        *tex_dims = (req_w, req_h);
    }
    if want_msaa && (*msaa_color_h == 0 || *msaa_depth_h == 0 || *msaa_dims != (req_w, req_h)) {
        release_native_gpu_object(*msaa_color_h);
        release_native_gpu_object(*msaa_depth_h);
        *msaa_color_h = metal_create_msaa_render_texture(
            device,
            req_w,
            req_h,
            MTL_PIXEL_FORMAT_BGRA8_UNORM,
            scene_msaa_samples,
        );
        *msaa_depth_h = metal_create_msaa_render_texture(
            device,
            req_w,
            req_h,
            MTL_PIXEL_FORMAT_DEPTH32_FLOAT,
            scene_msaa_samples,
        );
        *msaa_dims = (req_w, req_h);
    }
    let color_tex: *mut c_void = *color_tex_h as *mut c_void;
    let use_msaa: bool = want_msaa && *msaa_color_h != 0 && *msaa_depth_h != 0;
    if color_tex.is_null() || (needs_depth && !use_msaa && *depth_tex_h == 0) {
        return None;
    }
    let pass_desc: *mut c_void = mtl_send_ptr0(pass_cls, sel.render_pass_desc as *mut c_void);
    if pass_desc.is_null() {
        return None;
    }
    let color_atts: *mut c_void = mtl_send_ptr0(pass_desc, sel.color_attachments as *mut c_void);
    let att0: *mut c_void = unsafe {
        let send_idx: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        send_idx(color_atts, sel.object_at_index as *mut c_void, 0)
    };
    if att0.is_null() {
        return None;
    }
    if use_msaa {
        mtl_send_void_ptr1(
            att0,
            sel.set_texture as *mut c_void,
            *msaa_color_h as *mut c_void,
        );
        mtl_send_void_ptr1(att0, sel.set_resolve_texture as *mut c_void, color_tex);
    } else {
        mtl_send_void_ptr1(att0, sel.set_texture as *mut c_void, color_tex);
    }
    let color_load_action: usize = if matches!(scene_pass, DirectGpuScenePass::OceanFluid(_)) {
        MTL_LOAD_ACTION_DONT_CARE
    } else {
        MTL_LOAD_ACTION_CLEAR
    };
    mtl_send_void_usize(att0, sel.set_load_action as *mut c_void, color_load_action);
    unsafe {
        let send_clear: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlClearColor) =
            transmute(objc_msgSend as *const c_void);
        send_clear(
            att0,
            sel.set_clear_color as *mut c_void,
            MtlClearColor {
                red: 0.0,
                green: 0.0,
                blue: 0.0,
                alpha: 1.0,
            },
        );
    }
    let color_store_action: usize = if use_msaa {
        MTL_STORE_ACTION_MULTISAMPLE_RESOLVE
    } else {
        MTL_STORE_ACTION_STORE
    };
    mtl_send_void_usize(
        att0,
        sel.set_store_action as *mut c_void,
        color_store_action,
    );
    if needs_depth {
        let depth_tex: *mut c_void = if use_msaa {
            *msaa_depth_h as *mut c_void
        } else {
            *depth_tex_h as *mut c_void
        };
        if depth_tex.is_null() {
            return None;
        }
        let depth_att: *mut c_void = mtl_send_ptr0(pass_desc, sel.depth_attachment as *mut c_void);
        if depth_att.is_null() {
            return None;
        }
        mtl_send_void_ptr1(depth_att, sel.set_texture as *mut c_void, depth_tex);
        mtl_send_void_usize(
            depth_att,
            sel.set_load_action as *mut c_void,
            MTL_LOAD_ACTION_CLEAR,
        );
        mtl_send_void_usize(
            depth_att,
            sel.set_store_action as *mut c_void,
            MTL_STORE_ACTION_DONT_CARE,
        );
        unsafe {
            let send_clear_d: unsafe extern "C" fn(*mut c_void, *mut c_void, f64) =
                transmute(objc_msgSend as *const c_void);
            send_clear_d(depth_att, sel.set_clear_depth as *mut c_void, 1.0);
        }
    }
    let encoder: *mut c_void = mtl_send_ptr1(cmd_buf, sel.render_encoder as *mut c_void, pass_desc);
    if encoder.is_null() {
        return None;
    }
    let viewport: MtlViewport = MtlViewport {
        origin_x: 0.0,
        origin_y: 0.0,
        width: f64::from(req_w),
        height: f64::from(req_h),
        znear: 0.0,
        zfar: 1.0,
    };
    unsafe {
        let send_vp: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlViewport) =
            transmute(objc_msgSend as *const c_void);
        send_vp(encoder, sel.set_viewport as *mut c_void, viewport);
    }
    if matches!(
        scene_pass,
        DirectGpuScenePass::World3d(_) | DirectGpuScenePass::PbrScene(_)
    ) {
        mtl_send_void_usize(
            encoder,
            sel.set_front_facing_winding as *mut c_void,
            MTL_WINDING_COUNTER_CLOCKWISE,
        );
    }
    match scene_pass {
        DirectGpuScenePass::OceanFluid(ocean) => {
            let ocean_pso: *mut c_void = pipelines[0];
            let boat_pso: *mut c_void = pipelines[1];
            if !ocean_pso.is_null() {
                let wake_w: u32 = ocean.get_wake_width().max(1);
                let wake_h: u32 = ocean.get_wake_height().max(1);
                if (*wake_tex_h == 0 || ocean.get_has_active_wake())
                    && ocean.get_wake_rgba8().len() >= (wake_w as usize) * (wake_h as usize) * 4
                {
                    let _: bool = metal_upload_texture_dirty_rect(
                        device as usize,
                        wake_tex_h,
                        GpuAtlasPixelFormat::Rgba8Unorm,
                        (wake_w, wake_h),
                        (0, 0, wake_w, wake_h),
                        ocean.get_wake_rgba8().as_slice(),
                        (wake_w as usize) * 4,
                    );
                }
                let sun: [f32; 3] = ocean.get_sun_dir();
                let boat_uv: [f32; 2] = ocean.get_boat_uv();
                let wf: f32 = req_w as f32;
                let hf: f32 = req_h as f32;
                let ocean_uniform: [f32; 16] = [
                    ocean.get_sim_time(),
                    ocean.get_agitation(),
                    ocean.get_horizon_v(),
                    ocean.get_aspect(),
                    ocean.get_roll_cos(),
                    ocean.get_roll_sin(),
                    boat_uv[0],
                    boat_uv[1],
                    sun[0],
                    sun[1],
                    sun[2],
                    if ocean.get_has_active_wake() && *wake_tex_h != 0 {
                        1.0
                    } else {
                        0.0
                    },
                    wf,
                    hf,
                    1.0 / wf.max(1.0),
                    1.0 / hf.max(1.0),
                ];
                mtl_send_void_ptr1(encoder, sel.set_pipeline_state as *mut c_void, ocean_pso);
                unsafe {
                    let send_fbytes: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *const c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_ftex: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_draw: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        usize,
                        usize,
                        usize,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    send_fbytes(
                        encoder,
                        sel.set_fragment_bytes as *mut c_void,
                        ocean_uniform.as_ptr().cast::<c_void>(),
                        size_of::<[f32; 16]>(),
                        0,
                    );
                    if *wake_tex_h != 0 {
                        send_ftex(
                            encoder,
                            sel.set_fragment_texture as *mut c_void,
                            *wake_tex_h as *mut c_void,
                            0,
                        );
                    }
                    let sky_bind: *mut c_void = if *sky_tex_h != 0 {
                        *sky_tex_h as *mut c_void
                    } else {
                        pbr_ctx.2
                    };
                    if !sky_bind.is_null() {
                        send_ftex(
                            encoder,
                            sel.set_fragment_texture as *mut c_void,
                            sky_bind,
                            1,
                        );
                    }
                    send_draw(
                        encoder,
                        sel.draw_primitives_instanced as *mut c_void,
                        MTL_PRIMITIVE_TYPE_TRIANGLE,
                        0,
                        3,
                        1,
                        0,
                    );
                }
            }
            let boat_verts: &[GpuOceanBoatVertex] = ocean.get_boat_vertices().as_slice();
            let depth_state: *mut c_void = pipelines[4];
            if !boat_pso.is_null() && !boat_verts.is_empty() {
                let boat_bytes: &[u8] = unsafe {
                    from_raw_parts(boat_verts.as_ptr().cast::<u8>(), size_of_val(boat_verts))
                };
                let boat_buf: *mut c_void =
                    metal_ensure_and_upload_shared_buffer(device, boat_buf_h, boat_cap, boat_bytes);
                if !boat_buf.is_null() {
                    mtl_send_void_ptr1(encoder, sel.set_pipeline_state as *mut c_void, boat_pso);
                    if !depth_state.is_null() {
                        mtl_send_void_ptr1(
                            encoder,
                            sel.set_depth_stencil_state as *mut c_void,
                            depth_state,
                        );
                    }
                    unsafe {
                        let send_vbuf: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_draw: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            usize,
                            usize,
                            usize,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        send_vbuf(
                            encoder,
                            sel.set_vertex_buffer as *mut c_void,
                            boat_buf,
                            0,
                            0,
                        );
                        send_draw(
                            encoder,
                            sel.draw_primitives_instanced as *mut c_void,
                            MTL_PRIMITIVE_TYPE_TRIANGLE,
                            0,
                            boat_verts.len(),
                            1,
                            0,
                        );
                    }
                }
            }
        }
        DirectGpuScenePass::World3d(world) => {
            let sky_pso: *mut c_void = pipelines[2];
            let mesh_pso: *mut c_void = pipelines[3];
            let depth_state: *mut c_void = pipelines[4];
            let depth_ro_state: *mut c_void = pbr_ctx.0.pipelines[4] as *mut c_void;
            let mut uniform: [f32; 36] = [0.0; 36];
            uniform[0..16].copy_from_slice(&world.get_view_proj());
            uniform[16..20].copy_from_slice(&world.get_camera_pos());
            uniform[20..24].copy_from_slice(&world.get_sun_dir_fog());
            uniform[24..28].copy_from_slice(&world.get_sun_color_ambient());
            uniform[28..32].copy_from_slice(&world.get_sky_horizon_tod());
            uniform[32..36].copy_from_slice(&world.get_sky_zenith_aspect());
            let mesh_verts: &[GpuWorld3dVertex] = world.get_mesh_buffer().get_vertices().as_slice();
            let mesh_insts: &[GpuWorld3dInstance] = world.get_instances().as_slice();
            let mut bound_vbuf: *mut c_void = null_mut();
            let mut bound_ibuf: *mut c_void = null_mut();
            if !mesh_pso.is_null() && !mesh_verts.is_empty() && !mesh_insts.is_empty() {
                let mesh_rev: u64 = world.get_mesh_buffer().get_revision();
                let vbuf: *mut c_void = if *v3d_buf_h == 0 || *v3d_rev != mesh_rev {
                    let vert_bytes: &[u8] = unsafe {
                        from_raw_parts(mesh_verts.as_ptr().cast::<u8>(), size_of_val(mesh_verts))
                    };
                    let uploaded: *mut c_void = metal_ensure_and_upload_shared_buffer(
                        device, v3d_buf_h, v3d_cap, vert_bytes,
                    );
                    if !uploaded.is_null() {
                        *v3d_rev = mesh_rev;
                    }
                    uploaded
                } else {
                    *v3d_buf_h as *mut c_void
                };
                let inst_bytes: &[u8] = unsafe {
                    from_raw_parts(mesh_insts.as_ptr().cast::<u8>(), size_of_val(mesh_insts))
                };
                let ibuf: *mut c_void =
                    metal_ensure_and_upload_shared_buffer(device, i3d_buf_h, i3d_cap, inst_bytes);
                if !vbuf.is_null() && !ibuf.is_null() {
                    bound_vbuf = vbuf;
                    bound_ibuf = ibuf;
                    mtl_send_void_ptr1(encoder, sel.set_pipeline_state as *mut c_void, mesh_pso);
                    if !depth_state.is_null() {
                        mtl_send_void_ptr1(
                            encoder,
                            sel.set_depth_stencil_state as *mut c_void,
                            depth_state,
                        );
                    }
                    unsafe {
                        let send_vbytes: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *const c_void,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_fbytes: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *const c_void,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_vbuf: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_draw: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            usize,
                            usize,
                            usize,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        send_vbytes(
                            encoder,
                            sel.set_vertex_bytes as *mut c_void,
                            uniform.as_ptr().cast::<c_void>(),
                            size_of::<[f32; 36]>(),
                            0,
                        );
                        send_fbytes(
                            encoder,
                            sel.set_fragment_bytes as *mut c_void,
                            uniform.as_ptr().cast::<c_void>(),
                            size_of::<[f32; 36]>(),
                            0,
                        );
                        send_vbuf(encoder, sel.set_vertex_buffer as *mut c_void, vbuf, 0, 1);
                        send_vbuf(encoder, sel.set_vertex_buffer as *mut c_void, ibuf, 0, 2);
                        for batch in world.get_draw_batches().iter() {
                            if batch.get_vertex_count() == 0 || batch.get_instance_count() == 0 {
                                continue;
                            }
                            send_draw(
                                encoder,
                                sel.draw_primitives_instanced as *mut c_void,
                                MTL_PRIMITIVE_TYPE_TRIANGLE,
                                batch.get_vertex_start() as usize,
                                batch.get_vertex_count() as usize,
                                batch.get_instance_count() as usize,
                                batch.get_instance_start() as usize,
                            );
                        }
                    }
                }
            }
            if !sky_pso.is_null() {
                mtl_send_void_ptr1(encoder, sel.set_pipeline_state as *mut c_void, sky_pso);
                if !depth_ro_state.is_null() {
                    mtl_send_void_ptr1(
                        encoder,
                        sel.set_depth_stencil_state as *mut c_void,
                        depth_ro_state,
                    );
                }
                unsafe {
                    let send_fbytes: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *const c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_draw: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        usize,
                        usize,
                        usize,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    send_fbytes(
                        encoder,
                        sel.set_fragment_bytes as *mut c_void,
                        uniform.as_ptr().cast::<c_void>(),
                        size_of::<[f32; 36]>(),
                        0,
                    );
                    send_draw(
                        encoder,
                        sel.draw_primitives_instanced as *mut c_void,
                        MTL_PRIMITIVE_TYPE_TRIANGLE,
                        0,
                        3,
                        1,
                        0,
                    );
                }
            }
            let alpha_batches: &[GpuWorld3dMeshRange] = world.get_alpha_draw_batches().as_slice();
            let mesh_alpha_pso: *mut c_void = pipelines[5];
            if !alpha_batches.is_empty()
                && !mesh_alpha_pso.is_null()
                && !bound_vbuf.is_null()
                && !bound_ibuf.is_null()
            {
                mtl_send_void_ptr1(
                    encoder,
                    sel.set_pipeline_state as *mut c_void,
                    mesh_alpha_pso,
                );
                if !depth_ro_state.is_null() {
                    mtl_send_void_ptr1(
                        encoder,
                        sel.set_depth_stencil_state as *mut c_void,
                        depth_ro_state,
                    );
                }
                unsafe {
                    let send_vbytes: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *const c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_fbytes: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *const c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_vbuf: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_draw: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        usize,
                        usize,
                        usize,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    send_vbytes(
                        encoder,
                        sel.set_vertex_bytes as *mut c_void,
                        uniform.as_ptr().cast::<c_void>(),
                        size_of::<[f32; 36]>(),
                        0,
                    );
                    send_fbytes(
                        encoder,
                        sel.set_fragment_bytes as *mut c_void,
                        uniform.as_ptr().cast::<c_void>(),
                        size_of::<[f32; 36]>(),
                        0,
                    );
                    send_vbuf(
                        encoder,
                        sel.set_vertex_buffer as *mut c_void,
                        bound_vbuf,
                        0,
                        1,
                    );
                    send_vbuf(
                        encoder,
                        sel.set_vertex_buffer as *mut c_void,
                        bound_ibuf,
                        0,
                        2,
                    );
                    for batch in alpha_batches.iter() {
                        if batch.get_vertex_count() == 0 || batch.get_instance_count() == 0 {
                            continue;
                        }
                        send_draw(
                            encoder,
                            sel.draw_primitives_instanced as *mut c_void,
                            MTL_PRIMITIVE_TYPE_TRIANGLE,
                            batch.get_vertex_start() as usize,
                            batch.get_vertex_count() as usize,
                            batch.get_instance_count() as usize,
                            batch.get_instance_start() as usize,
                        );
                    }
                }
            }
        }
        DirectGpuScenePass::PbrScene(pbr) => {
            let (pbr_res, ring_slot, fallback_tex): (
                &mut MetalPbrSceneResources,
                usize,
                *mut c_void,
            ) = pbr_ctx;
            let ring_idx: usize = ring_slot % GPU_DRIVER_RING_SLOTS;
            metal_apply_pbr_mip_uploads(device, pbr_res, pbr.get_texture_uploads().as_slice());
            let sky_pso: *mut c_void = pbr_res.pipelines[0] as *mut c_void;
            let opaque_pso: *mut c_void = pbr_res.pipelines[1] as *mut c_void;
            let skinned_pso: *mut c_void = pbr_res.pipelines[2] as *mut c_void;
            let alpha_pso: *mut c_void = pbr_res.pipelines[3] as *mut c_void;
            let depth_write_state: *mut c_void = pipelines[4];
            let depth_ro_state: *mut c_void = pbr_res.pipelines[4] as *mut c_void;
            let base_uniform: PbrSceneUniformBlock =
                build_pbr_scene_uniform_block(pbr, 0, 0, [0, 0, 0, 0]);
            if !sky_pso.is_null() {
                mtl_send_void_ptr1(encoder, sel.set_pipeline_state as *mut c_void, sky_pso);
                if !depth_ro_state.is_null() {
                    mtl_send_void_ptr1(
                        encoder,
                        sel.set_depth_stencil_state as *mut c_void,
                        depth_ro_state,
                    );
                }
                unsafe {
                    let send_fbytes: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *const c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_draw: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        usize,
                        usize,
                        usize,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    send_fbytes(
                        encoder,
                        sel.set_fragment_bytes as *mut c_void,
                        (&base_uniform as *const PbrSceneUniformBlock).cast::<c_void>(),
                        size_of::<PbrSceneUniformBlock>(),
                        0,
                    );
                    send_draw(
                        encoder,
                        sel.draw_primitives_instanced as *mut c_void,
                        MTL_PRIMITIVE_TYPE_TRIANGLE,
                        0,
                        3,
                        1,
                        0,
                    );
                }
            }
            let mesh_buf: &GpuPbrMeshBuffer = pbr.get_mesh_buffer();
            let q_verts: &[QuantizedVertex3D] = mesh_buf.get_vertices().as_slice();
            let q_indices: &[u32] = mesh_buf.get_indices().as_slice();
            let insts: &[GpuPbrInstance3D] = pbr.get_instances().as_slice();
            let batches: &[GpuPbrDrawBatch] = pbr.get_draw_batches().as_slice();
            if !opaque_pso.is_null()
                && !q_verts.is_empty()
                && !q_indices.is_empty()
                && !insts.is_empty()
                && !batches.is_empty()
            {
                let rev: u64 = mesh_buf.get_revision();
                if pbr_res.vert_buf == 0 || pbr_res.idx_buf == 0 || pbr_res.mesh_rev != rev {
                    let vbytes: &[u8] = unsafe {
                        from_raw_parts(q_verts.as_ptr().cast::<u8>(), size_of_val(q_verts))
                    };
                    let ibytes: &[u8] = unsafe {
                        from_raw_parts(q_indices.as_ptr().cast::<u8>(), size_of_val(q_indices))
                    };
                    let vb_ptr: *mut c_void = metal_ensure_and_upload_shared_buffer(
                        device,
                        &mut pbr_res.vert_buf,
                        &mut pbr_res.vert_cap,
                        vbytes,
                    );
                    let ib_ptr: *mut c_void = metal_ensure_and_upload_shared_buffer(
                        device,
                        &mut pbr_res.idx_buf,
                        &mut pbr_res.idx_cap,
                        ibytes,
                    );
                    let skin_slice: &[QuantizedSkinVertex3D] =
                        mesh_buf.get_skin_vertices().as_slice();
                    if !skin_slice.is_empty() {
                        let sbytes: &[u8] = unsafe {
                            from_raw_parts(
                                skin_slice.as_ptr().cast::<u8>(),
                                size_of_val(skin_slice),
                            )
                        };
                        let _: *mut c_void = metal_ensure_and_upload_shared_buffer(
                            device,
                            &mut pbr_res.skin_buf,
                            &mut pbr_res.skin_cap,
                            sbytes,
                        );
                    }
                    let morph_slice: &[[f32; 4]] = mesh_buf.get_morph_deltas().as_slice();
                    if !morph_slice.is_empty() {
                        let mbytes: &[u8] = unsafe {
                            from_raw_parts(
                                morph_slice.as_ptr().cast::<u8>(),
                                size_of_val(morph_slice),
                            )
                        };
                        let _: *mut c_void = metal_ensure_and_upload_shared_buffer(
                            device,
                            &mut pbr_res.morph_delta_buf,
                            &mut pbr_res.morph_delta_cap,
                            mbytes,
                        );
                    }
                    if !vb_ptr.is_null() && !ib_ptr.is_null() {
                        pbr_res.mesh_rev = rev;
                    }
                }
                let inst_bytes: &[u8] =
                    unsafe { from_raw_parts(insts.as_ptr().cast::<u8>(), size_of_val(insts)) };
                let inst_ptr: *mut c_void = metal_ensure_and_upload_shared_buffer(
                    device,
                    &mut pbr_res.inst_bufs[ring_idx],
                    &mut pbr_res.inst_caps[ring_idx],
                    inst_bytes,
                );
                let default_mat: [GpuMaterialData3D; 1] = [GpuMaterialData3D::default()];
                let mats_slice: &[GpuMaterialData3D] = if pbr.get_materials().is_empty() {
                    &default_mat
                } else {
                    pbr.get_materials().as_slice()
                };
                let mat_bytes: &[u8] = unsafe {
                    from_raw_parts(mats_slice.as_ptr().cast::<u8>(), size_of_val(mats_slice))
                };
                let mat_ptr: *mut c_void = metal_ensure_and_upload_shared_buffer(
                    device,
                    &mut pbr_res.mat_bufs[ring_idx],
                    &mut pbr_res.mat_caps[ring_idx],
                    mat_bytes,
                );
                let default_bone: [[f32; 16]; 1] = [Mat4::identity().get_elements()];
                let bones_slice: &[[f32; 16]] = if pbr.get_bone_matrices().is_empty() {
                    &default_bone
                } else {
                    pbr.get_bone_matrices().as_slice()
                };
                let bone_bytes: &[u8] = unsafe {
                    from_raw_parts(bones_slice.as_ptr().cast::<u8>(), size_of_val(bones_slice))
                };
                let bone_ptr: *mut c_void = metal_ensure_and_upload_shared_buffer(
                    device,
                    &mut pbr_res.bone_bufs[ring_idx],
                    &mut pbr_res.bone_caps[ring_idx],
                    bone_bytes,
                );
                let default_mw: [f32; 4] = [0.0; 4];
                let mw_slice: &[f32] = if pbr.get_morph_weights().is_empty() {
                    &default_mw
                } else {
                    pbr.get_morph_weights().as_slice()
                };
                let mw_bytes: &[u8] = unsafe {
                    from_raw_parts(mw_slice.as_ptr().cast::<u8>(), size_of_val(mw_slice))
                };
                let mw_ptr: *mut c_void = metal_ensure_and_upload_shared_buffer(
                    device,
                    &mut pbr_res.morph_w_bufs[ring_idx],
                    &mut pbr_res.morph_w_caps[ring_idx],
                    mw_bytes,
                );
                let default_light: [GpuPackedLocalLight; 1] = [GpuPackedLocalLight::default()];
                let lights_slice: &[GpuPackedLocalLight] = if pbr.get_local_lights().is_empty() {
                    &default_light
                } else {
                    pbr.get_local_lights().as_slice()
                };
                let light_bytes: &[u8] = unsafe {
                    from_raw_parts(
                        lights_slice.as_ptr().cast::<u8>(),
                        size_of_val(lights_slice),
                    )
                };
                let light_ptr: *mut c_void = metal_ensure_and_upload_shared_buffer(
                    device,
                    &mut pbr_res.light_bufs[ring_idx],
                    &mut pbr_res.light_caps[ring_idx],
                    light_bytes,
                );
                let vbuf: *mut c_void = pbr_res.vert_buf as *mut c_void;
                let ibuf: *mut c_void = pbr_res.idx_buf as *mut c_void;
                let sbuf: *mut c_void = if pbr_res.skin_buf != 0 {
                    pbr_res.skin_buf as *mut c_void
                } else {
                    inst_ptr
                };
                let mdbuf: *mut c_void = if pbr_res.morph_delta_buf != 0 {
                    pbr_res.morph_delta_buf as *mut c_void
                } else {
                    bone_ptr
                };
                if !vbuf.is_null()
                    && !ibuf.is_null()
                    && !inst_ptr.is_null()
                    && !mat_ptr.is_null()
                    && !bone_ptr.is_null()
                    && !mw_ptr.is_null()
                    && !light_ptr.is_null()
                {
                    let morph_stride: u32 = if !mesh_buf.get_morph_deltas().is_empty() {
                        q_verts.len() as u32
                    } else {
                        0
                    };
                    let mut bound_pso: *mut c_void = null_mut();
                    let mut bound_depth: *mut c_void = null_mut();
                    unsafe {
                        let send_vbytes: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *const c_void,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_fbytes: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *const c_void,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_vbuf: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_fbuf: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                            usize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_ftex: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            *mut c_void,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        let send_draw_idx: unsafe extern "C" fn(
                            *mut c_void,
                            *mut c_void,
                            usize,
                            usize,
                            usize,
                            *mut c_void,
                            usize,
                            usize,
                            isize,
                            usize,
                        ) = transmute(objc_msgSend as *const c_void);
                        send_vbuf(encoder, sel.set_vertex_buffer as *mut c_void, vbuf, 0, 1);
                        send_vbuf(
                            encoder,
                            sel.set_vertex_buffer as *mut c_void,
                            inst_ptr,
                            0,
                            2,
                        );
                        send_vbuf(encoder, sel.set_vertex_buffer as *mut c_void, sbuf, 0, 3);
                        send_vbuf(
                            encoder,
                            sel.set_vertex_buffer as *mut c_void,
                            bone_ptr,
                            0,
                            4,
                        );
                        send_vbuf(encoder, sel.set_vertex_buffer as *mut c_void, mdbuf, 0, 5);
                        send_vbuf(encoder, sel.set_vertex_buffer as *mut c_void, mw_ptr, 0, 6);
                        send_fbuf(
                            encoder,
                            sel.set_fragment_buffer as *mut c_void,
                            mat_ptr,
                            0,
                            1,
                        );
                        send_fbuf(
                            encoder,
                            sel.set_fragment_buffer as *mut c_void,
                            light_ptr,
                            0,
                            2,
                        );
                        for batch in batches.iter() {
                            if batch.get_index_count() == 0 || batch.get_instance_count() == 0 {
                                continue;
                            }
                            let target_pso: *mut c_void = match batch.get_pso_variant() {
                                PBR_PSO_VARIANT_SKINNED if !skinned_pso.is_null() => skinned_pso,
                                PBR_PSO_VARIANT_ALPHA_BLEND if !alpha_pso.is_null() => alpha_pso,
                                _ => opaque_pso,
                            };
                            if target_pso != bound_pso {
                                mtl_send_void_ptr1(
                                    encoder,
                                    sel.set_pipeline_state as *mut c_void,
                                    target_pso,
                                );
                                bound_pso = target_pso;
                            }
                            let target_depth: *mut c_void = if batch.get_pso_variant()
                                == PBR_PSO_VARIANT_ALPHA_BLEND
                                && !depth_ro_state.is_null()
                            {
                                depth_ro_state
                            } else {
                                depth_write_state
                            };
                            if !target_depth.is_null() && target_depth != bound_depth {
                                mtl_send_void_ptr1(
                                    encoder,
                                    sel.set_depth_stencil_state as *mut c_void,
                                    target_depth,
                                );
                                bound_depth = target_depth;
                            }
                            let mat_idx: u32 = batch
                                .get_material_index()
                                .min(mats_slice.len().saturating_sub(1) as u32);
                            let Some(mat_ref) = mats_slice.get(mat_idx as usize) else {
                                continue;
                            };
                            let tex_slots: [u32; 5] = [
                                mat_ref.get_tex_indices_a()[0],
                                mat_ref.get_tex_indices_a()[1],
                                mat_ref.get_tex_indices_a()[2],
                                mat_ref.get_tex_indices_a()[3],
                                mat_ref.get_tex_indices_b()[0],
                            ];
                            let mut tex_mask: u32 = 0;
                            let mut mip_tier: u32 = 3;
                            for (unit, &slot_id) in tex_slots.iter().enumerate() {
                                let bound_tex: *mut c_void = if slot_id != GPU_MATERIAL_NO_TEXTURE
                                    && let Some(res_tex) = pbr_res.textures.get(&slot_id)
                                    && res_tex.tex_handle != 0
                                {
                                    tex_mask |= 1u32 << unit;
                                    if unit == 0 {
                                        mip_tier = if res_tex.min_lod_clamp == 0 {
                                            0
                                        } else if res_tex.min_lod_clamp <= 2 {
                                            1
                                        } else {
                                            2
                                        };
                                    }
                                    if res_tex.view_handle != 0 {
                                        res_tex.view_handle as *mut c_void
                                    } else {
                                        res_tex.tex_handle as *mut c_void
                                    }
                                } else {
                                    fallback_tex
                                };
                                send_ftex(
                                    encoder,
                                    sel.set_fragment_texture as *mut c_void,
                                    bound_tex,
                                    unit,
                                );
                            }
                            let lod_mip_mask: u32 = u32::from(batch.get_lod_level() & 3)
                                | ((mip_tier & 255) << 8)
                                | ((tex_mask & 31) << 16);
                            let uniform: PbrSceneUniformBlock = build_pbr_scene_uniform_block(
                                pbr,
                                lod_mip_mask,
                                mat_idx,
                                [
                                    batch.get_base_vertex(),
                                    batch.get_instance_start(),
                                    morph_stride,
                                    batch.get_index_start(),
                                ],
                            );
                            send_vbytes(
                                encoder,
                                sel.set_vertex_bytes as *mut c_void,
                                (&uniform as *const PbrSceneUniformBlock).cast::<c_void>(),
                                size_of::<PbrSceneUniformBlock>(),
                                0,
                            );
                            send_fbytes(
                                encoder,
                                sel.set_fragment_bytes as *mut c_void,
                                (&uniform as *const PbrSceneUniformBlock).cast::<c_void>(),
                                size_of::<PbrSceneUniformBlock>(),
                                0,
                            );
                            let idx_byte_offset: usize =
                                (batch.get_index_start() as usize).saturating_mul(size_of::<u32>());
                            send_draw_idx(
                                encoder,
                                sel.draw_indexed_instanced as *mut c_void,
                                MTL_PRIMITIVE_TYPE_TRIANGLE,
                                batch.get_index_count() as usize,
                                MTL_INDEX_TYPE_UINT32,
                                ibuf,
                                idx_byte_offset,
                                batch.get_instance_count() as usize,
                                batch.get_base_vertex() as isize,
                                batch.get_instance_start() as usize,
                            );
                        }
                    }
                }
            }
        }
    }
    mtl_send_void0(encoder, sel.end_encoding as *mut c_void);
    Some(color_tex)
}

/// Begins a Metal UI uber-shader `MTLRenderCommandEncoder` targeting `target_tex` with viewport, vertex buffer, and 4 texture slots bound.
///
/// # Arguments
///
/// - `*mut c_void` - Active `id<MTLCommandBuffer>`.
/// - `*mut c_void` - `MTLRenderPassDescriptor` class pointer.
/// - `*mut c_void` - Destination color attachment `id<MTLTexture>`.
/// - `(usize, MtlClearColor)` - Tuple of `(load_action, clear_color)`.
/// - `(usize, usize)` - Viewport dimensions `(draw_w, draw_h)`.
/// - `(*mut c_void, *mut c_void)` - Tuple of `(pipeline_state, vertex_instance_buffer)`.
/// - `[*mut c_void; 4]` - Fragment texture bindings `[glyph_r8, glyph_rgba8, image_atlas, external_or_blur]`.
///
/// # Returns
///
/// - `*mut c_void` - Active `id<MTLRenderCommandEncoder>` pointer, or null on failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_begin_ui_render_encoder(
    cmd_buf: *mut c_void,
    pass_cls: *mut c_void,
    target_tex: *mut c_void,
    load_spec: (usize, MtlClearColor),
    draw_dims: (usize, usize),
    pipe_buf: (*mut c_void, *mut c_void),
    textures: [*mut c_void; 4],
) -> *mut c_void {
    let sel: &MetalSelectors = cached_metal_selectors();
    let pass_desc: *mut c_void = mtl_send_ptr0(pass_cls, sel.render_pass_desc as *mut c_void);
    if pass_desc.is_null() {
        return null_mut();
    }
    let color_atts: *mut c_void = mtl_send_ptr0(pass_desc, sel.color_attachments as *mut c_void);
    let att0: *mut c_void = unsafe {
        let send_idx: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        send_idx(color_atts, sel.object_at_index as *mut c_void, 0)
    };
    if att0.is_null() {
        return null_mut();
    }
    mtl_send_void_ptr1(att0, sel.set_texture as *mut c_void, target_tex);
    mtl_send_void_usize(att0, sel.set_load_action as *mut c_void, load_spec.0);
    mtl_send_void_usize(
        att0,
        sel.set_store_action as *mut c_void,
        MTL_STORE_ACTION_STORE,
    );
    if load_spec.0 == MTL_LOAD_ACTION_CLEAR {
        unsafe {
            let send_clear: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlClearColor) =
                transmute(objc_msgSend as *const c_void);
            send_clear(att0, sel.set_clear_color as *mut c_void, load_spec.1);
        }
    }
    let encoder: *mut c_void = mtl_send_ptr1(cmd_buf, sel.render_encoder as *mut c_void, pass_desc);
    if encoder.is_null() {
        return null_mut();
    }
    mtl_send_void_ptr1(encoder, sel.set_pipeline_state as *mut c_void, pipe_buf.0);
    unsafe {
        let send_viewport: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlViewport) =
            transmute(objc_msgSend as *const c_void);
        send_viewport(
            encoder,
            sel.set_viewport as *mut c_void,
            MtlViewport {
                origin_x: 0.0,
                origin_y: 0.0,
                width: draw_dims.0 as f64,
                height: draw_dims.1 as f64,
                znear: 0.0,
                zfar: 1.0,
            },
        );
        if !pipe_buf.1.is_null() {
            let send_vbuf: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                usize,
                usize,
            ) = transmute(objc_msgSend as *const c_void);
            send_vbuf(
                encoder,
                sel.set_vertex_buffer as *mut c_void,
                pipe_buf.1,
                0,
                0,
            );
        }
        let send_ftex: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, usize) =
            transmute(objc_msgSend as *const c_void);
        for (slot_idx, tex_ptr) in textures.iter().enumerate() {
            if !tex_ptr.is_null() {
                send_ftex(
                    encoder,
                    sel.set_fragment_texture as *mut c_void,
                    *tex_ptr,
                    slot_idx,
                );
            }
        }
    }
    encoder
}

/// Encodes one instanced `GpuBatch` draw call onto an active Metal UI `MTLRenderCommandEncoder`.
///
/// # Arguments
///
/// - `*mut c_void` - Active `id<MTLRenderCommandEncoder>`.
/// - `(usize, usize)` - Active render target dimensions `(draw_w, draw_h)`.
/// - `&GpuBatch` - Source GPU draw batch.
/// - `usize` - Instance count inside the bound vertex buffer.
/// - `usize` - Starting base instance index inside the bound vertex buffer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_encode_ui_batch_draw(
    encoder: *mut c_void,
    draw_dims: (usize, usize),
    batch: &GpuBatch,
    count: usize,
    base_instance: usize,
) {
    let sel: &MetalSelectors = cached_metal_selectors();
    let (draw_w, draw_h): (usize, usize) = draw_dims;
    let uniform: GpuLayerUniform =
        GpuLayerUniform::new(draw_w as f32, draw_h as f32, batch.get_scroll_offset());
    let rect_bounds: Rect = batch.get_scissor();
    if rect_bounds.get_width() <= 0.0 || rect_bounds.get_height() <= 0.0 {
        return;
    }
    let sx0: usize = rect_bounds.get_x().max(0.0).floor() as usize;
    let sy0: usize = rect_bounds.get_y().max(0.0).floor() as usize;
    let sx1: usize = (rect_bounds.right().max(0.0).ceil() as usize).min(draw_w);
    let sy1: usize = (rect_bounds.bottom().max(0.0).ceil() as usize).min(draw_h);
    if sx0 >= sx1 || sy0 >= sy1 {
        return;
    }
    let sx: usize = sx0;
    let sy: usize = sy0;
    let sw: usize = sx1 - sx0;
    let sh: usize = sy1 - sy0;
    unsafe {
        let send_vbytes: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const c_void,
            usize,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        let send_scissor: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlScissorRect) =
            transmute(objc_msgSend as *const c_void);
        let send_draw: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
            usize,
            usize,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        send_vbytes(
            encoder,
            sel.set_vertex_bytes as *mut c_void,
            (&uniform as *const GpuLayerUniform).cast::<c_void>(),
            size_of::<GpuLayerUniform>(),
            1,
        );
        send_scissor(
            encoder,
            sel.set_scissor_rect as *mut c_void,
            MtlScissorRect {
                x: sx,
                y: sy,
                width: sw,
                height: sh,
            },
        );
        send_draw(
            encoder,
            sel.draw_primitives_instanced as *mut c_void,
            MTL_PRIMITIVE_TYPE_TRIANGLE,
            0,
            6,
            count,
            base_instance,
        );
    }
}

/// Uploads `GpuPrimitiveInstance` buffers to Metal GPU memory and commits a command buffer.
///
/// # Arguments
///
/// - `usize` - Retained `id<MTLDevice>` pointer.
/// - `usize` - Retained `id<MTLCommandQueue>` pointer.
/// - `&[GpuBatch]` - Ordered GPU batches to upload.
///
/// # Returns
///
/// - `usize` - Total instances uploaded into Metal buffers.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_submit_batches(device_handle: usize, queue_handle: usize, batches: &[GpuBatch]) -> usize {
    let total_instances: usize = batches
        .iter()
        .map(|blue_val: &GpuBatch| {
            blue_val
                .get_primitives()
                .len()
                .max(blue_val.get_instances().len())
        })
        .sum();
    if device_handle == 0 || queue_handle == 0 || total_instances == 0 {
        return total_instances;
    }
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let device: *mut c_void = device_handle as *mut c_void;
    let queue: *mut c_void = queue_handle as *mut c_void;
    let sel: &MetalSelectors = cached_metal_selectors();
    let sel_buf: *mut c_void = sel.new_buffer_with_bytes as *mut c_void;
    let sel_rel: *mut c_void = sel.release as *mut c_void;
    unsafe {
        let send_buf: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const c_void,
            usize,
            usize,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        for batch in batches.iter() {
            let prims: &[GpuPrimitiveInstance] = batch.get_primitives();
            if !prims.is_empty() {
                let byte_len: usize = size_of_val(prims);
                let mtl_buf: *mut c_void = send_buf(
                    device,
                    sel_buf,
                    prims.as_ptr().cast::<c_void>(),
                    byte_len,
                    0,
                );
                if !mtl_buf.is_null() {
                    mtl_send_void0(mtl_buf, sel_rel);
                }
            } else {
                let instances: &[GpuQuadInstance] = batch.get_instances();
                if instances.is_empty() {
                    continue;
                }
                let byte_len: usize = size_of_val(instances);
                let mtl_buf: *mut c_void = send_buf(
                    device,
                    sel_buf,
                    instances.as_ptr().cast::<c_void>(),
                    byte_len,
                    0,
                );
                if !mtl_buf.is_null() {
                    mtl_send_void0(mtl_buf, sel_rel);
                }
            }
        }
        let cmd_buf: *mut c_void = mtl_send_ptr0(queue, sel.command_buffer as *mut c_void);
        if !cmd_buf.is_null() {
            mtl_send_void0(cmd_buf, sel.commit as *mut c_void);
        }
        objc_autoreleasePoolPop(pool);
    }
    total_instances
}

/// Releases retained Apple Metal Objective-C objects cleanly on drop.
///
/// # Arguments
///
/// - `usize` - `id<MTLDevice>` pointer.
/// - `usize` - `id<MTLCommandQueue>` pointer.
/// - `usize` - `id<MTLLibrary>` pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_release_handles(device_handle: usize, queue_handle: usize, library_handle: usize) {
    let sel_rel: *mut c_void = cached_metal_selectors().release as *mut c_void;
    if library_handle != 0 {
        mtl_send_void0(library_handle as *mut c_void, sel_rel);
    }
    if queue_handle != 0 {
        mtl_send_void0(queue_handle as *mut c_void, sel_rel);
    }
    if device_handle != 0 {
        mtl_send_void0(device_handle as *mut c_void, sel_rel);
    }
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Dynamically loads a Windows DLL by ANSI path.
    ///
    /// # Arguments
    ///
    /// - `*const u8` - Null-terminated ANSI DLL path.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Loaded `HMODULE` handle or null.
    fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
    /// Looks up an exported procedure address from a loaded Windows DLL.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Loaded `HMODULE` handle.
    /// - `*const u8` - Null-terminated ASCII export name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Exported function address or null.
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
}

/// Probes Windows Direct3D 12 and `d3dcompiler_47.dll` once per process (caching handles in `OnceLock`).
///
/// # Arguments
///
/// - `GraphicsBackend` - Requested graphics backend.
///
/// # Returns
///
/// - `(GpuAdapterInfo, usize, usize, usize)` - Probed Direct3D 12 availability metadata.
#[cfg(target_os = "windows")]
fn probe_windows_d3d12(backend: GraphicsBackend) -> (GpuAdapterInfo, usize, usize, usize) {
    let cached: &WindowsD3d12ProbeCache = WINDOWS_D3D12_CACHE.get_or_init(|| unsafe {
        let d3d12_mod: *mut c_void = LoadLibraryA(DLL_D3D12.as_ptr());
        let has_d3d12: bool = if !d3d12_mod.is_null() {
            !GetProcAddress(d3d12_mod, SYM_D3D12_CREATE_DEVICE.as_ptr()).is_null()
        } else {
            false
        };
        let compiler_mod: *mut c_void = LoadLibraryA(DLL_D3DCOMPILER.as_ptr());
        let has_compiler: bool = if !compiler_mod.is_null() {
            !GetProcAddress(compiler_mod, SYM_D3D_COMPILE.as_ptr()).is_null()
        } else {
            false
        };
        WindowsD3d12ProbeCache {
            has_d3d12,
            has_compiler,
        }
    });
    let has_runtime: bool = cached.has_d3d12 && cached.has_compiler;
    let label: &str = if cached.has_d3d12 {
        GPU_DEVICE_D3D12
    } else {
        GPU_DEVICE_FALLBACK
    };
    (
        GpuAdapterInfo::new(backend, label.to_string(), has_runtime, false),
        0,
        0,
        0,
    )
}

#[cfg(any(target_os = "linux", target_os = "android"))]
unsafe extern "C" {
    /// Dynamically opens a shared library object by name.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Null-terminated library name.
    /// - `i32` - POSIX `RTLD_*` resolution flags.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Shared library handle or null.
    fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    /// Resolves a symbol address from an open shared library handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Open shared library handle.
    /// - `*const c_char` - Null-terminated symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Resolved symbol pointer or null.
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

/// Probes Linux or Android Vulkan loader once per process and retains the library handle in `OnceLock`.
///
/// # Arguments
///
/// - `GraphicsBackend` - Requested graphics backend.
///
/// # Returns
///
/// - `(GpuAdapterInfo, usize, usize, usize)` - Probed Vulkan runtime status.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn probe_vulkan_runtime(backend: GraphicsBackend) -> (GpuAdapterInfo, usize, usize, usize) {
    let cached: &VulkanProbeCache = VULKAN_PROBE_CACHE.get_or_init(|| {
        let Ok(lib_name) = CString::new(LIB_VULKAN_SONAME) else {
            return VulkanProbeCache {
                available: false,
                lib_handle: 0,
            };
        };
        let Ok(sym_create) = CString::new(SYM_VK_CREATE_INSTANCE) else {
            return VulkanProbeCache {
                available: false,
                lib_handle: 0,
            };
        };
        let Ok(sym_enum) = CString::new(SYM_VK_ENUM_DEVICES) else {
            return VulkanProbeCache {
                available: false,
                lib_handle: 0,
            };
        };
        unsafe {
            let handle: *mut c_void = dlopen(lib_name.as_ptr(), RTLD_LAZY_GPU);
            if handle.is_null() {
                VulkanProbeCache {
                    available: false,
                    lib_handle: 0,
                }
            } else {
                let p1: *mut c_void = dlsym(handle, sym_create.as_ptr());
                let p2: *mut c_void = dlsym(handle, sym_enum.as_ptr());
                VulkanProbeCache {
                    available: !p1.is_null() && !p2.is_null(),
                    lib_handle: handle as usize,
                }
            }
        }
    });
    let name: &str = if cached.available {
        GPU_DEVICE_VULKAN
    } else {
        GPU_DEVICE_FALLBACK
    };
    (
        GpuAdapterInfo::new(backend, name.to_string(), cached.available, false),
        cached.lib_handle,
        0,
        0,
    )
}

/// Compiles and links the WebGL 2 64-byte instanced uber-shader program on `wasm32`.
///
/// # Arguments
///
/// - `&WebGl2RenderingContext` - Active WebGL 2 canvas context.
///
/// # Returns
///
/// - `Option<WebGlProgram>` - Linked shader program when compilation succeeds.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
pub(crate) fn webgl2_compile_ui_program(gl: &WebGl2RenderingContext) -> Option<WebGlProgram> {
    let vs: WebGlShader = gl.create_shader(WebGl2RenderingContext::VERTEX_SHADER)?;
    gl.shader_source(&vs, GLSL_ES3_UI_VERTEX_SHADER);
    gl.compile_shader(&vs);
    if !gl
        .get_shader_parameter(&vs, WebGl2RenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        let log: String = gl.get_shader_info_log(&vs).unwrap_or_default();
        console::error_1(&JsValue::from_str(&format!(
            "euv WebGL2 UI vertex shader compile failed: {log}"
        )));
        gl.delete_shader(Some(&vs));
        return None;
    }
    let fs: WebGlShader = gl.create_shader(WebGl2RenderingContext::FRAGMENT_SHADER)?;
    gl.shader_source(&fs, GLSL_ES3_UI_FRAGMENT_SHADER);
    gl.compile_shader(&fs);
    if !gl
        .get_shader_parameter(&fs, WebGl2RenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        let log: String = gl.get_shader_info_log(&fs).unwrap_or_default();
        console::error_1(&JsValue::from_str(&format!(
            "euv WebGL2 UI fragment shader compile failed: {log}"
        )));
        gl.delete_shader(Some(&vs));
        gl.delete_shader(Some(&fs));
        return None;
    }
    let program: WebGlProgram = gl.create_program()?;
    gl.attach_shader(&program, &vs);
    gl.attach_shader(&program, &fs);
    gl.link_program(&program);
    gl.delete_shader(Some(&vs));
    gl.delete_shader(Some(&fs));
    if !gl
        .get_program_parameter(&program, WebGl2RenderingContext::LINK_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        let log: String = gl.get_program_info_log(&program).unwrap_or_default();
        console::error_1(&JsValue::from_str(&format!(
            "euv WebGL2 UI program link failed: {log}"
        )));
        gl.delete_program(Some(&program));
        return None;
    }
    Some(program)
}

/// Returns the canonical 5-attribute GLES 3.0 instanced vertex layout matching `GLSL_ES3_UI_VERTEX_SHADER` and 64-byte `GpuPrimitiveInstance`.
///
/// # Returns
///
/// - `[Gles3InstanceAttribSpec; 5]` - Ordered instanced vertex attribute bindings (`locations 1..=5`, stride `64`).
#[must_use]
pub(crate) const fn gles3_ui_instance_attribs() -> [Gles3InstanceAttribSpec; 5] {
    let stride: i32 = GPU_PRIMITIVE_INSTANCE_BYTES as i32;
    [
        Gles3InstanceAttribSpec {
            location: 1,
            components: 4,
            is_integer: false,
            byte_offset: 0,
            stride,
        },
        Gles3InstanceAttribSpec {
            location: 2,
            components: 4,
            is_integer: false,
            byte_offset: 16,
            stride,
        },
        Gles3InstanceAttribSpec {
            location: 3,
            components: 2,
            is_integer: true,
            byte_offset: 32,
            stride,
        },
        Gles3InstanceAttribSpec {
            location: 4,
            components: 4,
            is_integer: true,
            byte_offset: 40,
            stride,
        },
        Gles3InstanceAttribSpec {
            location: 5,
            components: 2,
            is_integer: true,
            byte_offset: 56,
            stride,
        },
    ]
}

/// Converts a top-left physical scissor rectangle into an OpenGL ES bottom-left scissor tuple `(x, y, width, height)`.
///
/// # Arguments
///
/// - `u32` - Surface height in physical pixels.
/// - `u32` - Top-left scissor X coordinate.
/// - `u32` - Top-left scissor Y coordinate.
/// - `u32` - Scissor width in physical pixels.
/// - `u32` - Scissor height in physical pixels.
///
/// # Returns
///
/// - `[i32; 4]` - OpenGL ES `[x, y_bottom_up, width, height]` scissor rectangle.
#[must_use]
pub(crate) fn gles3_scissor_from_top_down(
    surface_h: u32,
    sx: u32,
    sy: u32,
    stroke_width: u32,
    sh: u32,
) -> [i32; 4] {
    let clamped_sy: u32 = sy.min(surface_h);
    let clamped_y1: u32 = sy.saturating_add(sh).min(surface_h);
    let clamped_h: u32 = clamped_y1.saturating_sub(clamped_sy);
    if clamped_h == 0 || stroke_width == 0 {
        return [sx as i32, 0, 0, 0];
    }
    let y_bottom: u32 = surface_h.saturating_sub(clamped_y1);
    [
        sx as i32,
        y_bottom as i32,
        stroke_width as i32,
        clamped_h as i32,
    ]
}

/// Selects the lowest-cost texture upload strategy (`MultiRect`, `MergedBbox`, `FullFrame`, or `None`) from dirty rectangles and surface dimensions.
///
/// # Arguments
///
/// - `u32` - Framebuffer width in pixels.
/// - `u32` - Framebuffer height in pixels.
/// - `&[PixelDirtyRect]` - Candidate damaged sub-rectangles in physical pixels.
/// - `bool` - When `true`, forces a `FullFrame` upload (e.g. surface resize or first frame).
///
/// # Returns
///
/// - `AdaptiveUploadPlan` - Selected strategy, coalesced rectangle list, and byte/cost metrics.
#[must_use]
pub(crate) fn select_adaptive_upload_plan(
    fb_w: u32,
    fb_h: u32,
    dirty_rects: &[PixelDirtyRect],
    force_full: bool,
) -> AdaptiveUploadPlan {
    if fb_w == 0 || fb_h == 0 {
        return AdaptiveUploadPlan {
            strategy: MobileUploadStrategy::None,
            rects: Vec::new(),
            total_upload_bytes: 0,
            merged_bbox_bytes: 0,
            full_frame_bytes: 0,
            estimated_cost_score: 0.0,
        };
    }
    let full_rect: PixelDirtyRect = PixelDirtyRect::new(0, 0, fb_w, fb_h);
    let full_bytes: usize = full_rect.byte_size_rgba8();
    if force_full {
        return AdaptiveUploadPlan {
            strategy: MobileUploadStrategy::FullFrame,
            rects: vec![full_rect],
            total_upload_bytes: full_bytes,
            merged_bbox_bytes: full_bytes,
            full_frame_bytes: full_bytes,
            estimated_cost_score: (full_bytes + MOBILE_UPLOAD_PER_RECT_OVERHEAD_BYTES) as f32,
        };
    }
    let mut coalesced: Vec<PixelDirtyRect> = Vec::with_capacity(dirty_rects.len().min(16));
    for rect in dirty_rects.iter() {
        let Some(mut clamped) = rect.clamp_to(fb_w, fb_h) else {
            continue;
        };
        let mut merged_any: bool = true;
        while merged_any {
            merged_any = false;
            let mut idx: usize = 0;
            while idx < coalesced.len() {
                if coalesced[idx].intersects_or_adjacent(clamped, MOBILE_UPLOAD_COALESCE_PAD_PX) {
                    let existing: PixelDirtyRect = coalesced.swap_remove(idx);
                    clamped = clamped.union_with(existing);
                    merged_any = true;
                } else {
                    idx += 1;
                }
            }
        }
        coalesced.push(clamped);
    }
    if coalesced.is_empty() {
        return AdaptiveUploadPlan {
            strategy: MobileUploadStrategy::None,
            rects: Vec::new(),
            total_upload_bytes: 0,
            merged_bbox_bytes: 0,
            full_frame_bytes: full_bytes,
            estimated_cost_score: 0.0,
        };
    }
    let mut merged_bbox: PixelDirtyRect = coalesced[0];
    let mut multi_bytes: usize = 0;
    for red_val in coalesced.iter() {
        merged_bbox = merged_bbox.union_with(*red_val);
        multi_bytes = multi_bytes.saturating_add(red_val.byte_size_rgba8());
    }
    let merged_bytes: usize = merged_bbox.byte_size_rgba8();
    let multi_cost: usize = multi_bytes.saturating_add(
        coalesced
            .len()
            .saturating_mul(MOBILE_UPLOAD_PER_RECT_OVERHEAD_BYTES),
    );
    let merged_cost: usize = merged_bytes.saturating_add(MOBILE_UPLOAD_PER_RECT_OVERHEAD_BYTES);
    let full_threshold_bytes: usize =
        ((full_bytes as f32) * MOBILE_UPLOAD_FULL_FRAME_COVERAGE_THRESHOLD).round() as usize;
    let full_cost: usize = full_bytes.saturating_add(MOBILE_UPLOAD_PER_RECT_OVERHEAD_BYTES);
    let multi_eligible: bool = coalesced.len() >= 2
        && coalesced.len() <= MOBILE_MAX_MULTI_UPLOAD_RECTS
        && multi_bytes <= full_threshold_bytes
        && multi_cost < merged_cost
        && multi_cost < full_cost;
    if multi_eligible {
        return AdaptiveUploadPlan {
            strategy: MobileUploadStrategy::MultiRect,
            rects: coalesced,
            total_upload_bytes: multi_bytes,
            merged_bbox_bytes: merged_bytes,
            full_frame_bytes: full_bytes,
            estimated_cost_score: multi_cost as f32,
        };
    }
    if merged_bytes <= full_threshold_bytes && merged_cost < full_cost {
        return AdaptiveUploadPlan {
            strategy: MobileUploadStrategy::MergedBbox,
            rects: vec![merged_bbox],
            total_upload_bytes: merged_bytes,
            merged_bbox_bytes: merged_bytes,
            full_frame_bytes: full_bytes,
            estimated_cost_score: merged_cost as f32,
        };
    }
    AdaptiveUploadPlan {
        strategy: MobileUploadStrategy::FullFrame,
        rects: vec![full_rect],
        total_upload_bytes: full_bytes,
        merged_bbox_bytes: merged_bytes,
        full_frame_bytes: full_bytes,
        estimated_cost_score: full_cost as f32,
    }
}

/// Converts a `DamageRegion` into physical `PixelDirtyRect` entries clamped to `(fb_w, fb_h)`.
///
/// # Arguments
///
/// - `DamageRegion` - Frame damage region from layout/paint.
/// - `u32` - Surface width in physical pixels.
/// - `u32` - Surface height in physical pixels.
///
/// # Returns
///
/// - `Vec<PixelDirtyRect>` - Clamped physical dirty rectangles (`empty` when no damage).
#[must_use]
pub(crate) fn damage_region_to_pixel_dirty_rects(
    damage: DamageRegion,
    fb_w: u32,
    fb_h: u32,
) -> Vec<PixelDirtyRect> {
    if fb_w == 0 || fb_h == 0 {
        return Vec::new();
    }
    if damage.get_full_damage() {
        return vec![PixelDirtyRect::new(0, 0, fb_w, fb_h)];
    }
    let Some(red_val) = damage.resolve(fb_w, fb_h) else {
        return Vec::new();
    };
    let rx0: u32 = (red_val.get_x().floor().max(0.0) as u32).min(fb_w);
    let ry0: u32 = (red_val.get_y().floor().max(0.0) as u32).min(fb_h);
    let rx1: u32 = (red_val.right().ceil().max(0.0) as u32).clamp(rx0, fb_w);
    let ry1: u32 = (red_val.bottom().ceil().max(0.0) as u32).clamp(ry0, fb_h);
    if rx1 > rx0 && ry1 > ry0 {
        vec![PixelDirtyRect::new(rx0, ry0, rx1 - rx0, ry1 - ry0)]
    } else {
        Vec::new()
    }
}

/// Flattens pre-compiled `HardwareRenderer` `GpuBatch` and `GpuBackdropBlurPass` slices into a single direct-GPU frame payload.
///
/// # Arguments
///
/// - `u32` - Physical surface width in pixels.
/// - `u32` - Physical surface height in pixels.
/// - `Color` - Surface clear color.
/// - `&[GpuBatch]` - Ordered GPU batches from `HardwareRenderer::active_batches_slice()`.
/// - `&[GpuBackdropBlurPass]` - Ordered Dual-Kawase backdrop blur passes.
///
/// # Returns
///
/// - `DirectGpuFrameBatch` - Flat 64-byte primitive stream and scissor draw ranges with `cpu_mirror_active = false`.
#[must_use]
pub(crate) fn build_direct_gpu_frame_batch_from_batches(
    viewport_width: u32,
    viewport_height: u32,
    clear_color: Color,
    batches: &[GpuBatch],
    blur_passes: &[GpuBackdropBlurPass],
) -> DirectGpuFrameBatch {
    let total_prims: usize = batches
        .iter()
        .map(|blue_val: &GpuBatch| {
            blue_val
                .get_primitives()
                .len()
                .max(blue_val.get_instances().len())
        })
        .sum();
    let mut primitives: Vec<GpuPrimitiveInstance> = Vec::with_capacity(total_prims);
    let mut draw_ranges: Vec<DirectGpuBatchRange> = Vec::with_capacity(batches.len());
    let vw: u32 = viewport_width.max(1);
    let vh: u32 = viewport_height.max(1);
    for batch in batches.iter() {
        let base_instance: u32 = primitives.len() as u32;
        if !batch.get_primitives().is_empty() {
            primitives.extend_from_slice(batch.get_primitives());
        } else {
            for quad in batch.get_instances().iter() {
                primitives.push(GpuPrimitiveInstance::from_quad_instance(
                    quad,
                    batch.get_texture_slot(),
                    batch.get_layer_id(),
                ));
            }
        }
        let instance_count: u32 = (primitives.len() as u32).saturating_sub(base_instance);
        if instance_count == 0 {
            continue;
        }
        let rect_bounds: Rect = batch.get_scissor();
        let sx: u32 = (rect_bounds.get_x().max(0.0).floor() as u32).min(vw.saturating_sub(1));
        let sy: u32 = (rect_bounds.get_y().max(0.0).floor() as u32).min(vh.saturating_sub(1));
        let stroke_width: u32 = (rect_bounds.get_width().max(1.0).ceil() as u32)
            .min(vw.saturating_sub(sx))
            .max(1);
        let sh: u32 = (rect_bounds.get_height().max(1.0).ceil() as u32)
            .min(vh.saturating_sub(sy))
            .max(1);
        let scroll: [f32; 2] = batch.get_scroll_offset();
        draw_ranges.push(DirectGpuBatchRange {
            base_instance,
            instance_count,
            scissor_x: sx,
            scissor_y: sy,
            scissor_w: stroke_width,
            scissor_h: sh,
            scroll_x: scroll[0],
            scroll_y: scroll[1],
            texture_slot: batch.get_texture_slot(),
            layer_id: batch.get_layer_id(),
            pad: [0, 0],
        });
    }
    let instance_upload_bytes: usize = primitives
        .len()
        .saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
    DirectGpuFrameBatch {
        viewport_width: vw,
        viewport_height: vh,
        clear_rgba: clear_color.to_f32_array(),
        primitives,
        draw_ranges,
        backdrop_blurs: blur_passes.to_vec(),
        glyph_r8_atlas: None,
        image_rgba8_atlas: None,
        instance_upload_bytes,
        cpu_mirror_active: false,
        upload_strategy: MobileUploadStrategy::DirectGpu,
    }
}

/// Appends one `GpuPrimitiveInstance` into `primitives` and extends or opens a scissor-matched `DirectGpuBatchRange`.
///
/// # Arguments
///
/// - `&mut Vec<GpuPrimitiveInstance>` - Flat primitive stream.
/// - `&mut Vec<DirectGpuBatchRange>` - Ordered draw ranges.
/// - `GpuPrimitiveInstance` - Primitive to emit.
/// - `Rect` - Active physical scissor clip rectangle.
/// - `u32` - Surface width in physical pixels.
/// - `u32` - Surface height in physical pixels.
fn push_direct_gpu_primitive(
    primitives: &mut Vec<GpuPrimitiveInstance>,
    draw_ranges: &mut Vec<DirectGpuBatchRange>,
    prim: GpuPrimitiveInstance,
    clip: Rect,
    vw: u32,
    vh: u32,
) {
    if clip.get_width() <= 0.0 || clip.get_height() <= 0.0 {
        return;
    }
    let sx: u32 = (clip.get_x().max(0.0).floor() as u32).min(vw.saturating_sub(1));
    let sy: u32 = (clip.get_y().max(0.0).floor() as u32).min(vh.saturating_sub(1));
    let stroke_width: u32 = (clip.get_width().max(1.0).ceil() as u32)
        .min(vw.saturating_sub(sx))
        .max(1);
    let sh: u32 = (clip.get_height().max(1.0).ceil() as u32)
        .min(vh.saturating_sub(sy))
        .max(1);
    let layer_id: u8 = prim.layer_id();
    let is_blur: bool = prim.prim_kind() == PrimKind::BackdropBlur;
    let base: u32 = primitives.len() as u32;
    let prev_is_blur: bool = draw_ranges
        .last()
        .is_some_and(|last: &DirectGpuBatchRange| {
            primitives
                .get(last.get_base_instance() as usize)
                .is_some_and(|head: &GpuPrimitiveInstance| {
                    head.prim_kind() == PrimKind::BackdropBlur
                })
        });
    primitives.push(prim);
    if !is_blur
        && !prev_is_blur
        && let Some(last) = draw_ranges.last_mut()
        && last.get_scissor_x() == sx
        && last.get_scissor_y() == sy
        && last.get_scissor_w() == stroke_width
        && last.get_scissor_h() == sh
        && last.get_layer_id() == layer_id
        && last.get_instance_count() < MAX_QUADS_PER_BATCH as u32
    {
        last.set_instance_count(last.get_instance_count().saturating_add(1));
        return;
    }
    draw_ranges.push(DirectGpuBatchRange {
        base_instance: base,
        instance_count: 1,
        scissor_x: sx,
        scissor_y: sy,
        scissor_w: stroke_width,
        scissor_h: sh,
        scroll_x: 0.0,
        scroll_y: 0.0,
        texture_slot: 0,
        layer_id,
        pad: [0, 0],
    });
}

/// Encodes normalized `[u0, v0, u1, v1]` texel bounds inside an `(atlas_w, atlas_h)` sheet into `[u16; 4]`.
///
/// # Arguments
///
/// - `u32` - Atlas width in texels.
/// - `u32` - Atlas height in texels.
/// - `u32` - Sub-rectangle X coordinate in texels.
/// - `u32` - Sub-rectangle Y coordinate in texels.
/// - `u32` - Sub-rectangle width in texels.
/// - `u32` - Sub-rectangle height in texels.
///
/// # Returns
///
/// - `[u16; 4]` - Normalized UV coordinates in `[0..=65535]`.
fn encode_atlas_uv_rect(
    atlas_w: u32,
    atlas_h: u32,
    pos_x: u32,
    pos_y: u32,
    width_val: u32,
    height_val: u32,
) -> [u16; 4] {
    let inv_w: f32 = 1.0 / (atlas_w.max(1) as f32);
    let inv_h: f32 = 1.0 / (atlas_h.max(1) as f32);
    let u0: u16 = (((pos_x as f32) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16;
    let v0: u16 = (((pos_y as f32) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16;
    let u1: u16 = ((((pos_x + width_val) as f32) * inv_w).clamp(0.0, 1.0) * 65535.0).round() as u16;
    let v1: u16 =
        ((((pos_y + height_val) as f32) * inv_h).clamp(0.0, 1.0) * 65535.0).round() as u16;
    [u0, v0, u1, v1]
}

/// Packs frame RGBA8 image/sprite slices into a single shelf-packed RGBA8 texture atlas and resolves UV rectangles.
///
/// # Arguments
///
/// - `&[DirectGpuImageSlice<'_>]` - Borrowed RGBA8 image and sprite crop descriptors.
/// - `u64` - Revision tag stamped onto the output atlas.
///
/// # Returns
///
/// - `(Option<DirectGpuAtlasUpload>, Vec<[u16; 4]>)` - Packed RGBA8 image sheet and per-entry normalized UVs.
fn pack_frame_image_atlas(
    images: &[DirectGpuImageSlice<'_>],
    revision: u64,
) -> (Option<DirectGpuAtlasUpload>, Vec<[u16; 4]>) {
    if images.is_empty() {
        return (None, Vec::new());
    }
    let max_dim: u32 = DIRECT_GPU_ATLAS_MAX_DIM.min(4096);
    let max_h_by_budget: u32 = (DIRECT_GPU_ATLAS_MAX_BYTES
        / ((max_dim as usize).saturating_mul(4).max(4)))
    .min(max_dim as usize) as u32;
    let atlas_cap_h: u32 = max_h_by_budget.max(64);
    let slot_caps: [u32; 4] = [2044, 1020, 508, 252];
    let mut chosen_w: u32 = 64;
    let mut chosen_h: u32 = 64;
    let mut chosen_placements: Vec<(u32, u32, u32, u32)> = Vec::new();
    for (attempt_idx, &slot_cap) in slot_caps.iter().enumerate() {
        let cap_dim: u32 = slot_cap.min(max_dim.saturating_sub(2)).max(1);
        let mut scaled_dims: Vec<(u32, u32)> = Vec::with_capacity(images.len());
        let mut max_w: u32 = 1;
        let mut sum_w: u32 = 1;
        for entry in images.iter() {
            let cw: u32 = entry.crop.get_width().max(1);
            let ch: u32 = entry.crop.get_height().max(1);
            let (pw, ph): (u32, u32) = if cw <= cap_dim && ch <= cap_dim {
                (cw, ch)
            } else {
                let fit: f32 = ((cap_dim as f32) / (cw as f32)).min((cap_dim as f32) / (ch as f32));
                (
                    ((cw as f32) * fit).floor().max(1.0) as u32,
                    ((ch as f32) * fit).floor().max(1.0) as u32,
                )
            };
            max_w = max_w.max(pw.saturating_add(2));
            sum_w = sum_w.saturating_add(pw.saturating_add(1));
            scaled_dims.push((pw, ph));
        }
        let atlas_w: u32 = sum_w
            .clamp(64, max_dim)
            .max(max_w)
            .next_power_of_two()
            .min(max_dim);
        let atlas_h_limit: u32 = (DIRECT_GPU_ATLAS_MAX_BYTES
            / ((atlas_w as usize).saturating_mul(4).max(4)))
        .min(atlas_cap_h as usize)
        .max(64) as u32;
        let mut placements: Vec<(u32, u32, u32, u32)> = Vec::with_capacity(images.len());
        let mut cx: u32 = 1;
        let mut cy: u32 = 1;
        let mut shelf_h: u32 = 0;
        let mut all_fit: bool = true;
        for &(pw, ph) in scaled_dims.iter() {
            let clamped_w: u32 = pw.min(atlas_w.saturating_sub(2)).max(1);
            let clamped_h: u32 = ph.min(atlas_h_limit.saturating_sub(2)).max(1);
            if cx.saturating_add(clamped_w).saturating_add(1) > atlas_w {
                cx = 1;
                cy = cy.saturating_add(shelf_h).saturating_add(1);
                shelf_h = 0;
            }
            if cy.saturating_add(clamped_h).saturating_add(1) <= atlas_h_limit {
                placements.push((cx, cy, clamped_w, clamped_h));
                cx = cx.saturating_add(clamped_w).saturating_add(1);
                shelf_h = shelf_h.max(clamped_h);
            } else {
                all_fit = false;
                placements.push((0, 0, 0, 0));
            }
        }
        if all_fit || attempt_idx + 1 == slot_caps.len() {
            chosen_w = atlas_w;
            chosen_h = cy
                .saturating_add(shelf_h)
                .saturating_add(1)
                .clamp(64, atlas_h_limit);
            chosen_placements = placements;
            break;
        }
    }
    let byte_len: usize = (chosen_w as usize)
        .saturating_mul(chosen_h as usize)
        .saturating_mul(4)
        .min(DIRECT_GPU_ATLAS_MAX_BYTES);
    let mut pixels: Vec<u8> = vec![0; byte_len];
    let mut uvs: Vec<[u16; 4]> = Vec::with_capacity(images.len());
    for (idx, entry) in images.iter().enumerate() {
        let (dx, dy, dst_w, dst_h): (u32, u32, u32, u32) = chosen_placements[idx];
        if dst_w == 0 || dst_h == 0 {
            uvs.push([0, 0, 0, 0]);
            continue;
        }
        let sx0_crop: u32 = entry.crop.get_x();
        let sy0_crop: u32 = entry.crop.get_y();
        let src_crop_w: u32 = entry
            .crop
            .get_width()
            .min(entry.src_w.saturating_sub(sx0_crop));
        let src_crop_h: u32 = entry
            .crop
            .get_height()
            .min(entry.src_h.saturating_sub(sy0_crop));
        if src_crop_w == 0 || src_crop_h == 0 {
            uvs.push([0, 0, 0, 0]);
            continue;
        }
        if dst_w == src_crop_w && dst_h == src_crop_h {
            for row in 0..dst_h {
                let src_off: usize = ((sy0_crop.saturating_add(row) as usize)
                    .saturating_mul(entry.src_w as usize)
                    .saturating_add(sx0_crop as usize))
                .saturating_mul(4);
                let dst_off: usize = ((dy.saturating_add(row) as usize)
                    .saturating_mul(chosen_w as usize)
                    .saturating_add(dx as usize))
                .saturating_mul(4);
                let row_bytes: usize = (dst_w as usize).saturating_mul(4);
                if src_off.saturating_add(row_bytes) <= entry.pixels.len()
                    && dst_off.saturating_add(row_bytes) <= pixels.len()
                {
                    pixels[dst_off..dst_off + row_bytes]
                        .copy_from_slice(&entry.pixels[src_off..src_off + row_bytes]);
                }
            }
        } else {
            let scale_x: f32 = (src_crop_w as f32) / (dst_w as f32);
            let scale_y: f32 = (src_crop_h as f32) / (dst_h as f32);
            let max_sx: u32 = src_crop_w.saturating_sub(1);
            let max_sy: u32 = src_crop_h.saturating_sub(1);
            let src_stride: usize = (entry.src_w as usize).saturating_mul(4);
            let dst_stride: usize = (chosen_w as usize).saturating_mul(4);
            for row in 0..dst_h {
                let fy: f32 = (((row as f32) + 0.5) * scale_y - 0.5).clamp(0.0, max_sy as f32);
                let sy0: u32 = fy.floor() as u32;
                let sy1: u32 = (sy0 + 1).min(max_sy);
                let wy1: u32 = ((fy - (sy0 as f32)) * 256.0).round() as u32;
                let wy0: u32 = 256 - wy1;
                let src_row0: usize =
                    (sy0_crop.saturating_add(sy0) as usize).saturating_mul(src_stride);
                let src_row1: usize =
                    (sy0_crop.saturating_add(sy1) as usize).saturating_mul(src_stride);
                let dst_row_off: usize = (dy.saturating_add(row) as usize)
                    .saturating_mul(dst_stride)
                    .saturating_add((dx as usize).saturating_mul(4));
                for col in 0..dst_w {
                    let fx: f32 = (((col as f32) + 0.5) * scale_x - 0.5).clamp(0.0, max_sx as f32);
                    let sx0: u32 = fx.floor() as u32;
                    let sx1: u32 = (sx0 + 1).min(max_sx);
                    let wx1: u32 = ((fx - (sx0 as f32)) * 256.0).round() as u32;
                    let wx0: u32 = 256 - wx1;
                    let o00: usize = src_row0 + (sx0_crop.saturating_add(sx0) as usize) * 4;
                    let o10: usize = src_row0 + (sx0_crop.saturating_add(sx1) as usize) * 4;
                    let o01: usize = src_row1 + (sx0_crop.saturating_add(sx0) as usize) * 4;
                    let o11: usize = src_row1 + (sx0_crop.saturating_add(sx1) as usize) * 4;
                    let dst_off: usize = dst_row_off + (col as usize) * 4;
                    if o11 + 4 <= entry.pixels.len() && dst_off + 4 <= pixels.len() {
                        let w00: u32 = wx0 * wy0;
                        let w10: u32 = wx1 * wy0;
                        let w01: u32 = wx0 * wy1;
                        let w11: u32 = wx1 * wy1;
                        for ch in 0..4usize {
                            let sum: u32 = u32::from(entry.pixels[o00 + ch]) * w00
                                + u32::from(entry.pixels[o10 + ch]) * w10
                                + u32::from(entry.pixels[o01 + ch]) * w01
                                + u32::from(entry.pixels[o11 + ch]) * w11
                                + 32_768;
                            pixels[dst_off + ch] = (sum >> 16).min(255) as u8;
                        }
                    }
                }
            }
        }
        uvs.push(encode_atlas_uv_rect(
            chosen_w, chosen_h, dx, dy, dst_w, dst_h,
        ));
    }
    (
        Some(DirectGpuAtlasUpload {
            width: chosen_w,
            height: chosen_h,
            revision,
            pixels,
        }),
        uvs,
    )
}

/// Computes a fast deterministic 64-bit content fingerprint for a frame's queued RGBA8 image slices so unchanged steady-state frames skip shelf packing and CPU resampling.
///
/// # Arguments
///
/// - `&[DirectGpuImageSlice<'_>]` - Ordered frame image slices.
/// - `u64` - Base display-list revision hash.
///
/// # Returns
///
/// - `u64` - Deterministic FNV-1a fingerprint covering slice dimensions, crops, and sampled pixel bytes.
#[must_use]
fn fingerprint_direct_gpu_image_slices(entries: &[DirectGpuImageSlice<'_>], base_hash: u64) -> u64 {
    let mut hash: u64 = FNV1A_OFFSET_BASIS ^ base_hash;
    hash = hash.wrapping_mul(FNV1A_PRIME) ^ (entries.len() as u64);
    for entry in entries.iter() {
        let meta: u64 = ((entry.src_w as u64) << 32) | (entry.src_h as u64);
        let crop_a: u64 = ((entry.crop.get_x() as u64) << 32) | (entry.crop.get_y() as u64);
        let crop_b: u64 =
            ((entry.crop.get_width() as u64) << 32) | (entry.crop.get_height() as u64);
        hash = hash.wrapping_mul(FNV1A_PRIME) ^ meta;
        hash = hash.wrapping_mul(FNV1A_PRIME) ^ crop_a;
        hash = hash.wrapping_mul(FNV1A_PRIME) ^ crop_b;
        let len: usize = entry.pixels.len();
        hash = hash.wrapping_mul(FNV1A_PRIME) ^ (len as u64);
        if len >= 8 {
            let step: usize = (len / 8).max(1);
            let mut offset: usize = 0;
            let mut samples: usize = 0;
            while samples < 8 && offset < len {
                let b0: u64 = u64::from(entry.pixels[offset]);
                let b1: u64 = u64::from(entry.pixels[(offset + 1).min(len - 1)]);
                let b2: u64 = u64::from(entry.pixels[(offset + 2).min(len - 1)]);
                let b3: u64 = u64::from(entry.pixels[(offset + 3).min(len - 1)]);
                let packed: u64 = b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
                hash = hash.wrapping_mul(FNV1A_PRIME) ^ packed;
                offset = offset.saturating_add(step);
                samples += 1;
            }
            let tail_off: usize = len.saturating_sub(4);
            let tail_packed: u64 = u64::from(entry.pixels[tail_off])
                | (u64::from(entry.pixels[tail_off + 1]) << 8)
                | (u64::from(entry.pixels[tail_off + 2]) << 16)
                | (u64::from(entry.pixels[tail_off + 3]) << 24);
            hash = hash.wrapping_mul(FNV1A_PRIME) ^ tail_packed;
        } else {
            for &byte in entry.pixels.iter() {
                hash = hash.wrapping_mul(FNV1A_PRIME) ^ u64::from(byte);
            }
        }
    }
    hash
}

/// Compiles a complete `DisplayList` directly into a zero-CPU-mirror `DirectGpuFrameBatch` reusing persistent scratch arenas and resident R8 glyph / cached image atlases.
///
/// # Arguments
///
/// - `&DisplayList` - Scene draw command stream for the current frame.
/// - `Option<&mut GlyphAtlas>` - Shared glyph atlas used to rasterize and pack `PrimKind::GlyphAlpha8` quads.
/// - `Option<&NativeSystemFont>` - Optional native OS font provider for glyph rasterization.
/// - `u64` - Previously uploaded glyph atlas revision (`0` forces initial upload).
/// - `&mut DirectGpuCompilerScratch` - Persistent compiler scratch buffers and resident R8 glyph / image atlas cache.
///
/// # Returns
///
/// - `DirectGpuFrameBatch` - Self-contained direct-GPU primitive, range, blur, and atlas payload (`cpu_mirror_active = false`).
#[must_use]
pub(crate) fn compile_display_list_direct_gpu_batch_with_scratch(
    display_list: &DisplayList,
    mut glyph_atlas: Option<&mut GlyphAtlas>,
    font_provider: Option<&NativeSystemFont>,
    last_glyph_revision: u64,
    scratch: &mut DirectGpuCompilerScratch,
) -> DirectGpuFrameBatch {
    let scale: f32 = display_list.get_scale_factor().max(0.5);
    let phys_w: u32 = ((display_list.get_viewport().get_width() * scale).round() as u32).max(1);
    let phys_h: u32 = ((display_list.get_viewport().get_height() * scale).round() as u32).max(1);
    let full_clip: Rect = Rect::new(0.0, 0.0, phys_w as f32, phys_h as f32);
    scratch.clip_stack.clear();
    scratch.clip_stack.push((full_clip, full_clip, 0));
    let mut primitives: Vec<GpuPrimitiveInstance> =
        Vec::with_capacity(display_list.get_commands().len().saturating_mul(2));
    let mut draw_ranges: Vec<DirectGpuBatchRange> = Vec::with_capacity(16);
    let mut backdrop_blurs: Vec<GpuBackdropBlurPass> = Vec::new();
    scratch.glyph_fixups.clear();
    let mut image_entries: Vec<DirectGpuImageSlice<'_>> = Vec::new();
    scratch.image_fixups.clear();
    scratch.cluster_rgba_pool.clear();
    scratch.cluster_metas.clear();
    scratch.cluster_image_fixups.clear();
    scratch.cluster_image_map.clear();
    let mut prev_r8_h: u32 = scratch.r8_glyph_atlas.get_height();
    let mut prev_r8_epoch: u64 = scratch.r8_glyph_atlas.get_shelf_reset_epoch();
    if let Some(atlas) = glyph_atlas.as_deref() {
        let atlas_addr: usize = (atlas as *const GlyphAtlas) as usize;
        let atlas_rev: u64 = atlas.get_revision();
        let atlas_len: usize = atlas.len();
        if atlas_addr != scratch.last_glyph_atlas_addr
            || atlas_rev < scratch.last_glyph_atlas_rev
            || atlas_len < scratch.last_glyph_atlas_len
        {
            scratch.r8_glyph_atlas.reset_shelves();
            scratch.last_glyph_atlas_addr = atlas_addr;
            scratch.last_glyph_atlas_rev = 0;
            scratch.last_glyph_atlas_len = 0;
            prev_r8_h = scratch.r8_glyph_atlas.get_height();
            prev_r8_epoch = scratch.r8_glyph_atlas.get_shelf_reset_epoch();
        }
    }
    let mut clear_rgba: [f32; 4] = COLOR_WHITE.to_f32_array();
    let mut active_layer_id: u8 = 0;
    let clip_stack: &mut Vec<(Rect, Rect, u16)> = &mut scratch.clip_stack;
    let glyph_fixups: &mut Vec<(usize, GlyphKey)> = &mut scratch.glyph_fixups;
    let image_fixups: &mut Vec<(usize, usize)> = &mut scratch.image_fixups;
    let cluster_rgba_pool: &mut Vec<u8> = &mut scratch.cluster_rgba_pool;
    let cluster_metas: &mut Vec<(u32, u32, usize, usize)> = &mut scratch.cluster_metas;
    let cluster_image_fixups: &mut Vec<(usize, usize)> = &mut scratch.cluster_image_fixups;
    let cluster_image_map: &mut HashMap<(u64, u64), usize> = &mut scratch.cluster_image_map;
    let line_glyphs: &mut Vec<DirectGpuLineGlyphEntry> = &mut scratch.line_glyphs;
    let visual_clusters: &mut Vec<(usize, usize, usize, usize, bool, f32)> =
        &mut scratch.visual_clusters;
    let r8_glyph_atlas: &mut IncrementalGpuGlyphAtlas = &mut scratch.r8_glyph_atlas;
    for cmd in display_list.get_commands().iter() {
        let (active_clip, safe_inner_clip, active_rounded_bits): (Rect, Rect, u16) = clip_stack
            .last()
            .copied()
            .unwrap_or((full_clip, full_clip, 0));
        let clip_arr: [f32; 4] = [
            active_clip.get_x(),
            active_clip.get_y(),
            active_clip.right(),
            active_clip.bottom(),
        ];
        let cmd_prim_start: usize = primitives.len();
        match cmd {
            DrawCommand::Clear(char_item) => {
                clear_rgba = char_item.to_f32_array();
            }
            DrawCommand::PushClip(rect) => {
                let phys: Rect = snap_physical_rect(*rect, scale);
                let next_scissor: Rect = active_clip.intersect(phys).unwrap_or_default();
                let next_safe: Rect = safe_inner_clip.intersect(phys).unwrap_or_default();
                let next_bits: u16 = GpuPrimitiveInstance::encode_rounded_clip_bits(
                    active_clip,
                    active_rounded_bits,
                    next_scissor,
                    phys,
                    None,
                );
                clip_stack.push((next_scissor, next_safe, next_bits));
            }
            DrawCommand::PushRoundedClip { rect, radius } => {
                let phys: Rect = snap_physical_rect(*rect, scale);
                let next_scissor: Rect = active_clip.intersect(phys).unwrap_or_default();
                let phys_radius: CornerRadius = CornerRadius::new(
                    radius.get_top_left() * scale,
                    radius.get_top_right() * scale,
                    radius.get_bottom_right() * scale,
                    radius.get_bottom_left() * scale,
                );
                let max_r: f32 = phys_radius.max_radius().ceil();
                let inset_w: f32 = (phys.get_width() - max_r * 2.0).max(0.0);
                let inset_h: f32 = (phys.get_height() - max_r * 2.0).max(0.0);
                let rounded_safe: Rect =
                    Rect::new(phys.get_x() + max_r, phys.get_y() + max_r, inset_w, inset_h);
                let next_safe: Rect = safe_inner_clip.intersect(rounded_safe).unwrap_or_default();
                let next_bits: u16 = GpuPrimitiveInstance::encode_rounded_clip_bits(
                    active_clip,
                    active_rounded_bits,
                    next_scissor,
                    phys,
                    Some(phys_radius),
                );
                clip_stack.push((next_scissor, next_safe, next_bits));
            }
            DrawCommand::PopClip => {
                if clip_stack.len() > 1 {
                    let _: Option<(Rect, Rect, u16)> = clip_stack.pop();
                }
            }
            DrawCommand::FillRoundedRect {
                rect,
                color,
                radius,
                border,
            } => {
                if active_clip.get_width() <= 0.0 {
                    continue;
                }
                let query_val: GpuQuadInstance = GpuQuadInstance::from_rounded_rect(
                    *rect, *color, *radius, *border, clip_arr, scale, true,
                );
                if query_val.rect[2] <= 0.0 || query_val.rect[3] <= 0.0 {
                    continue;
                }
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&query_val, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::LinearGradientRect {
                rect,
                gradient,
                radius,
            } => {
                if active_clip.get_width() <= 0.0 {
                    continue;
                }
                let quat_val: GpuQuadInstance = GpuQuadInstance::from_linear_gradient(
                    *rect, *gradient, *radius, clip_arr, scale,
                );
                if quat_val.rect[2] <= 0.0 || quat_val.rect[3] <= 0.0 {
                    continue;
                }
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&quat_val, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::RadialGradientRect {
                rect,
                gradient,
                radius,
            } => {
                if active_clip.get_width() <= 0.0 {
                    continue;
                }
                let fallback: LinearGradient = LinearGradient::new(
                    90.0,
                    gradient.get_inner_color(),
                    gradient.get_outer_color(),
                );
                let quat_val: GpuQuadInstance = GpuQuadInstance::from_linear_gradient(
                    *rect, fallback, *radius, clip_arr, scale,
                );
                if quat_val.rect[2] <= 0.0 || quat_val.rect[3] <= 0.0 {
                    continue;
                }
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&quat_val, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::ConicGradientRect {
                rect,
                gradient,
                radius,
            } => {
                if active_clip.get_width() <= 0.0 {
                    continue;
                }
                let fallback: LinearGradient = LinearGradient::new(
                    gradient.get_start_angle_deg(),
                    gradient.get_start_color(),
                    gradient.get_end_color(),
                );
                let quat_val: GpuQuadInstance = GpuQuadInstance::from_linear_gradient(
                    *rect, fallback, *radius, clip_arr, scale,
                );
                if quat_val.rect[2] <= 0.0 || quat_val.rect[3] <= 0.0 {
                    continue;
                }
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&quat_val, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::BoxShadow {
                rect,
                radius,
                shadow,
            } => {
                let corner_vec: GpuQuadInstance = GpuQuadInstance::from_box_shadow(
                    *rect, *radius, *shadow, clip_arr, scale, 96.0,
                );
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&corner_vec, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::BackdropBlur {
                rect,
                radius,
                blur_radius,
            } => {
                let snapped: Rect = snap_physical_rect(*rect, scale);
                let Some(vis_blur) = snapped.intersect(active_clip) else {
                    continue;
                };
                if vis_blur.get_width() <= 0.0 || vis_blur.get_height() <= 0.0 {
                    continue;
                }
                let phys_blur: f32 = (*blur_radius * scale).clamp(0.5, 96.0);
                let radii_px: [f32; 4] = [
                    radius.get_top_left() * scale,
                    radius.get_top_right() * scale,
                    radius.get_bottom_right() * scale,
                    radius.get_bottom_left() * scale,
                ];
                let halo_x0: f32 = (vis_blur.get_x() - phys_blur)
                    .max(active_clip.get_x())
                    .max(0.0);
                let halo_y0: f32 = (vis_blur.get_y() - phys_blur)
                    .max(active_clip.get_y())
                    .max(0.0);
                let halo_x1: f32 = (vis_blur.right() + phys_blur)
                    .min(active_clip.right())
                    .min(phys_w as f32);
                let halo_y1: f32 = (vis_blur.bottom() + phys_blur)
                    .min(active_clip.bottom())
                    .min(phys_h as f32);
                let halo: Rect = Rect::new(
                    halo_x0,
                    halo_y0,
                    (halo_x1 - halo_x0).max(0.0),
                    (halo_y1 - halo_y0).max(0.0),
                );
                let pass_layer_id: u8 = active_layer_id;
                backdrop_blurs.push(GpuBackdropBlurPass {
                    bounds: snapped,
                    input_bounds: halo,
                    clip_rect: active_clip,
                    radii: radii_px,
                    blur_radius: phys_blur,
                    layer_id: pass_layer_id,
                });
                let quad: [f32; 4] = [
                    snapped.get_x(),
                    snapped.get_y(),
                    snapped.get_width(),
                    snapped.get_height(),
                ];
                let inv_vp_w: f32 = 1.0 / (phys_w.max(1) as f32);
                let inv_vp_h: f32 = 1.0 / (phys_h.max(1) as f32);
                let blur_uv: [u16; 4] = [
                    (snapped.get_x() * inv_vp_w * 65535.0)
                        .round()
                        .clamp(0.0, 65535.0) as u16,
                    (snapped.get_y() * inv_vp_h * 65535.0)
                        .round()
                        .clamp(0.0, 65535.0) as u16,
                    (snapped.right() * inv_vp_w * 65535.0)
                        .round()
                        .clamp(0.0, 65535.0) as u16,
                    (snapped.bottom() * inv_vp_h * 65535.0)
                        .round()
                        .clamp(0.0, 65535.0) as u16,
                ];
                let radius_cap: f32 = GpuPrimitiveInstance::corner_radius_cap(quad, 0, 0.0);
                let blur_prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                    rect: quad,
                    clip_rect: clip_arr,
                    color_rgba: GpuPrimitiveInstance::pack_color_rgba8(COLOR_WHITE),
                    aux_color_rgba: 0,
                    uv_rect: blur_uv,
                    radii_border: [
                        GpuPrimitiveInstance::pack_u16_q4(radii_px[0].min(radius_cap)),
                        GpuPrimitiveInstance::pack_u16_q4(radii_px[1].min(radius_cap)),
                        GpuPrimitiveInstance::pack_u16_q4(radii_px[2].min(radius_cap)),
                        GpuPrimitiveInstance::pack_u16_q4(radii_px[3].min(radius_cap)),
                    ],
                    kind_flags: GpuPrimitiveInstance::pack_kind_flags(
                        PrimKind::BackdropBlur,
                        0,
                        0,
                        pass_layer_id,
                    ),
                    extra_param: GpuPrimitiveInstance::pack_f16x2(phys_blur, 0.0),
                }
                .with_rounded_clip_bits(active_rounded_bits);
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    blur_prim,
                    active_clip,
                    phys_w,
                    phys_h,
                );
                active_layer_id = active_layer_id.saturating_add(1);
            }
            DrawCommand::TextRun { rect, text, style } => {
                if text.is_empty()
                    || active_clip.get_width() <= 0.0
                    || active_clip.get_height() <= 0.0
                {
                    continue;
                }
                if let Some(atlas) = glyph_atlas.as_deref_mut() {
                    let phys_font_px: f32 = (style.get_font_size() * scale).max(6.0);
                    let wrap_w: Option<f32> = if matches!(
                        style.get_overflow(),
                        TextOverflow::Wrap | TextOverflow::Ellipsis
                    ) {
                        Some(rect.get_width().max(1.0))
                    } else {
                        None
                    };
                    let use_native_metrics: bool = font_provider
                        .is_some_and(|fp: &NativeSystemFont| !fp.get_deterministic_only());
                    let (meas, space_adv_phys, tab_adv_phys): (TextLayoutResult, f32, f32) =
                        with_native_text_metrics(use_native_metrics, scale, || {
                            (
                                DeterministicTextMeasurer.measure(text, *style, wrap_w),
                                measure_effective_glyph_advance_phys(' ', *style, scale),
                                measure_effective_glyph_advance_phys('\t', *style, scale),
                            )
                        });
                    let line_h: f32 = meas.get_line_height_px() * scale;
                    let letter_sp: f32 = style.get_letter_spacing() * scale;
                    let rect_w_px: f32 = rect.get_width() * scale;
                    let color_rgba: u32 = GpuPrimitiveInstance::pack_color_rgba8(style.get_color());
                    let color_emoji_tint_u32: u32 = GpuPrimitiveInstance::pack_color_rgba8(
                        Color::rgba(255, 255, 255, style.get_color().get_alpha()),
                    );
                    let alpha_kind_flags: u32 = GpuPrimitiveInstance::pack_kind_flags(
                        PrimKind::GlyphAlpha8,
                        0,
                        0,
                        active_layer_id,
                    );
                    let img_kind_flags: u32 = GpuPrimitiveInstance::pack_kind_flags(
                        PrimKind::ImageTexture,
                        1,
                        0,
                        active_layer_id,
                    );
                    let size_tenths: u16 = (phys_font_px.clamp(6.0, 6553.0) * 10.0 + 0.5) as u16;
                    let style_sig: u32 = GlyphAtlas::pack_style_sig(
                        size_tenths,
                        style.get_weight().is_bold(),
                        style.get_family(),
                        style.get_italic(),
                    );
                    let det_fallback: NativeSystemFont = NativeSystemFont::deterministic();
                    let active_provider: &dyn SystemFontProvider = match font_provider {
                        Some(fp) => fp,
                        None => &det_fallback,
                    };
                    for (line_idx, line) in meas.get_lines().iter().enumerate() {
                        line_glyphs.clear();
                        let mut line_w_px: f32 = 0.0;
                        let line_str: &str = line.get_text().as_str();
                        let mut byte_idx: usize = 0;
                        let use_visual: bool = text_has_bidi_or_complex(line_str);
                        if use_visual {
                            with_native_text_metrics(use_native_metrics, scale, || {
                                fill_visual_line_clusters(line_str, *style, &mut *visual_clusters);
                            });
                        }
                        let mut visual_idx: usize = 0;
                        while if use_visual {
                            visual_idx < visual_clusters.len()
                        } else {
                            byte_idx < line_str.len()
                        } {
                            let (cluster, is_rtl, shaped_adv_phys): (&str, bool, Option<f32>) =
                                if use_visual {
                                    let (bs, be, _, _, rtl_flag, log_adv): (
                                        usize,
                                        usize,
                                        usize,
                                        usize,
                                        bool,
                                        f32,
                                    ) = visual_clusters[visual_idx];
                                    visual_idx += 1;
                                    (&line_str[bs..be], rtl_flag, Some(log_adv * scale))
                                } else {
                                    let next_idx: usize =
                                        next_grapheme_boundary(line_str, byte_idx);
                                    let slice: &str = &line_str[byte_idx..next_idx];
                                    byte_idx = next_idx;
                                    (slice, false, None)
                                };
                            if cluster == " " || cluster == "\t" {
                                let sp_adv: f32 = shaped_adv_phys.unwrap_or_else(|| {
                                    if cluster == "\t" {
                                        tab_adv_phys
                                    } else {
                                        space_adv_phys
                                    }
                                });
                                line_glyphs.push((None, None, 0, 0, sp_adv, 0, 0));
                                line_w_px += sp_adv;
                                continue;
                            }
                            let Some(first_ch) = cluster.chars().next() else {
                                continue;
                            };
                            let is_single_scalar: bool = cluster.len() == first_ch.len_utf8();
                            if is_single_scalar
                                && is_zero_width_or_combining(first_ch)
                                && !is_emoji_modifier(first_ch)
                            {
                                continue;
                            }
                            let draw_ch: char = if is_single_scalar && is_rtl {
                                bidi_mirror_char(first_ch)
                            } else {
                                first_ch
                            };
                            let (slot, single_key_opt): (u32, Option<GlyphKey>) =
                                if is_single_scalar {
                                    let key: GlyphKey =
                                        GlyphKey::from_text_style(draw_ch, phys_font_px, *style);
                                    let scalar_slot: u32 =
                                        atlas.get_or_rasterize_slot_with(key, active_provider);
                                    (scalar_slot, Some(key))
                                } else {
                                    let cluster_slot: u32 = atlas
                                        .get_or_rasterize_cluster_slot_with(
                                            cluster,
                                            phys_font_px,
                                            *style,
                                            active_provider,
                                        );
                                    (cluster_slot, None)
                                };
                            let raster: &RasterizedGlyph = atlas.glyph_by_slot(slot);
                            if raster.advance_px() <= 0.0 && raster.get_width() == 0 {
                                continue;
                            }
                            let gw: u32 = raster.get_width();
                            let gh: u32 = raster.get_height();
                            let adv: f32 = shaped_adv_phys
                                .filter(|&val: &f32| val > 0.0)
                                .unwrap_or_else(|| raster.advance_px().max(1.0) + letter_sp);
                            let bearing_x: i16 = raster.get_bearing_x();
                            if (raster.is_color_rgba() || single_key_opt.is_none())
                                && gw > 0
                                && gh > 0
                            {
                                let is_color: bool = raster.is_color_rgba();
                                let cache_key: (u64, u64) = glyph_image_atlas_cache_key(
                                    slot,
                                    style_sig,
                                    is_color,
                                    (gw, gh),
                                    cluster,
                                );
                                let c_idx: usize = match cluster_image_map.get(&cache_key).copied()
                                {
                                    Some(existing_idx) => existing_idx,
                                    None => {
                                        let start_off: usize = cluster_rgba_pool.len();
                                        if is_color {
                                            cluster_rgba_pool.extend_from_slice(
                                                raster.get_coverage().as_slice(),
                                            );
                                        } else {
                                            let cov: &[u8] = raster.get_coverage().as_slice();
                                            cluster_rgba_pool.reserve(cov.len().saturating_mul(4));
                                            for &alpha_b in cov.iter() {
                                                cluster_rgba_pool
                                                    .extend_from_slice(&[255, 255, 255, alpha_b]);
                                            }
                                        }
                                        let end_off: usize = cluster_rgba_pool.len();
                                        let next_c_idx: usize = cluster_metas.len();
                                        cluster_metas.push((gw, gh, start_off, end_off));
                                        let _: Option<usize> =
                                            cluster_image_map.insert(cache_key, next_c_idx);
                                        next_c_idx
                                    }
                                };
                                line_glyphs.push((
                                    None,
                                    Some((c_idx, is_color)),
                                    gw,
                                    gh,
                                    adv,
                                    bearing_x,
                                    raster.get_baseline_y(),
                                ));
                            } else {
                                if let Some(key) = single_key_opt {
                                    let _: GpuGlyphPlacement =
                                        r8_glyph_atlas.insert_or_get(key, raster);
                                }
                                line_glyphs.push((
                                    single_key_opt,
                                    None,
                                    gw,
                                    gh,
                                    adv,
                                    bearing_x,
                                    raster.get_baseline_y(),
                                ));
                            }
                            line_w_px += adv;
                        }
                        let align_offset: f32 = match style.get_align() {
                            TextAlign::Center => ((rect_w_px - line_w_px) * 0.5).max(0.0),
                            TextAlign::Right => (rect_w_px - line_w_px).max(0.0),
                            TextAlign::Left => 0.0,
                        };
                        let base_y: f32 = rect.get_y() * scale + (line_idx as f32) * line_h;
                        let mut pen_x: f32 = rect.get_x() * scale + align_offset;
                        for &(key_opt, cluster_opt, gw, gh, adv, bearing_x, baseline_y) in
                            line_glyphs.iter()
                        {
                            if gw > 0 && gh > 0 {
                                let y_off: f32 = glyph_baseline_v_offset(
                                    line_h,
                                    style.get_font_size() * scale,
                                    gh as f32,
                                    baseline_y,
                                );
                                let prim_idx: usize = primitives.len();
                                if let Some((c_idx, is_color)) = cluster_opt {
                                    let prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                                        rect: [
                                            (pen_x + (bearing_x as f32)).round(),
                                            (base_y + y_off).round(),
                                            gw as f32,
                                            gh as f32,
                                        ],
                                        clip_rect: clip_arr,
                                        color_rgba: if is_color {
                                            color_emoji_tint_u32
                                        } else {
                                            color_rgba
                                        },
                                        aux_color_rgba: 0,
                                        uv_rect: [0, 0, 0, 0],
                                        radii_border: [0; 4],
                                        kind_flags: img_kind_flags,
                                        extra_param: 0,
                                    };
                                    push_direct_gpu_primitive(
                                        &mut primitives,
                                        &mut draw_ranges,
                                        prim,
                                        active_clip,
                                        phys_w,
                                        phys_h,
                                    );
                                    if primitives.len() > prim_idx {
                                        cluster_image_fixups.push((prim_idx, c_idx));
                                    }
                                } else if let Some(key) = key_opt {
                                    let prim: GpuPrimitiveInstance = GpuPrimitiveInstance {
                                        rect: [
                                            (pen_x + (bearing_x as f32)).round(),
                                            (base_y + y_off).round(),
                                            gw as f32,
                                            gh as f32,
                                        ],
                                        clip_rect: clip_arr,
                                        color_rgba,
                                        aux_color_rgba: 0,
                                        uv_rect: [0, 0, 0, 0],
                                        radii_border: [0; 4],
                                        kind_flags: alpha_kind_flags,
                                        extra_param: 0,
                                    };
                                    push_direct_gpu_primitive(
                                        &mut primitives,
                                        &mut draw_ranges,
                                        prim,
                                        active_clip,
                                        phys_w,
                                        phys_h,
                                    );
                                    if primitives.len() > prim_idx {
                                        glyph_fixups.push((prim_idx, key));
                                    }
                                }
                            }
                            pen_x += adv;
                        }
                    }
                } else {
                    let queue_entry: GpuQuadInstance = GpuQuadInstance {
                        rect: [
                            rect.get_x() * scale,
                            rect.get_y() * scale,
                            rect.get_width() * scale,
                            rect.get_height() * scale,
                        ],
                        clip: clip_arr,
                        color: style.get_color().to_f32_array(),
                        secondary_color: [0.0; 4],
                        radii: [0.0; 4],
                        stroke_or_blur: style.get_font_size() * scale,
                        angle_rad: 0.0,
                        kind: GpuPrimitiveKind::Glyph as u32,
                        reserved: text.chars().count() as u32,
                    };
                    push_direct_gpu_primitive(
                        &mut primitives,
                        &mut draw_ranges,
                        GpuPrimitiveInstance::from_quad_instance(&queue_entry, 0, active_layer_id),
                        active_clip,
                        phys_w,
                        phys_h,
                    );
                }
            }
            DrawCommand::TextCaret {
                text_rect,
                content_rect,
                text,
                style,
                caret_height,
                color,
                multiline,
            } => {
                if active_clip.get_width() <= 0.0 || active_clip.get_height() <= 0.0 {
                    continue;
                }
                let use_native_metrics: bool =
                    font_provider.is_some_and(|fp: &NativeSystemFont| !fp.get_deterministic_only());
                let meas: TextLayoutResult =
                    with_native_text_metrics(use_native_metrics, scale, || {
                        DeterministicTextMeasurer.measure(
                            text,
                            *style,
                            if *multiline {
                                Some(text_rect.get_width().max(1.0))
                            } else {
                                None
                            },
                        )
                    });
                let layout_tail: Option<(&str, usize, f32)> =
                    meas.get_lines().last().map(|line: &TextLine| {
                        (
                            line.get_text().as_str(),
                            meas.get_lines().len(),
                            meas.get_line_height_px(),
                        )
                    });
                let caret_quad: [f32; 4] = GpuPrimitiveInstance::compute_text_caret_quad(
                    text,
                    layout_tail,
                    (*text_rect, *content_rect),
                    *style,
                    (*caret_height, scale, *multiline),
                    glyph_atlas.as_deref_mut(),
                    font_provider,
                );
                let query_val_primary: GpuQuadInstance = GpuQuadInstance {
                    rect: caret_quad,
                    clip: clip_arr,
                    color: color.to_f32_array(),
                    secondary_color: [0.0; 4],
                    radii: [0.5 * scale; 4],
                    stroke_or_blur: 0.0,
                    angle_rad: 0.0,
                    kind: GpuPrimitiveKind::RoundedRect as u32,
                    reserved: 0,
                };
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(
                        &query_val_primary,
                        0,
                        active_layer_id,
                    ),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::Image {
                rect,
                buffer,
                radius,
                opacity,
            } => {
                let eff_op: f32 = opacity.clamp(0.0, 1.0);
                if eff_op <= 0.001 {
                    continue;
                }
                let snapped: Rect = snap_physical_rect(*rect, scale);
                let img_w: u32 = buffer.get_width();
                let img_h: u32 = buffer.get_height();
                if img_w == 0
                    || img_h == 0
                    || snapped.get_width() <= 0.0
                    || snapped.get_height() <= 0.0
                {
                    continue;
                }
                let img_idx: usize = image_entries.len();
                image_entries.push(DirectGpuImageSlice {
                    src_w: img_w,
                    src_h: img_h,
                    pixels: buffer.get_pixels(),
                    crop: PixelDirtyRect::new(0, 0, img_w, img_h),
                });
                let query_val_secondary: GpuQuadInstance = GpuQuadInstance {
                    rect: [
                        snapped.get_x(),
                        snapped.get_y(),
                        snapped.get_width(),
                        snapped.get_height(),
                    ],
                    clip: clip_arr,
                    color: [1.0, 1.0, 1.0, eff_op],
                    secondary_color: [0.0; 4],
                    radii: [
                        radius.get_top_left() * scale,
                        radius.get_top_right() * scale,
                        radius.get_bottom_right() * scale,
                        radius.get_bottom_left() * scale,
                    ],
                    stroke_or_blur: 0.0,
                    angle_rad: 0.0,
                    kind: GpuPrimitiveKind::TexturedQuad as u32,
                    reserved: 0,
                };
                let prim_idx: usize = primitives.len();
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(
                        &query_val_secondary,
                        0,
                        active_layer_id,
                    ),
                    active_clip,
                    phys_w,
                    phys_h,
                );
                image_fixups.push((prim_idx, img_idx));
            }
            DrawCommand::SharedImage {
                rect,
                width,
                height,
                pixels,
                radius,
                opacity,
            } => {
                let eff_op: f32 = opacity.clamp(0.0, 1.0);
                if eff_op <= 0.001 {
                    continue;
                }
                let snapped: Rect = snap_physical_rect(*rect, scale);
                if *width == 0
                    || *height == 0
                    || snapped.get_width() <= 0.0
                    || snapped.get_height() <= 0.0
                {
                    continue;
                }
                let img_idx: usize = image_entries.len();
                image_entries.push(DirectGpuImageSlice {
                    src_w: *width,
                    src_h: *height,
                    pixels: pixels.as_slice(),
                    crop: PixelDirtyRect::new(0, 0, *width, *height),
                });
                let query_val_next: GpuQuadInstance = GpuQuadInstance {
                    rect: [
                        snapped.get_x(),
                        snapped.get_y(),
                        snapped.get_width(),
                        snapped.get_height(),
                    ],
                    clip: clip_arr,
                    color: [1.0, 1.0, 1.0, eff_op],
                    secondary_color: [0.0; 4],
                    radii: [
                        radius.get_top_left() * scale,
                        radius.get_top_right() * scale,
                        radius.get_bottom_right() * scale,
                        radius.get_bottom_left() * scale,
                    ],
                    stroke_or_blur: 0.0,
                    angle_rad: 0.0,
                    kind: GpuPrimitiveKind::TexturedQuad as u32,
                    reserved: 0,
                };
                let prim_idx: usize = primitives.len();
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&query_val_next, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
                image_fixups.push((prim_idx, img_idx));
            }
            DrawCommand::SpriteRegion {
                rect,
                buffer,
                src_rect,
                tint,
            } => {
                let snapped: Rect = snap_physical_rect(*rect, scale);
                let img_w: u32 = buffer.get_width();
                let img_h: u32 = buffer.get_height();
                let sx: u32 = (src_rect.get_x().max(0.0).floor() as u32).min(img_w);
                let sy: u32 = (src_rect.get_y().max(0.0).floor() as u32).min(img_h);
                let stroke_width: u32 =
                    (src_rect.get_width().max(1.0).ceil() as u32).min(img_w.saturating_sub(sx));
                let sh: u32 =
                    (src_rect.get_height().max(1.0).ceil() as u32).min(img_h.saturating_sub(sy));
                if stroke_width == 0
                    || sh == 0
                    || snapped.get_width() <= 0.0
                    || snapped.get_height() <= 0.0
                {
                    continue;
                }
                let img_idx: usize = image_entries.len();
                image_entries.push(DirectGpuImageSlice {
                    src_w: img_w,
                    src_h: img_h,
                    pixels: buffer.get_pixels(),
                    crop: PixelDirtyRect::new(sx, sy, stroke_width, sh),
                });
                let query_val_alt: GpuQuadInstance = GpuQuadInstance {
                    rect: [
                        snapped.get_x(),
                        snapped.get_y(),
                        snapped.get_width(),
                        snapped.get_height(),
                    ],
                    clip: clip_arr,
                    color: tint.to_f32_array(),
                    secondary_color: [0.0; 4],
                    radii: [0.0; 4],
                    stroke_or_blur: 0.0,
                    angle_rad: 0.0,
                    kind: GpuPrimitiveKind::TexturedQuad as u32,
                    reserved: 1,
                };
                let prim_idx: usize = primitives.len();
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&query_val_alt, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
                image_fixups.push((prim_idx, img_idx));
            }
            DrawCommand::ExternalSurface { rect, radius } => {
                let snapped: Rect = snap_physical_rect(*rect, scale);
                if snapped.get_width() <= 0.0 || snapped.get_height() <= 0.0 {
                    continue;
                }
                let ext_quad: GpuQuadInstance = GpuQuadInstance {
                    rect: [
                        snapped.get_x(),
                        snapped.get_y(),
                        snapped.get_width(),
                        snapped.get_height(),
                    ],
                    clip: clip_arr,
                    color: [1.0, 1.0, 1.0, 1.0],
                    secondary_color: [0.0; 4],
                    radii: [
                        radius.get_top_left() * scale,
                        radius.get_top_right() * scale,
                        radius.get_bottom_right() * scale,
                        radius.get_bottom_left() * scale,
                    ],
                    stroke_or_blur: 0.0,
                    angle_rad: 0.0,
                    kind: GpuPrimitiveKind::ExternalSurface as u32,
                    reserved: 0,
                };
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&ext_quad, 3, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::Circle {
                center,
                radius,
                color,
            } => {
                let query_val_inner: GpuQuadInstance =
                    GpuQuadInstance::from_circle(*center, *radius, *color, clip_arr, scale);
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&query_val_inner, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::Line {
                from,
                to,
                color,
                width,
            } => {
                let query_val_local: GpuQuadInstance =
                    GpuQuadInstance::from_line(*from, *to, *color, *width, clip_arr, scale);
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&query_val_local, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
            DrawCommand::DashedLine {
                from,
                to,
                color,
                width,
                dash,
            } => {
                let _: usize = dash.emit_segments(*from, *to, |seg_from: Point, seg_to: Point| {
                    let seg_quad: GpuQuadInstance = GpuQuadInstance::from_line(
                        seg_from, seg_to, *color, *width, clip_arr, scale,
                    );
                    push_direct_gpu_primitive(
                        &mut primitives,
                        &mut draw_ranges,
                        GpuPrimitiveInstance::from_quad_instance(&seg_quad, 0, active_layer_id),
                        active_clip,
                        phys_w,
                        phys_h,
                    );
                });
            }
            DrawCommand::Triangle { p0, p1, p2, color } => {
                let query_val_cur: GpuQuadInstance =
                    GpuQuadInstance::from_triangle(*p0, *p1, *p2, *color, clip_arr, scale);
                push_direct_gpu_primitive(
                    &mut primitives,
                    &mut draw_ranges,
                    GpuPrimitiveInstance::from_quad_instance(&query_val_cur, 0, active_layer_id),
                    active_clip,
                    phys_w,
                    phys_h,
                );
            }
        }
        if active_rounded_bits != 0 && primitives.len() > cmd_prim_start {
            for prim_item in primitives[cmd_prim_start..].iter_mut() {
                let quad_rect: [f32; 4] = prim_item.get_rect();
                let safe_non_empty: bool =
                    safe_inner_clip.get_width() > 0.0 && safe_inner_clip.get_height() > 0.0;
                let inside_safe: bool = safe_non_empty
                    && quad_rect[0] >= safe_inner_clip.get_x()
                    && quad_rect[1] >= safe_inner_clip.get_y()
                    && (quad_rect[0] + quad_rect[2]) <= safe_inner_clip.right()
                    && (quad_rect[1] + quad_rect[3]) <= safe_inner_clip.bottom();
                if !inside_safe {
                    *prim_item = prim_item.with_rounded_clip_bits(active_rounded_bits);
                }
            }
        }
    }
    let mut glyph_r8_atlas: Option<DirectGpuAtlasUpload> = None;
    if let Some(atlas) = glyph_atlas.as_deref()
        && !atlas.is_empty()
    {
        let atlas_rev: u64 = atlas.get_revision();
        let atlas_len: usize = atlas.len();
        let atlas_addr: usize = (atlas as *const GlyphAtlas) as usize;
        if glyph_fixups.is_empty() && atlas_rev != last_glyph_revision {
            let _: usize = r8_glyph_atlas.sync_from_glyph_atlas(atlas);
        }
        for &(prim_idx, key) in glyph_fixups.iter() {
            if let Some(placement) = r8_glyph_atlas.placement(key) {
                primitives[prim_idx].set_uv_rect(placement.get_uv_rect());
            } else if let Some(glyph) = atlas.lookup(key) {
                let placement: GpuGlyphPlacement = r8_glyph_atlas.insert_or_get(key, glyph);
                primitives[prim_idx].set_uv_rect(placement.get_uv_rect());
            }
        }
        let r8_grew_or_reset: bool = r8_glyph_atlas.get_height() != prev_r8_h
            || r8_glyph_atlas.get_shelf_reset_epoch() != prev_r8_epoch;
        if atlas_rev != last_glyph_revision || last_glyph_revision == 0 || r8_grew_or_reset {
            if r8_glyph_atlas.get_placements().is_empty() {
                let _: usize = r8_glyph_atlas.sync_from_glyph_atlas(atlas);
            }
            glyph_r8_atlas = Some(DirectGpuAtlasUpload {
                width: r8_glyph_atlas.get_width(),
                height: r8_glyph_atlas.get_height(),
                revision: atlas_rev,
                pixels: r8_glyph_atlas.get_pixels().clone(),
            });
        }
        scratch.last_glyph_atlas_addr = atlas_addr;
        scratch.last_glyph_atlas_rev = atlas_rev;
        scratch.last_glyph_atlas_len = atlas_len;
    }
    let cluster_base_idx: usize = image_entries.len();
    for &(cw, ch, start_off, end_off) in scratch.cluster_metas.iter() {
        if let Some(rgba_slice) = scratch.cluster_rgba_pool.get(start_off..end_off) {
            image_entries.push(DirectGpuImageSlice {
                src_w: cw,
                src_h: ch,
                pixels: rgba_slice,
                crop: PixelDirtyRect::new(0, 0, cw, ch),
            });
        }
    }
    for &(prim_idx, c_idx) in scratch.cluster_image_fixups.iter() {
        scratch
            .image_fixups
            .push((prim_idx, cluster_base_idx + c_idx));
    }
    let image_rgba8_atlas: Option<DirectGpuAtlasUpload> = if image_entries.is_empty() {
        None
    } else {
        let dl_hash: u64 = display_list.fast_hash();
        let img_fp: u64 = fingerprint_direct_gpu_image_slices(&image_entries, dl_hash);
        if img_fp == scratch.cached_image_fingerprint
            && image_entries.len() == scratch.cached_image_uvs.len()
            && scratch.cached_image_width > 0
            && scratch.cached_image_height > 0
        {
            for &(prim_idx, img_idx) in scratch.image_fixups.iter() {
                if let Some(&uv) = scratch.cached_image_uvs.get(img_idx) {
                    primitives[prim_idx].set_uv_rect(uv);
                }
            }
            Some(DirectGpuAtlasUpload {
                width: scratch.cached_image_width,
                height: scratch.cached_image_height,
                revision: scratch.cached_image_revision,
                pixels: scratch.cached_image_pixels.clone(),
            })
        } else {
            let (packed_opt, img_uvs): (Option<DirectGpuAtlasUpload>, Vec<[u16; 4]>) =
                pack_frame_image_atlas(&image_entries, dl_hash);
            for &(prim_idx, img_idx) in scratch.image_fixups.iter() {
                if let Some(&uv) = img_uvs.get(img_idx) {
                    primitives[prim_idx].set_uv_rect(uv);
                }
            }
            if let Some(ref packed) = packed_opt {
                scratch.cached_image_fingerprint = img_fp;
                scratch.cached_image_width = packed.get_width();
                scratch.cached_image_height = packed.get_height();
                scratch.cached_image_revision = packed.get_revision();
                scratch.cached_image_uvs = img_uvs;
                scratch.cached_image_pixels.clear();
                scratch
                    .cached_image_pixels
                    .extend_from_slice(packed.get_pixels().as_slice());
            } else {
                scratch.cached_image_fingerprint = 0;
                scratch.cached_image_width = 0;
                scratch.cached_image_height = 0;
                scratch.cached_image_uvs.clear();
                scratch.cached_image_pixels.clear();
            }
            packed_opt
        }
    };
    let glyph_bytes: usize = glyph_r8_atlas
        .as_ref()
        .map(|alpha_val: &DirectGpuAtlasUpload| alpha_val.get_pixels().len())
        .unwrap_or(0);
    let image_bytes: usize = image_rgba8_atlas
        .as_ref()
        .map(|first_val: &DirectGpuAtlasUpload| first_val.get_pixels().len())
        .unwrap_or(0);
    let instance_upload_bytes: usize = primitives
        .len()
        .saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES)
        .saturating_add(glyph_bytes)
        .saturating_add(image_bytes);
    DirectGpuFrameBatch {
        viewport_width: phys_w,
        viewport_height: phys_h,
        clear_rgba,
        primitives,
        draw_ranges,
        backdrop_blurs,
        glyph_r8_atlas,
        image_rgba8_atlas,
        instance_upload_bytes,
        cpu_mirror_active: false,
        upload_strategy: MobileUploadStrategy::DirectGpu,
    }
}

/// Compiles a complete `DisplayList` directly into a zero-CPU-mirror `DirectGpuFrameBatch` with resident R8 glyph atlas and cached RGBA8 image sheet uploads for Android GLES 3.0, HarmonyOS, and iOS Metal.
///
/// # Arguments
///
/// - `&DisplayList` - Scene draw command stream for the current frame.
/// - `Option<&mut GlyphAtlas>` - Shared glyph atlas used to rasterize and pack `PrimKind::GlyphAlpha8` quads.
/// - `Option<&NativeSystemFont>` - Optional native OS font provider for glyph rasterization.
/// - `u64` - Previously uploaded glyph atlas revision (`0` forces initial upload).
///
/// # Returns
///
/// - `DirectGpuFrameBatch` - Self-contained direct-GPU primitive, range, blur, and atlas payload (`cpu_mirror_active = false`).
#[must_use]
pub(crate) fn compile_display_list_direct_gpu_batch(
    display_list: &DisplayList,
    glyph_atlas: Option<&mut GlyphAtlas>,
    font_provider: Option<&NativeSystemFont>,
    last_glyph_revision: u64,
) -> DirectGpuFrameBatch {
    thread_local! {
        static DIRECT_GPU_COMPILER_SCRATCH: RefCell<DirectGpuCompilerScratch> =
            RefCell::new(DirectGpuCompilerScratch::default());
    }
    let mut glyph_atlas_opt: Option<&mut GlyphAtlas> = glyph_atlas;
    let compiled_opt: Option<DirectGpuFrameBatch> = DIRECT_GPU_COMPILER_SCRATCH
        .try_with(|cell: &RefCell<DirectGpuCompilerScratch>| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                Some(compile_display_list_direct_gpu_batch_with_scratch(
                    display_list,
                    glyph_atlas_opt.take(),
                    font_provider,
                    last_glyph_revision,
                    &mut guard,
                ))
            } else {
                None
            }
        })
        .ok()
        .flatten();
    if let Some(batch) = compiled_opt {
        batch
    } else {
        let mut local_scratch: DirectGpuCompilerScratch = DirectGpuCompilerScratch::default();
        compile_display_list_direct_gpu_batch_with_scratch(
            display_list,
            glyph_atlas_opt,
            font_provider,
            last_glyph_revision,
            &mut local_scratch,
        )
    }
}

/// Returns the preferred native hardware `GraphicsBackend` for the active compilation target.
///
/// # Returns
///
/// - `GraphicsBackend` - Host-native GPU graphics backend (`Metal`, `Direct3D12`, `Vulkan`, `WebGl2`, or `Headless`).
#[must_use]
pub(crate) const fn default_native_gpu_backend() -> GraphicsBackend {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        GraphicsBackend::Metal
    }
    #[cfg(target_os = "windows")]
    {
        GraphicsBackend::Direct3D12
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        GraphicsBackend::Vulkan
    }
    #[cfg(target_arch = "wasm32")]
    {
        GraphicsBackend::WebGl2
    }
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "windows")))]
    #[cfg(not(any(target_os = "linux", target_os = "android", target_arch = "wasm32")))]
    {
        GraphicsBackend::Headless
    }
}

/// Computes a deterministic 64-bit FNV-1a cache digest over a shader program's source pair and target GPU device label.
///
/// # Arguments
///
/// - `&str` - Probed GPU adapter or fallback device label.
/// - `&str` - Primary shader source string.
/// - `&str` - Optional secondary fragment shader source string.
///
/// # Returns
///
/// - `u64` - Deterministic 64-bit FNV-1a content key.
#[must_use]
pub(crate) fn shader_program_cache_hash(
    device_name: &str,
    primary_src: &str,
    secondary_src: &str,
) -> u64 {
    let mut hash: u64 = FNV1A_OFFSET_BASIS;
    for chunk in [
        device_name.as_bytes(),
        primary_src.as_bytes(),
        secondary_src.as_bytes(),
    ]
    .iter()
    {
        for &byte in chunk.iter() {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(FNV1A_PRIME);
        }
    }
    hash
}

/// Executes cold shader pipeline precompilation and optical LUT warm-up for `backend` without consulting the outer report cache.
///
/// # Arguments
///
/// - `GraphicsBackend` - Graphics API backend to precompile shaders for.
///
/// # Returns
///
/// - `ShaderPrecompileReport` - Measured compilation telemetry across all built-in shader programs.
fn run_shader_precompile_uncached(backend: GraphicsBackend) -> ShaderPrecompileReport {
    #[cfg(not(target_arch = "wasm32"))]
    let total_start: Instant = Instant::now();
    let _: Vec<u8> = build_aces_srgb_lut();
    let lang_label: &str = ShaderProgramId::language_for_backend(backend);
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    if backend == GraphicsBackend::Metal {
        let cached: &MetalSharedPipelineCache = init_apple_metal_shared_cache(backend);
        let scene3d: &MetalScene3dPipelineCache = init_apple_metal_scene_3d_cache(backend);
        let device_name: String = cached.adapter.get_device_name().clone();
        let hardware_gpu: bool = cached.adapter.get_hardware_verified();
        let archive_enabled: bool = cached.binary_archive_enabled;
        let archive_hit: bool = cached.binary_archive_hit && scene3d.binary_archive_hit;
        let handles_and_us: [(ShaderProgramId, usize, u64); 4] = [
            (
                ShaderProgramId::UiUber,
                cached.pipeline,
                cached.ui_compile_us,
            ),
            (
                ShaderProgramId::BackdropBlur,
                if cached.blur_pipeline != 0 && cached.blur_up_pipeline != 0 {
                    cached.blur_pipeline
                } else {
                    0
                },
                cached.blur_compile_us,
            ),
            (
                ShaderProgramId::Engine3dPbr,
                scene3d.engine3d_pipeline,
                scene3d.engine3d_compile_us,
            ),
            (
                ShaderProgramId::FluidOceanOptical,
                scene3d.ocean_pipeline,
                scene3d.ocean_compile_us,
            ),
        ];
        let mut entries: Vec<ShaderProgramCacheEntry> = Vec::with_capacity(handles_and_us.len());
        let mut ready_count: usize = 0;
        let mut hw_compiled: usize = 0;
        for (program, pso_handle, compile_us) in handles_and_us {
            let (src_a, src_b): (&str, &str) = program.source_pair(backend);
            let src_bytes: usize = src_a.len().saturating_add(src_b.len());
            let src_hash: u64 = shader_program_cache_hash(&device_name, src_a, src_b);
            let state: ShaderCompileState = if pso_handle != 0 {
                hw_compiled += 1;
                ready_count += 1;
                if archive_hit {
                    ShaderCompileState::LoadedFromBinaryArchive
                } else {
                    ShaderCompileState::CompiledHardware
                }
            } else if !src_a.is_empty() {
                ready_count += 1;
                ShaderCompileState::ValidatedFallback
            } else {
                ShaderCompileState::Failed
            };
            entries.push(ShaderProgramCacheEntry {
                program,
                name: program.label().to_string(),
                language: lang_label.to_string(),
                state,
                source_hash: src_hash,
                source_bytes: src_bytes,
                compile_time_us: compile_us,
                pipeline_ready: state.is_ready(),
            });
        }
        let elapsed_us: u64 = total_start.elapsed().as_micros() as u64;
        let cold_us: u64 = cached
            .total_compile_us
            .saturating_add(scene3d.total_compile_us)
            .max(elapsed_us);
        return ShaderPrecompileReport {
            backend,
            device_name,
            hardware_gpu,
            binary_archive_enabled: archive_enabled,
            binary_archive_hit: archive_hit,
            cache_hit: false,
            total_programs: entries.len(),
            ready_programs: ready_count,
            hardware_compiled_programs: hw_compiled,
            cold_compile_us: cold_us,
            last_call_us: elapsed_us,
            entries,
        };
    }
    let probed: NativeGpuProbeOutput = probe_native_gpu_full(backend);
    let device_name: String = probed.adapter.get_device_name().clone();
    let hardware_gpu: bool = probed.adapter.get_hardware_verified();
    let hw_shader_ok: bool = probed.adapter.get_shader_compiled();
    let has_compiled_pso: bool = probed.device_handle != 0 && probed.pipeline_handle != 0;
    for handle in probed.scene_pbr_pipelines.iter() {
        release_native_gpu_object(*handle);
    }
    release_native_gpu_object(probed.dummy_r8_tex);
    release_native_gpu_object(probed.dummy_rgba8_tex);
    release_native_gpu_object(probed.ocean_pipeline_handle);
    release_native_gpu_object(probed.engine3d_pipeline_handle);
    release_native_gpu_object(probed.blur_up_pipeline_handle);
    release_native_gpu_object(probed.blur_pipeline_handle);
    release_native_gpu_object(probed.pipeline_handle);
    release_native_gpu_handles(
        probed.device_handle,
        probed.queue_handle,
        probed.library_handle,
    );
    let programs: [ShaderProgramId; 4] = ShaderProgramId::all();
    let mut entries: Vec<ShaderProgramCacheEntry> = Vec::with_capacity(programs.len());
    let mut ready_count: usize = 0;
    let mut hw_compiled: usize = 0;
    for program in programs {
        #[cfg(not(target_arch = "wasm32"))]
        let item_start: Instant = Instant::now();
        let (src_a, src_b): (&str, &str) = program.source_pair(backend);
        let src_bytes: usize = src_a.len().saturating_add(src_b.len());
        let src_hash: u64 = shader_program_cache_hash(&device_name, src_a, src_b);
        let is_valid: bool = !src_a.is_empty();
        let state: ShaderCompileState =
            if has_compiled_pso && hardware_gpu && hw_shader_ok && is_valid {
                hw_compiled += 1;
                ready_count += 1;
                ShaderCompileState::CompiledHardware
            } else if is_valid {
                ready_count += 1;
                ShaderCompileState::ValidatedFallback
            } else {
                ShaderCompileState::Failed
            };
        #[cfg(not(target_arch = "wasm32"))]
        let item_us: u64 = item_start.elapsed().as_micros() as u64;
        #[cfg(target_arch = "wasm32")]
        let item_us: u64 = 0;
        entries.push(ShaderProgramCacheEntry {
            program,
            name: program.label().to_string(),
            language: lang_label.to_string(),
            state,
            source_hash: src_hash,
            source_bytes: src_bytes,
            compile_time_us: item_us,
            pipeline_ready: state.is_ready(),
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    let elapsed_us: u64 = total_start.elapsed().as_micros() as u64;
    #[cfg(target_arch = "wasm32")]
    let elapsed_us: u64 = 0;
    ShaderPrecompileReport {
        backend,
        device_name,
        hardware_gpu,
        binary_archive_enabled: false,
        binary_archive_hit: false,
        cache_hit: false,
        total_programs: entries.len(),
        ready_programs: ready_count,
        hardware_compiled_programs: hw_compiled,
        cold_compile_us: elapsed_us,
        last_call_us: elapsed_us,
        entries,
    }
}

/// Precompiles all built-in GPU shader programs (`UiUber`, `BackdropBlur`, `Engine3dPbr`, `FluidOceanOptical`) and warms optical LUTs for `backend`, returning cached results in `< 5 us` on subsequent calls.
///
/// # Arguments
///
/// - `GraphicsBackend` - Target graphics backend (`default_native_gpu_backend()` for active OS hardware).
///
/// # Returns
///
/// - `ShaderPrecompileReport` - Detailed precompilation status, cache-hit flag, and cold vs warm timing telemetry.
#[must_use]
pub(crate) fn precompile_shaders(backend: GraphicsBackend) -> ShaderPrecompileReport {
    #[cfg(any(all(unix, not(target_os = "watchos")), windows))]
    {
        let call_start: Instant = Instant::now();
        let cache_lock: &RwLock<BTreeMap<GraphicsBackend, ShaderPrecompileReport>> =
            &SHADER_PRECOMPILE_CACHE;
        if let Some(guard) = safe_rwlock_read(cache_lock)
            && let Some(existing) = guard.get(&backend)
        {
            let mut hit_report: ShaderPrecompileReport = existing.clone();
            hit_report.set_cache_hit(true);
            hit_report.set_last_call_us(call_start.elapsed().as_micros() as u64);
            return hit_report;
        }
        let fresh: ShaderPrecompileReport = run_shader_precompile_uncached(backend);
        if let Some(mut guard) = safe_rwlock_write(cache_lock) {
            let _: Option<ShaderPrecompileReport> = guard.insert(backend, fresh.clone());
        }
        fresh
    }
    #[cfg(not(any(all(unix, not(target_os = "watchos")), windows)))]
    {
        run_shader_precompile_uncached(backend)
    }
}

/// Launches non-blocking background-thread GPU shader precompilation for `backend` to eliminate 40-180ms cold-start main-thread frame hitches.
///
/// # Arguments
///
/// - `GraphicsBackend` - Target graphics backend to warm on a background worker thread.
pub(crate) fn precompile_shaders_async(backend: GraphicsBackend) {
    #[cfg(any(all(unix, not(target_os = "watchos")), windows))]
    {
        let cache_lock: &RwLock<BTreeMap<GraphicsBackend, ShaderPrecompileReport>> =
            &SHADER_PRECOMPILE_CACHE;
        if let Some(guard) = safe_rwlock_read(cache_lock)
            && guard.contains_key(&backend)
        {
            return;
        }
        if SHADER_PRECOMPILE_IN_FLIGHT
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }
        let spawn_result: io::Result<JoinHandle<()>> = Builder::new()
            .name("euv-shader-precompile".to_string())
            .spawn(move || {
                let _: ShaderPrecompileReport = precompile_shaders(backend);
                SHADER_PRECOMPILE_IN_FLIGHT.store(false, Ordering::Release);
            });
        if spawn_result.is_err() {
            SHADER_PRECOMPILE_IN_FLIGHT.store(false, Ordering::Release);
            let _: ShaderPrecompileReport = precompile_shaders(backend);
        }
    }
    #[cfg(not(any(all(unix, not(target_os = "watchos")), windows)))]
    {
        let _: ShaderPrecompileReport = run_shader_precompile_uncached(backend);
    }
}

/// Returns the latest cached `ShaderPrecompileReport` without triggering compilation if precompilation has not completed yet.
///
/// # Returns
///
/// - `Option<ShaderPrecompileReport>` - Cached precompile report prioritizing the active native GPU backend, or `None`.
#[must_use]
pub(crate) fn shader_precompile_status() -> Option<ShaderPrecompileReport> {
    #[cfg(any(all(unix, not(target_os = "watchos")), windows))]
    {
        let cache_lock: &RwLock<BTreeMap<GraphicsBackend, ShaderPrecompileReport>> =
            &SHADER_PRECOMPILE_CACHE;
        let guard: RwLockReadGuard<'_, BTreeMap<GraphicsBackend, ShaderPrecompileReport>> =
            safe_rwlock_read(cache_lock)?;
        let native_backend: GraphicsBackend = default_native_gpu_backend();
        if let Some(native_report) = guard.get(&native_backend) {
            return Some(native_report.clone());
        }
        guard.values().next().cloned()
    }
    #[cfg(not(any(all(unix, not(target_os = "watchos")), windows)))]
    {
        None
    }
}

/// Returns `true` while an asynchronous background shader precompilation worker thread is actively compiling PSOs.
///
/// # Returns
///
/// - `bool` - `true` when background precompilation is currently in flight.
#[must_use]
pub(crate) fn is_shader_precompile_in_flight() -> bool {
    #[cfg(any(all(unix, not(target_os = "watchos")), windows))]
    {
        SHADER_PRECOMPILE_IN_FLIGHT.load(Ordering::Acquire)
    }
    #[cfg(not(any(all(unix, not(target_os = "watchos")), windows)))]
    {
        false
    }
}
