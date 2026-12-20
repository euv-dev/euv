use super::*;

/// Probed physical GPU adapter and native shader compilation telemetry.
#[derive(Clone, Debug, Eq, Getter, New, PartialEq)]
pub struct GpuAdapterInfo {
    /// Active graphics backend identifier.
    #[get(type(copy))]
    pub(crate) backend: GraphicsBackend,
    /// Detected physical GPU adapter name (for example `"Apple M3 Max"`).
    pub(crate) device_name: String,
    /// True when a real physical OS GPU device/runtime was successfully initialized.
    #[get(type(copy))]
    pub(crate) hardware_verified: bool,
    /// True when the native UI shader (`MSL`/`HLSL`/`GLSL`/`WGSL`) compiled on the host GPU.
    #[get(type(copy))]
    pub(crate) shader_compiled: bool,
}

/// One hardware-fenced staging buffer slot inside `NativeGpuDriver`'s triple-buffered GPU ring.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub struct NativeGpuRingSlot {
    /// Native OS shared-memory buffer handle (`id<MTLBuffer>` on Apple, `0` when unallocated).
    #[get(type(copy))]
    pub(crate) buffer_handle: usize,
    /// CPU-writable mapped memory address (`[MTLBuffer contents]` on Apple, `0` when unallocated).
    #[get(type(copy))]
    pub(crate) contents_ptr: usize,
    /// Allocated byte capacity of this ring slot buffer.
    #[get(type(copy))]
    pub(crate) capacity_bytes: usize,
    /// Retained in-flight command buffer handle guarding reuse (`id<MTLCommandBuffer>` on Apple).
    #[get(type(copy))]
    pub(crate) in_flight_cmd_buffer: usize,
}

/// Physical OS GPU driver wrapping Metal, D3D12, Vulkan, or WebGL2 with real fenced ring submission and automatic fallback.
#[derive(Debug, Getter)]
pub struct NativeGpuDriver {
    /// Probed physical adapter and shader status.
    pub(crate) adapter: GpuAdapterInfo,
    /// Opaque OS GPU device handle (`id<MTLDevice>` on Apple, `0` when fallback).
    #[get(type(copy))]
    pub(crate) device_handle: usize,
    /// Opaque OS GPU command queue handle (`id<MTLCommandQueue>` on Apple, `0` when fallback).
    #[get(type(copy))]
    pub(crate) queue_handle: usize,
    /// Opaque compiled shader library handle (`id<MTLLibrary>` on Apple, `0` when fallback).
    #[get(type(copy))]
    pub(crate) library_handle: usize,
    /// Opaque compiled uber-shader render pipeline handle (`id<MTLRenderPipelineState>` on Apple).
    #[get(type(copy))]
    pub(crate) pipeline_handle: usize,
    /// Opaque compiled Dual-Kawase `BackdropBlur` downsample pipeline handle (`id<MTLRenderPipelineState>` on Apple).
    #[get(type(copy))]
    pub(crate) blur_pipeline_handle: usize,
    /// Opaque compiled Dual-Kawase `BackdropBlur` upsample pipeline handle (`id<MTLRenderPipelineState>` on Apple).
    #[get(type(copy))]
    pub(crate) blur_up_pipeline_handle: usize,
    /// Opaque precompiled 3D Engine PBR pipeline handle (`id<MTLRenderPipelineState>` on Apple).
    #[get(type(copy))]
    pub(crate) engine3d_pipeline_handle: usize,
    /// Opaque precompiled Fluid Ocean optical pipeline handle (`id<MTLRenderPipelineState>` on Apple).
    #[get(type(copy))]
    pub(crate) ocean_pipeline_handle: usize,
    /// Opaque hardware GPU Ocean scene render pipeline handle (`id<MTLRenderPipelineState>`).
    #[get(type(copy))]
    pub(crate) scene_ocean_pipeline_handle: usize,
    /// Opaque hardware GPU Ocean sky-cloud hemisphere LUT bake pipeline handle (`id<MTLRenderPipelineState>`).
    #[get(type(copy))]
    pub(crate) scene_ocean_sky_pipeline_handle: usize,
    /// Opaque hardware GPU Origami Boat overlay pipeline handle (`id<MTLRenderPipelineState>`).
    #[get(type(copy))]
    pub(crate) scene_boat_pipeline_handle: usize,
    /// Opaque hardware GPU 3D Sky gradient pipeline handle (`id<MTLRenderPipelineState>`).
    #[get(type(copy))]
    pub(crate) scene_3d_sky_pipeline_handle: usize,
    /// Opaque hardware GPU 3D PBR instanced depth-buffered pipeline handle (`id<MTLRenderPipelineState>`).
    #[get(type(copy))]
    pub(crate) scene_3d_mesh_pipeline_handle: usize,
    /// Opaque hardware GPU 3D PBR instanced alpha-blended translucent pipeline handle (`id<MTLRenderPipelineState>`).
    #[get(type(copy))]
    pub(crate) scene_3d_mesh_alpha_pipeline_handle: usize,
    /// Opaque Metal depth-stencil state (`Less`, depth write enabled) for 3D Z-buffered rendering.
    #[get(type(copy))]
    pub(crate) scene_depth_stencil_handle: usize,
    /// Resident offscreen GPU scene color target `MTLTexture` mirror for the active ring slot (`BGRA8Unorm`, bound to UI slot `3`).
    #[get(type(copy))]
    pub(crate) scene_color_texture_handle: usize,
    /// Resident offscreen GPU scene depth target `MTLTexture` mirror for the active ring slot (`Depth32Float`).
    #[get(type(copy))]
    pub(crate) scene_depth_texture_handle: usize,
    /// Triple-buffered offscreen GPU scene color `MTLTexture` handles eliminating cross-frame write-after-read hazards.
    #[get(skip)]
    pub(crate) scene_color_texture_handles: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered offscreen GPU scene depth `MTLTexture` handles paired with `scene_color_texture_handles`.
    #[get(skip)]
    pub(crate) scene_depth_texture_handles: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered `(width, height)` dimensions paired with `scene_color_texture_handles`.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(skip)]
    pub(crate) scene_texture_dims_slots: [(u32, u32); GPU_DRIVER_RING_SLOTS],
    /// Negotiated Metal MSAA sample count (`4` or `1`) for `World3d` and `PbrScene` offscreen geometry passes.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(type(copy))]
    pub(crate) scene_msaa_samples: usize,
    /// Triple-buffered 4x MSAA color `MTLTexture` handles (`MTLStorageModeMemoryless` on Apple Silicon) resolved into `scene_color_texture_handles`.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(skip)]
    pub(crate) scene_msaa_color_texture_handles: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered 4x MSAA depth `MTLTexture` handles paired with `scene_msaa_color_texture_handles`.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(skip)]
    pub(crate) scene_msaa_depth_texture_handles: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered `(width, height)` dimensions paired with `scene_msaa_color_texture_handles`.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(skip)]
    pub(crate) scene_msaa_texture_dims_slots: [(u32, u32); GPU_DRIVER_RING_SLOTS],
    /// Resident GPU Ocean sky-cloud hemisphere LUT `MTLTexture` mirror for the active ring slot (`512x192`, `BGRA8Unorm`).
    #[get(type(copy))]
    pub(crate) scene_ocean_sky_texture_handle: usize,
    /// Last simulation timestamp mirror in seconds at which the active slot's ocean sky LUT was baked.
    #[get(type(copy))]
    pub(crate) scene_ocean_sky_last_time: f32,
    /// Last sun direction mirror at which the active slot's ocean sky LUT was baked.
    #[get(type(copy))]
    pub(crate) scene_ocean_sky_last_sun: [f32; 3],
    /// Triple-buffered GPU Ocean sky-cloud hemisphere LUT `MTLTexture` handles eliminating cross-frame write-after-read hazards and 10Hz sky pops.
    #[get(skip)]
    pub(crate) scene_ocean_sky_texture_handles: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered bake timestamps paired with `scene_ocean_sky_texture_handles`.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(skip)]
    pub(crate) scene_ocean_sky_last_times: [f32; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered baked sun direction vectors paired with `scene_ocean_sky_texture_handles`.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(skip)]
    pub(crate) scene_ocean_sky_last_suns: [[f32; 3]; GPU_DRIVER_RING_SLOTS],
    /// Resident GPU PBF interactive wake `MTLTexture` mirror for the active ring slot (`RGBA8Unorm`, `96x72`).
    #[get(type(copy))]
    pub(crate) scene_wake_texture_handle: usize,
    /// Triple-buffered GPU PBF wake `MTLTexture` handles eliminating CPU `replaceRegion` vs in-flight GPU read hazards.
    #[get(skip)]
    pub(crate) scene_wake_texture_handles: [usize; GPU_DRIVER_RING_SLOTS],
    /// Physical `(width, height)` dimensions of `scene_color_texture_handle` and `scene_depth_texture_handle`.
    #[get(type(copy))]
    pub(crate) scene_texture_dims: (u32, u32),
    /// Resident shared-memory static 3D mesh `MTLBuffer` uploaded once per `GpuWorld3dMeshBuffer::revision`.
    #[get(type(copy))]
    pub(crate) scene_3d_vertex_buffer_handle: usize,
    /// Uploaded mesh revision matching `scene_3d_vertex_buffer_handle`.
    #[get(type(copy))]
    pub(crate) scene_3d_vertex_revision: u64,
    /// Byte capacity of `scene_3d_vertex_buffer_handle`.
    #[get(type(copy))]
    pub(crate) scene_3d_vertex_capacity: usize,
    /// Resident shared-memory per-frame 3D instance `MTLBuffer` mirror for the active ring slot.
    #[get(type(copy))]
    pub(crate) scene_3d_instance_buffer_handle: usize,
    /// Byte capacity mirror of `scene_3d_instance_buffer_handle`.
    #[get(type(copy))]
    pub(crate) scene_3d_instance_capacity: usize,
    /// Triple-buffered per-frame 3D instance `MTLBuffer` handles eliminating CPU/GPU write hazards.
    #[get(skip)]
    pub(crate) scene_3d_instance_buffer_handles: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered byte capacities matching `scene_3d_instance_buffer_handles`.
    #[get(skip)]
    pub(crate) scene_3d_instance_capacities: [usize; GPU_DRIVER_RING_SLOTS],
    /// Resident shared-memory origami boat triangle `MTLBuffer` mirror for the active ring slot.
    #[get(type(copy))]
    pub(crate) scene_boat_buffer_handle: usize,
    /// Byte capacity mirror of `scene_boat_buffer_handle`.
    #[get(type(copy))]
    pub(crate) scene_boat_capacity: usize,
    /// Triple-buffered origami boat triangle `MTLBuffer` handles eliminating CPU/GPU write hazards.
    #[get(skip)]
    pub(crate) scene_boat_buffer_handles: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered byte capacities matching `scene_boat_buffer_handles`.
    #[get(skip)]
    pub(crate) scene_boat_capacities: [usize; GPU_DRIVER_RING_SLOTS],
    /// Pending direct-GPU Ocean or 3D scene pass executed inline at the start of the next frame's command buffer.
    #[get(skip)]
    pub(crate) pending_gpu_scene_pass: Option<DirectGpuScenePass>,
    /// Attached native presentation layer handle (`CAMetalLayer*` on Apple, `0` when headless).
    #[get(type(copy))]
    pub(crate) surface_layer_handle: usize,
    /// Resident R8Unorm monochrome glyph atlas `MTLTexture` handle (`0` when unallocated).
    #[get(type(copy))]
    pub(crate) glyph_r8_texture_handle: usize,
    /// Resident RGBA8Unorm color glyph atlas `MTLTexture` handle (`0` when unallocated).
    #[get(type(copy))]
    pub(crate) glyph_rgba8_texture_handle: usize,
    /// Resident RGBA8Unorm UI image/sprite `MTLTexture` handle (`0` when unallocated).
    #[get(type(copy))]
    pub(crate) image_texture_handle: usize,
    /// Bound external GPU texture handle (3D game render target or hardware video surface).
    #[get(type(copy))]
    pub(crate) external_texture_handle: usize,
    /// Persistent full-resolution offscreen scene `MTLTexture` used for inline Dual-Kawase backdrop blur sampling (`0` when unallocated).
    #[get(type(copy))]
    pub(crate) blur_scene_texture_handle: usize,
    /// Persistent half-resolution Dual-Kawase blur downsample `MTLTexture` handle (`0` when unallocated).
    #[get(type(copy))]
    pub(crate) blur_half_texture_handle: usize,
    /// Persistent full-resolution Dual-Kawase blur upsample `MTLTexture` handle (`0` when unallocated).
    #[get(type(copy))]
    pub(crate) blur_full_texture_handle: usize,
    /// Physical `(width, height)` dimensions of the resident Dual-Kawase blur textures.
    #[get(type(copy))]
    pub(crate) blur_texture_dims: (u32, u32),
    /// Triple-buffered fenced GPU staging ring slots eliminating CPU/GPU buffer hazards.
    pub(crate) ring_slots: [NativeGpuRingSlot; GPU_DRIVER_RING_SLOTS],
    /// Active ring slot cursor cycling `0 -> 1 -> 2 -> 0` across frames.
    #[get(type(copy))]
    pub(crate) ring_cursor: usize,
    /// Persistent grow-only staging handle mirror reflecting the active ring slot.
    #[get(skip)]
    pub(crate) staging_buffer_handle: usize,
    /// Cached CPU-writable contents pointer mirror reflecting the active ring slot.
    #[get(skip)]
    pub(crate) staging_contents_ptr: usize,
    /// Byte capacity mirror reflecting the active ring slot.
    #[get(skip)]
    pub(crate) staging_buffer_capacity: usize,
    /// Total GPU frames submitted through this driver.
    #[get(type(copy))]
    pub(crate) submitted_frames: u64,
    /// Total instanced draw primitives uploaded to the GPU.
    #[get(type(copy))]
    pub(crate) uploaded_instances: u64,
    /// Cumulative instance payload bytes uploaded to the GPU across all frames.
    #[get(type(copy))]
    pub(crate) uploaded_bytes: u64,
    /// Instance payload bytes uploaded during the most recent submitted frame.
    #[get(type(copy))]
    pub(crate) last_upload_bytes: usize,
    /// Number of draw batches submitted during the most recent frame.
    #[get(type(copy))]
    pub(crate) last_submitted_batches: usize,
    /// Number of staging ring slot allocations or grows across the driver's lifetime.
    #[get(type(copy))]
    pub(crate) staging_reallocations: u64,
    /// Most recent hardware presentation timestamp in nanoseconds reported by Metal `addPresentedHandler:`.
    #[get(type(copy))]
    pub(crate) last_presented_time_ns: u64,
    /// Most recent GPU execution duration in nanoseconds (`GPUEndTime - GPUStartTime`).
    #[get(type(copy))]
    pub(crate) last_gpu_exec_ns: u64,
    /// When `true`, synchronizes Metal drawable presentation with the active CoreAnimation resize transaction (`commit` + `waitUntilScheduled` + `drawable.present`).
    #[get(type(copy))]
    pub(crate) present_with_transaction: bool,
    /// Active Metal `CAMetalLayer.displaySyncEnabled` state (`false` in uncapped `Immediate` mode skips per-frame `addPresentedHandler:` overhead).
    #[get(type(copy))]
    pub(crate) display_sync_enabled: bool,
    /// Last applied physical `(width, height)` set on `CAMetalLayer.drawableSize`, avoiding redundant per-frame ObjC getter queries.
    #[get(type(copy))]
    pub(crate) cached_drawable_dims: (u32, u32),
    /// Scratch buffer packing 64-byte `GpuPrimitiveInstance` records when legacy batches lack pre-packed primitives.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(skip)]
    pub(crate) scratch_primitives: Vec<GpuPrimitiveInstance>,
    /// Retained Metal GPU buffers, triple-buffered dynamic rings, PSOs, and mipmapped texture pool for `DirectGpuScenePass::PbrScene`.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    #[get(skip)]
    pub(crate) pbr_scene_resources: MetalPbrSceneResources,
    /// Fallback command recorder active on headless hosts.
    pub(crate) fallback: RecordingGpuDriver,
}

/// Resident mipmapped `MTLTexture` entry with zero-copy `minLodClamp` view tracking for progressive texture streaming.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MetalResidentMipTexture {
    /// Retained base mipmapped `id<MTLTexture>` handle.
    pub(crate) tex_handle: usize,
    /// Retained zero-copy `id<MTLTexture>` view clamped to `[min_lod_clamp .. total_mips)` (`0` when using full base texture).
    pub(crate) view_handle: usize,
    /// Base `LOD0` width in texels.
    pub(crate) base_width: u32,
    /// Base `LOD0` height in texels.
    pub(crate) base_height: u32,
    /// Total allocated mipmap levels.
    pub(crate) total_mips: u8,
    /// Active minimum resident mip clamp (`0 = FullRes`, higher = coarser mip-tail).
    pub(crate) min_lod_clamp: u8,
}

/// Retained native Metal pipelines, cached geometry VBO/IBO, triple-buffered per-frame buffers, and mipmapped texture pool for `DirectGpuScenePass::PbrScene`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Clone, Debug, Default)]
pub(crate) struct MetalPbrSceneResources {
    /// Precompiled PBR pipelines `[sky, opaque, skinned, alpha_blend, depth_read_only]`.
    pub(crate) pipelines: [usize; 5],
    /// Resident 24-byte `QuantizedVertex3D` static vertex buffer handle.
    pub(crate) vert_buf: usize,
    /// Byte capacity of `vert_buf`.
    pub(crate) vert_cap: usize,
    /// Resident `u32` triangle index buffer handle.
    pub(crate) idx_buf: usize,
    /// Byte capacity of `idx_buf`.
    pub(crate) idx_cap: usize,
    /// Resident 16-byte `QuantizedSkinVertex3D` sidecar buffer handle.
    pub(crate) skin_buf: usize,
    /// Byte capacity of `skin_buf`.
    pub(crate) skin_cap: usize,
    /// Resident morph target delta `[f32; 4]` buffer handle.
    pub(crate) morph_delta_buf: usize,
    /// Byte capacity of `morph_delta_buf`.
    pub(crate) morph_delta_cap: usize,
    /// Uploaded `GpuPbrMeshBuffer::revision` matching static geometry buffers.
    pub(crate) mesh_rev: u64,
    /// Triple-buffered per-frame `GpuPbrInstance3D` handles.
    pub(crate) inst_bufs: [usize; GPU_DRIVER_RING_SLOTS],
    /// Byte capacities matching `inst_bufs`.
    pub(crate) inst_caps: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered per-frame `GpuMaterialData3D` storage handles.
    pub(crate) mat_bufs: [usize; GPU_DRIVER_RING_SLOTS],
    /// Byte capacities matching `mat_bufs`.
    pub(crate) mat_caps: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered per-frame skeletal bone matrix handles.
    pub(crate) bone_bufs: [usize; GPU_DRIVER_RING_SLOTS],
    /// Byte capacities matching `bone_bufs`.
    pub(crate) bone_caps: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered per-frame morph target weight handles.
    pub(crate) morph_w_bufs: [usize; GPU_DRIVER_RING_SLOTS],
    /// Byte capacities matching `morph_w_bufs`.
    pub(crate) morph_w_caps: [usize; GPU_DRIVER_RING_SLOTS],
    /// Triple-buffered per-frame local light buffer handles.
    pub(crate) light_bufs: [usize; GPU_DRIVER_RING_SLOTS],
    /// Byte capacities matching `light_bufs`.
    pub(crate) light_caps: [usize; GPU_DRIVER_RING_SLOTS],
    /// Resident mipmapped texture pool indexed by `texture_slot`.
    pub(crate) textures: HashMap<u32, MetalResidentMipTexture>,
}

/// Retained native GPU device, queue, library, compiled pipelines, and dummy texture handles returned by `probe_native_gpu_full`.
#[derive(Clone, Debug)]
pub(crate) struct NativeGpuProbeOutput {
    /// Probed adapter capabilities and hardware backend descriptor.
    pub(crate) adapter: GpuAdapterInfo,
    /// Retained native GPU device handle (`0` when headless).
    pub(crate) device_handle: usize,
    /// Retained native GPU command queue handle (`0` when headless).
    pub(crate) queue_handle: usize,
    /// Retained compiled native shader library handle (`0` when headless).
    pub(crate) library_handle: usize,
    /// Retained cached uber-shader render pipeline handle (`0` when headless).
    pub(crate) pipeline_handle: usize,
    /// Retained cached Dual-Kawase blur downsample render pipeline handle (`0` when headless).
    pub(crate) blur_pipeline_handle: usize,
    /// Retained cached Dual-Kawase blur upsample render pipeline handle (`0` when headless).
    pub(crate) blur_up_pipeline_handle: usize,
    /// Retained cached 3D Engine PBR render pipeline handle (`0` when headless).
    pub(crate) engine3d_pipeline_handle: usize,
    /// Retained cached Fluid Ocean optical render pipeline handle (`0` when headless).
    pub(crate) ocean_pipeline_handle: usize,
    /// Retained GPU Ocean scene render pipeline handle (`0` when headless).
    pub(crate) scene_ocean_pipeline_handle: usize,
    /// Retained GPU Ocean sky-cloud LUT bake pipeline handle (`0` when headless).
    pub(crate) scene_ocean_sky_pipeline_handle: usize,
    /// Retained GPU Origami Boat overlay pipeline handle (`0` when headless).
    pub(crate) scene_boat_pipeline_handle: usize,
    /// Retained GPU 3D Sky gradient pipeline handle (`0` when headless).
    pub(crate) scene_3d_sky_pipeline_handle: usize,
    /// Retained GPU 3D PBR instanced mesh pipeline handle (`0` when headless).
    pub(crate) scene_3d_mesh_pipeline_handle: usize,
    /// Retained GPU 3D PBR instanced alpha-blended mesh pipeline handle (`0` when headless).
    pub(crate) scene_3d_mesh_alpha_pipeline_handle: usize,
    /// Retained GPU 3D depth-stencil state handle (`0` when headless).
    pub(crate) scene_depth_stencil_handle: usize,
    /// Retained 1x1 fallback R8Unorm texture handle (`0` when headless).
    pub(crate) dummy_r8_tex: usize,
    /// Retained 1x1 fallback RGBA8Unorm texture handle (`0` when headless).
    pub(crate) dummy_rgba8_tex: usize,
    /// Retained PBR scene pipelines `[sky, opaque, skinned, alpha_blend, depth_read_only]`.
    pub(crate) scene_pbr_pipelines: [usize; 5],
    /// Negotiated Metal MSAA sample count (`4` or `1`) used when compiling `World3d` and `PbrScene` PSOs.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub(crate) scene_msaa_samples: usize,
}

/// Process-wide cached Objective-C selector pointers for Apple Metal hot-path submission and encoding.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct MetalSelectors {
    /// Cached `retain` selector address.
    pub(crate) retain: usize,
    /// Cached `newBufferWithBytes:length:options:` selector address.
    pub(crate) new_buffer_with_bytes: usize,
    /// Cached `newBufferWithLength:options:` selector address.
    pub(crate) new_buffer_with_length: usize,
    /// Cached `contents` selector address.
    pub(crate) contents: usize,
    /// Cached `commandBuffer` selector address.
    pub(crate) command_buffer: usize,
    /// Cached `renderCommandEncoderWithDescriptor:` selector address.
    pub(crate) render_encoder: usize,
    /// Cached `setRenderPipelineState:` selector address.
    pub(crate) set_pipeline_state: usize,
    /// Cached `setVertexBuffer:offset:atIndex:` selector address.
    pub(crate) set_vertex_buffer: usize,
    /// Cached `setVertexBytes:length:atIndex:` selector address.
    pub(crate) set_vertex_bytes: usize,
    /// Cached `setFragmentTexture:atIndex:` selector address.
    pub(crate) set_fragment_texture: usize,
    /// Cached `setFragmentBytes:length:atIndex:` selector address.
    pub(crate) set_fragment_bytes: usize,
    /// Cached `setScissorRect:` selector address.
    pub(crate) set_scissor_rect: usize,
    /// Cached `setViewport:` selector address.
    pub(crate) set_viewport: usize,
    /// Cached `setFrontFacingWinding:` selector address.
    pub(crate) set_front_facing_winding: usize,
    /// Cached `drawPrimitives:vertexStart:vertexCount:instanceCount:baseInstance:` selector address.
    pub(crate) draw_primitives_instanced: usize,
    /// Cached `endEncoding` selector address.
    pub(crate) end_encoding: usize,
    /// Cached `presentDrawable:` selector address.
    pub(crate) present_drawable: usize,
    /// Cached `addPresentedHandler:` selector address (on `MTLDrawable`).
    #[cfg(not(target_abi = "sim"))]
    pub(crate) add_presented_handler: usize,
    /// Cached `addCompletedHandler:` selector address (on `MTLCommandBuffer`).
    pub(crate) add_completed_handler: usize,
    /// Cached `presentedTime` selector address (on `MTLDrawable`).
    #[cfg(not(target_abi = "sim"))]
    pub(crate) presented_time: usize,
    /// Cached `respondsToSelector:` selector address.
    pub(crate) responds_to_sel: usize,
    /// Cached `status` selector address.
    pub(crate) status: usize,
    /// Cached `waitUntilCompleted` selector address.
    pub(crate) wait_until_completed: usize,
    /// Cached `waitUntilScheduled` selector address.
    pub(crate) wait_until_scheduled: usize,
    /// Cached `present` selector address on `MTLDrawable`.
    pub(crate) present: usize,
    /// Cached `GPUStartTime` selector address.
    pub(crate) gpu_start_time: usize,
    /// Cached `GPUEndTime` selector address.
    pub(crate) gpu_end_time: usize,
    /// Cached `nextDrawable` selector address.
    pub(crate) next_drawable: usize,
    /// Cached `setDrawableSize:` selector address on `CAMetalLayer`.
    pub(crate) set_drawable_size: usize,
    /// Cached `texture` selector address.
    pub(crate) texture: usize,
    /// Cached `width` selector address.
    pub(crate) width: usize,
    /// Cached `height` selector address.
    pub(crate) height: usize,
    /// Cached `renderPassDescriptor` selector address.
    pub(crate) render_pass_desc: usize,
    /// Cached `colorAttachments` selector address.
    pub(crate) color_attachments: usize,
    /// Cached `objectAtIndexedSubscript:` selector address.
    pub(crate) object_at_index: usize,
    /// Cached `setTexture:` selector address.
    pub(crate) set_texture: usize,
    /// Cached `setResolveTexture:` selector address.
    pub(crate) set_resolve_texture: usize,
    /// Cached `setLoadAction:` selector address.
    pub(crate) set_load_action: usize,
    /// Cached `setStoreAction:` selector address.
    pub(crate) set_store_action: usize,
    /// Cached `setClearColor:` selector address.
    pub(crate) set_clear_color: usize,
    /// Cached `depthAttachment` selector address.
    pub(crate) depth_attachment: usize,
    /// Cached `setClearDepth:` selector address.
    pub(crate) set_clear_depth: usize,
    /// Cached `setDepthStencilState:` selector address.
    pub(crate) set_depth_stencil_state: usize,
    /// Cached `replaceRegion:mipmapLevel:withBytes:bytesPerRow:` selector address.
    pub(crate) replace_region: usize,
    /// Cached `setFragmentBuffer:offset:atIndex:` selector address.
    pub(crate) set_fragment_buffer: usize,
    /// Cached `drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:instanceCount:baseVertex:baseInstance:` selector address.
    pub(crate) draw_indexed_instanced: usize,
    /// Cached `newTextureViewWithPixelFormat:textureType:levels:slices:` selector address.
    pub(crate) new_texture_view: usize,
    /// Cached `commit` selector address.
    pub(crate) commit: usize,
    /// Cached `release` selector address.
    pub(crate) release: usize,
}

/// Objective-C `NSRange` ABI struct passed to Metal texture view level/slice range selectors.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MtlNsRange {
    /// Starting index of the range.
    pub(crate) location: usize,
    /// Element length of the range.
    pub(crate) length: usize,
}

/// Process-wide cached Apple Metal runtime pipeline state eliminating redundant 40-180ms shader compiles.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Clone, Debug)]
pub(crate) struct MetalSharedPipelineCache {
    /// Probed physical adapter description and shader compile status.
    pub(crate) adapter: GpuAdapterInfo,
    /// Retained `id<MTLDevice>` handle.
    pub(crate) device: usize,
    /// Retained `id<MTLCommandQueue>` handle.
    pub(crate) queue: usize,
    /// Retained `id<MTLLibrary>` handle.
    pub(crate) library: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the 64-byte uber-shader.
    pub(crate) pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the Dual-Kawase blur downsample shader.
    pub(crate) blur_pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the Dual-Kawase blur upsample shader.
    pub(crate) blur_up_pipeline: usize,
    /// Whether persistent disk-backed `MTLBinaryArchive` caching was enabled on this physical GPU.
    pub(crate) binary_archive_enabled: bool,
    /// Whether the disk-backed `MTLBinaryArchive` already existed on disk and accelerated PSO load.
    pub(crate) binary_archive_hit: bool,
    /// Measured UI uber-shader compilation time in microseconds.
    pub(crate) ui_compile_us: u64,
    /// Measured Dual-Kawase blur shader compilation time in microseconds.
    pub(crate) blur_compile_us: u64,
    /// Total cold UI + blur pipeline compilation time in microseconds.
    pub(crate) total_compile_us: u64,
    /// Retained 1x1 fallback R8Unorm `MTLTexture` bound when glyph atlas is empty.
    pub(crate) dummy_r8_tex: usize,
    /// Retained 1x1 fallback RGBA8Unorm `MTLTexture` bound when color/image textures are unbound.
    pub(crate) dummy_rgba8_tex: usize,
}

/// Lazily initialized Metal 3D Engine PBR, Fluid Ocean, GPU Scene, and Blender PBR pipeline cache compiled off the UI critical path.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Clone, Debug, Default)]
pub(crate) struct MetalScene3dPipelineCache {
    /// Retained `id<MTLRenderPipelineState>` handle for the 3D Engine PBR shader.
    pub(crate) engine3d_pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the Fluid Ocean optical shader.
    pub(crate) ocean_pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the GPU Ocean scene pass.
    pub(crate) scene_ocean_pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the GPU Ocean sky-cloud LUT bake pass.
    pub(crate) scene_ocean_sky_pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the GPU Origami Boat overlay pass.
    pub(crate) scene_boat_pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the GPU 3D Sky pass.
    pub(crate) scene_3d_sky_pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the GPU 3D PBR depth-buffered mesh pass.
    pub(crate) scene_3d_mesh_pipeline: usize,
    /// Retained `id<MTLRenderPipelineState>` handle for the GPU 3D PBR alpha-blended translucent pass.
    pub(crate) scene_3d_mesh_alpha_pipeline: usize,
    /// Retained `id<MTLDepthStencilState>` handle (`Less`, depth writes enabled) for 3D rendering.
    pub(crate) scene_depth_stencil: usize,
    /// Retained PBR scene pipelines `[sky, opaque, skinned, alpha_blend, depth_read_only]`.
    pub(crate) scene_pbr_pipelines: [usize; 5],
    /// Negotiated Metal MSAA sample count (`4` or `1`) used by `World3d` and `PbrScene` PSOs.
    pub(crate) scene_msaa_samples: usize,
    /// Whether the 3D/scene disk-backed `MTLBinaryArchive` already existed on disk.
    pub(crate) binary_archive_hit: bool,
    /// Measured 3D Engine PBR shader compilation time in microseconds.
    pub(crate) engine3d_compile_us: u64,
    /// Measured Fluid Ocean optical shader compilation time in microseconds.
    pub(crate) ocean_compile_us: u64,
    /// Total cold 3D/scene pipeline compilation time in microseconds.
    pub(crate) total_compile_us: u64,
}

/// CoreGraphics `CGSize` 2D extent ABI struct passed to `CAMetalLayer.setDrawableSize:`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MtlCgSize {
    /// Physical surface width in pixels.
    pub(crate) width: f64,
    /// Physical surface height in pixels.
    pub(crate) height: f64,
}

/// Metal `MTLOrigin` 3D texel origin ABI struct.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MtlOrigin {
    /// Horizontal texel origin.
    pub(crate) x: usize,
    /// Vertical texel origin.
    pub(crate) y: usize,
    /// Slice depth origin (`0`).
    pub(crate) z: usize,
}

/// Metal `MTLSize` 3D texel extent ABI struct.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MtlSize {
    /// Extent width in texels.
    pub(crate) width: usize,
    /// Extent height in texels.
    pub(crate) height: usize,
    /// Extent depth in slices (`1`).
    pub(crate) depth: usize,
}

/// Metal `MTLRegion` 3D sub-texture upload rectangle ABI struct.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MtlRegion {
    /// Sub-region origin.
    pub(crate) origin: MtlOrigin,
    /// Sub-region extent.
    pub(crate) size: MtlSize,
}

/// Metal `MTLScissorRect` physical scissor ABI struct.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MtlScissorRect {
    /// Left physical pixel edge.
    pub(crate) x: usize,
    /// Top physical pixel edge.
    pub(crate) y: usize,
    /// Scissor width in physical pixels.
    pub(crate) width: usize,
    /// Scissor height in physical pixels.
    pub(crate) height: usize,
}

/// Metal `MTLViewport` physical viewport ABI struct passed to `setViewport:`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MtlViewport {
    /// Viewport X origin in physical pixels.
    pub(crate) origin_x: f64,
    /// Viewport Y origin in physical pixels.
    pub(crate) origin_y: f64,
    /// Viewport width in physical pixels.
    pub(crate) width: f64,
    /// Viewport height in physical pixels.
    pub(crate) height: f64,
    /// Near depth plane (`0.0`).
    pub(crate) znear: f64,
    /// Far depth plane (`1.0`).
    pub(crate) zfar: f64,
}

/// Metal `MTLClearColor` RGBA64F clear color ABI struct.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MtlClearColor {
    /// Red channel in `[0.0..=1.0]`.
    pub(crate) red: f64,
    /// Green channel in `[0.0..=1.0]`.
    pub(crate) green: f64,
    /// Blue channel in `[0.0..=1.0]`.
    pub(crate) blue: f64,
    /// Alpha channel in `[0.0..=1.0]`.
    pub(crate) alpha: f64,
}

/// Objective-C runtime global block descriptor ABI layout.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
pub(crate) struct ObjcBlockDescriptor {
    /// Reserved word (`0`).
    pub(crate) reserved: usize,
    /// Byte size of the block struct.
    pub(crate) size: usize,
}

/// Objective-C runtime zero-allocation global block ABI struct for Metal `addPresentedHandler:`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[repr(C)]
pub(crate) struct ObjcGlobalBlock {
    /// Pointer to `_NSConcreteGlobalBlock`.
    pub(crate) isa: *const c_void,
    /// Block flags (`OBJC_BLOCK_IS_GLOBAL`).
    pub(crate) flags: i32,
    /// Reserved flags (`0`).
    pub(crate) reserved: i32,
    /// Block invoke C callback `(block, cmd_buffer)`.
    pub(crate) invoke: unsafe extern "C" fn(*mut c_void, *mut c_void),
    /// Descriptor pointer.
    pub(crate) descriptor: *const ObjcBlockDescriptor,
}

/// Process-wide cached Windows Direct3D 12 probe status eliminating repeated `LoadLibraryA`/`FreeLibrary` thrashing.
#[cfg(target_os = "windows")]
#[derive(Clone, Copy, Debug)]
pub(crate) struct WindowsD3d12ProbeCache {
    /// True when `d3d12.dll` exports `D3D12CreateDevice`.
    pub(crate) has_d3d12: bool,
    /// True when `d3dcompiler_47.dll` exports `D3DCompile`.
    pub(crate) has_compiler: bool,
}

/// Process-wide cached Vulkan loader probe status eliminating repeated `dlopen`/`dlclose` thrashing.
#[cfg(any(target_os = "linux", target_os = "android"))]
#[derive(Clone, Copy, Debug)]
pub(crate) struct VulkanProbeCache {
    /// True when Vulkan loader exports `vkCreateInstance` and `vkEnumeratePhysicalDevices`.
    pub(crate) available: bool,
    /// Cached `dlopen` handle kept resident for process lifetime.
    pub(crate) lib_handle: usize,
}

/// Physical pixel dirty sub-rectangle used by adaptive GLES 3.0 and Metal texture upload planners.
#[repr(C)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct PixelDirtyRect {
    /// Left inclusive pixel coordinate.
    #[get(type(copy))]
    pub(crate) x: u32,
    /// Top inclusive pixel coordinate.
    #[get(type(copy))]
    pub(crate) y: u32,
    /// Sub-rectangle width in pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Sub-rectangle height in pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
}

/// Selected adaptive texture-upload plan choosing `MultiRect`, `MergedBbox`, `FullFrame`, or `None` by measured byte and driver cost.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct AdaptiveUploadPlan {
    /// Selected upload strategy for this frame.
    #[get(type(copy))]
    pub(crate) strategy: MobileUploadStrategy,
    /// Ordered physical rectangles to upload under `strategy`.
    pub(crate) rects: Vec<PixelDirtyRect>,
    /// Total RGBA8 pixel payload bytes transferred under `strategy`.
    #[get(type(copy))]
    pub(crate) total_upload_bytes: usize,
    /// Equivalent RGBA8 payload bytes of the single merged bounding box.
    #[get(type(copy))]
    pub(crate) merged_bbox_bytes: usize,
    /// Equivalent RGBA8 payload bytes of a full-frame texture upload.
    #[get(type(copy))]
    pub(crate) full_frame_bytes: usize,
    /// Estimated total upload cost score (pixel bytes plus per-call driver overhead).
    #[get(type(copy))]
    pub(crate) estimated_cost_score: f32,
}

/// One scissor-bounded instanced draw range inside a compiled `DirectGpuFrameBatch`.
#[repr(C)]
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct DirectGpuBatchRange {
    /// First primitive index inside `DirectGpuFrameBatch::primitives`.
    #[get(type(copy))]
    pub(crate) base_instance: u32,
    /// Number of consecutive 64-byte `GpuPrimitiveInstance` records drawn in this call.
    #[get(type(copy))]
    pub(crate) instance_count: u32,
    /// Physical scissor left coordinate in pixels (top-left origin).
    #[get(type(copy))]
    pub(crate) scissor_x: u32,
    /// Physical scissor top coordinate in pixels (top-left origin).
    #[get(type(copy))]
    pub(crate) scissor_y: u32,
    /// Physical scissor width in pixels.
    #[get(type(copy))]
    pub(crate) scissor_w: u32,
    /// Physical scissor height in pixels.
    #[get(type(copy))]
    pub(crate) scissor_h: u32,
    /// Horizontal retained-layer scroll translation in physical pixels.
    #[get(type(copy))]
    pub(crate) scroll_x: f32,
    /// Vertical retained-layer scroll translation in physical pixels.
    #[get(type(copy))]
    pub(crate) scroll_y: f32,
    /// Bound texture slot discriminant (`0` = default glyph/image textures).
    #[get(type(copy))]
    pub(crate) texture_slot: u8,
    /// Owning retained layer identifier (`0` = root).
    #[get(type(copy))]
    pub(crate) layer_id: u8,
    /// Explicit C-ABI alignment padding bytes.
    #[get(type(copy))]
    pub(crate) pad: [u8; 2],
}

/// Borrowed RGBA8 image or sprite-sheet sub-region queued for frame-level direct-GPU image atlas packing.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DirectGpuImageSlice<'a> {
    /// Full source image width in pixels.
    pub(crate) src_w: u32,
    /// Full source image height in pixels.
    pub(crate) src_h: u32,
    /// Borrowed RGBA8 pixel bytes (`src_w * src_h * 4`).
    pub(crate) pixels: &'a [u8],
    /// Source crop rectangle `(x, y, width, height)` in pixels.
    pub(crate) crop: PixelDirtyRect,
}

/// Packed R8 monochrome glyph atlas or RGBA8 image texture sheet ready for direct GLES 3.0 or Metal upload.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct DirectGpuAtlasUpload {
    /// Backing texture width in texels (`0` when no upload is required).
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Backing texture height in texels (`0` when no upload is required).
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Monotonic revision tag avoiding redundant uploads when unchanged.
    #[get(type(copy))]
    pub(crate) revision: u64,
    /// Tightly packed texel payload bytes (`width * height` for R8, `width * height * 4` for RGBA8).
    pub(crate) pixels: Vec<u8>,
}

/// Complete direct-GPU frame payload targeting GLES 3.0 `EGLSurface` or Metal `CAMetalDrawable` with zero CPU framebuffer mirror.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct DirectGpuFrameBatch {
    /// Physical surface width in pixels.
    #[get(type(copy))]
    pub(crate) viewport_width: u32,
    /// Physical surface height in pixels.
    #[get(type(copy))]
    pub(crate) viewport_height: u32,
    /// Normalized sRGB clear color `[r, g, b, a]` applied to the native surface.
    #[get(type(copy))]
    pub(crate) clear_rgba: [f32; 4],
    /// Flat tightly packed 64-byte `GpuPrimitiveInstance` array uploaded once per frame.
    pub(crate) primitives: Vec<GpuPrimitiveInstance>,
    /// Ordered scissor-bounded draw calls indexing into `primitives`.
    pub(crate) draw_ranges: Vec<DirectGpuBatchRange>,
    /// Ordered Dual-Kawase `BackdropBlur` GPU passes for this frame.
    pub(crate) backdrop_blurs: Vec<GpuBackdropBlurPass>,
    /// Optional R8 monochrome glyph atlas update when new glyphs were rasterized.
    pub(crate) glyph_r8_atlas: Option<DirectGpuAtlasUpload>,
    /// Optional RGBA8 color/image texture sheet update for `Image` / `SharedImage` / `SpriteRegion`.
    pub(crate) image_rgba8_atlas: Option<DirectGpuAtlasUpload>,
    /// Total instance + atlas bytes uploaded to GPU memory for this frame.
    #[get(type(copy))]
    pub(crate) instance_upload_bytes: usize,
    /// Always `false` on the direct GPU draw path (zero full-frame CPU RGBA mirror).
    #[get(type(copy))]
    pub(crate) cpu_mirror_active: bool,
    /// Upload strategy tag (`MobileUploadStrategy::DirectGpu`).
    #[get(type(copy))]
    pub(crate) upload_strategy: MobileUploadStrategy,
}

/// GLES 3.0 instanced vertex attribute binding specification matching `GLSL_ES3_UI_VERTEX_SHADER` byte-for-byte.
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, Getter, New, PartialEq)]
pub struct Gles3InstanceAttribSpec {
    /// Vertex attribute layout location (`1..=5`).
    #[get(type(copy))]
    pub(crate) location: u32,
    /// Number of scalar components (`2` or `4`).
    #[get(type(copy))]
    pub(crate) components: i32,
    /// True when bound with `glVertexAttribIPointer` (`GL_UNSIGNED_INT`), false for `glVertexAttribPointer` (`GL_FLOAT`).
    #[get(type(copy))]
    pub(crate) is_integer: bool,
    /// Byte offset inside the 64-byte `GpuPrimitiveInstance` struct.
    #[get(type(copy))]
    pub(crate) byte_offset: usize,
    /// Stride in bytes (`64`).
    #[get(type(copy))]
    pub(crate) stride: i32,
}

/// Honest cross-platform mobile presentation telemetry ready to feed into `AdaptiveRenderRouter` and `report-v1` JSON.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct MobilePresentTelemetry {
    /// Currently active presentation path (`GpuDirect`, `GpuUpload`, or `Software`).
    #[get(type(copy))]
    pub(crate) active_path: MobilePresentPath,
    /// Upload strategy executed on the most recent frame.
    #[get(type(copy))]
    pub(crate) upload_strategy: MobileUploadStrategy,
    /// True only when a CPU framebuffer mirror is active (`false` on `GpuDirect`, `true` on `GpuUpload`/`Software`).
    #[get(type(copy))]
    pub(crate) cpu_mirror_active: bool,
    /// Provenance of presentation timestamps (`CompositorMeasured`, `SubmissionProxy`, or `Unobservable`).
    #[get(type(copy))]
    pub(crate) timing_source: MobilePresentTimingSource,
    /// Explicit reason when compositor presentation timing is unobservable (never masked as `0.0`).
    #[get(type(copy))]
    pub(crate) unobservable_reason: Option<&'static str>,
    /// True when executing inside an iOS/Android software simulator rather than physical GPU hardware.
    #[get(type(copy))]
    pub(crate) is_simulator: bool,
    /// Active display refresh rate in Hertz (`60.0`, `90.0`, `120.0`, `144.0`, etc.).
    #[get(type(copy))]
    pub(crate) display_mode_hz: f32,
    /// Total VSync frame callbacks received (`Choreographer.doFrame` or `CADisplayLink`).
    #[get(type(copy))]
    pub(crate) frame_callback_count: u64,
    /// Most recent VSync frame callback timestamp in nanoseconds.
    #[get(type(copy))]
    pub(crate) last_callback_timestamp_ns: u64,
    /// Measured interval between consecutive VSync callbacks in milliseconds (`None` before 2nd callback).
    #[get(type(copy))]
    pub(crate) last_callback_interval_ms: Option<f64>,
    /// Target presentation timestamp in nanoseconds (`CADisplayLink.targetTimestamp` or Choreographer deadline).
    #[get(type(copy))]
    pub(crate) last_target_timestamp_ns: Option<u64>,
    /// Measured compositor presentation timestamp in nanoseconds (`None` when unobservable on simulator).
    #[get(type(copy))]
    pub(crate) last_presented_timestamp_ns: Option<u64>,
    /// Cumulative count of frames actually submitted and presented.
    #[get(type(copy))]
    pub(crate) actual_presented_frames: u64,
    /// Payload bytes uploaded on the most recent frame (instance+atlas on `GpuDirect`; pixel rects on `GpuUpload`/`Software`).
    #[get(type(copy))]
    pub(crate) upload_bytes_last_frame: u64,
    /// Cumulative payload bytes uploaded across the session.
    #[get(type(copy))]
    pub(crate) upload_bytes_total: u64,
    /// Number of 64-byte `GpuPrimitiveInstance` records drawn on the most recent `GpuDirect` frame.
    #[get(type(copy))]
    pub(crate) primitive_count_last_frame: u32,
    /// Number of GPU draw calls emitted on the most recent frame.
    #[get(type(copy))]
    pub(crate) draw_calls_last_frame: u32,
    /// Cumulative count of submission errors (lock/encode/commit failures).
    #[get(type(copy))]
    pub(crate) submit_failures: u64,
    /// Cumulative count of compositor presentation failures (`eglSwapBuffers` / drawable errors).
    #[get(type(copy))]
    pub(crate) present_failures: u64,
    /// Cumulative count of GPU context-loss events (`EGL_CONTEXT_LOST` / Metal device reset).
    #[get(type(copy))]
    pub(crate) context_loss_count: u64,
    /// Count of blank frames actively prevented by retaining the last valid surface frame during failover.
    #[get(type(copy))]
    pub(crate) blank_frames_prevented: u64,
    /// True when the native surface holds a valid previously presented frame.
    #[get(type(copy))]
    pub(crate) last_valid_frame_retained: bool,
}

/// Immediate zero-blank-frame failover state machine for Android EGL/GLES3 and iOS Metal presentation.
#[derive(Clone, Copy, Data, Debug, Eq, PartialEq)]
pub struct MobileFailoverController {
    /// Currently active presentation path.
    #[get(type(copy))]
    pub(crate) active_path: MobilePresentPath,
    /// Preferred startup presentation path before faults.
    #[get(type(copy))]
    pub(crate) preferred_path: MobilePresentPath,
    /// True once at least one valid frame has been presented to the current window surface.
    #[get(type(copy))]
    pub(crate) has_valid_presented_frame: bool,
    /// True while the OS native window / Metal layer remains attached and valid.
    #[get(type(copy))]
    pub(crate) window_valid: bool,
    /// True when direct GPU uber-shader pipeline is available on this surface.
    #[get(type(copy))]
    pub(crate) direct_gpu_available: bool,
    /// True when texture-upload GPU pipeline is available on this surface.
    #[get(type(copy))]
    pub(crate) gpu_upload_available: bool,
    /// Cumulative context-loss faults observed.
    #[get(type(copy))]
    pub(crate) context_loss_count: u64,
    /// Cumulative blank frames prevented by retaining the last valid frame during fault switchover.
    #[get(type(copy))]
    pub(crate) blank_frames_prevented: u64,
    /// Cumulative immediate fallback path transitions executed without waiting for perf comparisons.
    #[get(type(copy))]
    pub(crate) fallback_transitions: u64,
}

/// Per-shader telemetry entry recorded inside `ShaderPrecompileReport`.
#[derive(Clone, Data, Debug, Eq, PartialEq)]
pub struct ShaderProgramCacheEntry {
    /// Canonical built-in shader program identifier.
    #[get(type(copy))]
    pub(crate) program: ShaderProgramId,
    /// Human-readable shader pipeline title.
    pub(crate) name: String,
    /// Target shading language compiled or validated (`MSL`, `WGSL`, `GLSL ES 3.0`, `HLSL SM 6.0`).
    pub(crate) language: String,
    /// Current compilation/caching lifecycle state.
    #[get(type(copy))]
    pub(crate) state: ShaderCompileState,
    /// Deterministic 64-bit FNV-1a cache key over shader source and target GPU identity.
    #[get(type(copy))]
    pub(crate) source_hash: u64,
    /// Total shader source payload length in UTF-8 bytes.
    #[get(type(copy))]
    pub(crate) source_bytes: usize,
    /// Measured cold compilation or validation latency in microseconds.
    #[get(type(copy))]
    pub(crate) compile_time_us: u64,
    /// True when the pipeline state object or validated shader cache is ready for zero-hitch drawing.
    #[get(type(copy))]
    pub(crate) pipeline_ready: bool,
}

/// Comprehensive telemetry report returned by ahead-of-time GPU shader precompilation and PSO cache queries.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct ShaderPrecompileReport {
    /// Graphics API backend targeted by this precompilation run.
    #[get(type(copy))]
    pub(crate) backend: GraphicsBackend,
    /// Probed physical GPU adapter name or software fallback label.
    pub(crate) device_name: String,
    /// True when real OS GPU hardware compiled the pipelines.
    #[get(type(copy))]
    pub(crate) hardware_gpu: bool,
    /// True when persistent disk-backed binary shader archive caching is active on this device.
    #[get(type(copy))]
    pub(crate) binary_archive_enabled: bool,
    /// True when compiled pipeline binaries were loaded from disk archive instead of fresh compilation.
    #[get(type(copy))]
    pub(crate) binary_archive_hit: bool,
    /// True when this call hit the process-wide warm in-memory PSO cache with zero recompilation.
    #[get(type(copy))]
    pub(crate) cache_hit: bool,
    /// Total built-in shader pipeline programs registered for precompilation.
    #[get(type(copy))]
    pub(crate) total_programs: usize,
    /// Number of shader pipeline programs currently ready for zero-hitch rendering.
    #[get(type(copy))]
    pub(crate) ready_programs: usize,
    /// Number of shader programs compiled into live hardware GPU pipeline state objects.
    #[get(type(copy))]
    pub(crate) hardware_compiled_programs: usize,
    /// Cold first-time compilation duration across all shader programs in microseconds.
    #[get(type(copy))]
    pub(crate) cold_compile_us: u64,
    /// Measured wall-clock duration of this specific `precompile_shaders` invocation in microseconds.
    #[get(type(copy))]
    pub(crate) last_call_us: u64,
    /// Detailed per-shader cache entries ordered by `ShaderProgramId`.
    pub(crate) entries: Vec<ShaderProgramCacheEntry>,
}

/// Persistent reusable scratch buffers and resident R8 glyph / cached image atlas eliminating per-frame heap churn in `compile_display_list_direct_gpu_batch`.
#[derive(Debug, Default)]
pub(crate) struct DirectGpuCompilerScratch {
    /// Reusable physical clip, safe-inner, and rounded-clip bit stack.
    pub(crate) clip_stack: Vec<(Rect, Rect, u16)>,
    /// Reusable emitted monochrome glyph primitive indices paired with `GlyphKey`.
    pub(crate) glyph_fixups: Vec<(usize, GlyphKey)>,
    /// Reusable emitted image primitive indices paired with frame image-slice slots.
    pub(crate) image_fixups: Vec<(usize, usize)>,
    /// Reusable contiguous RGBA8 byte pool storing expanded cluster and color-emoji bitmaps.
    pub(crate) cluster_rgba_pool: Vec<u8>,
    /// Metadata `(width, height, byte_start, byte_end)` indexing `cluster_rgba_pool`.
    pub(crate) cluster_metas: Vec<(u32, u32, usize, usize)>,
    /// Reusable emitted cluster-image primitive indices paired with `cluster_metas` indices.
    pub(crate) cluster_image_fixups: Vec<(usize, usize)>,
    /// Reusable per-frame deduplication map for cluster and color-emoji bitmaps.
    pub(crate) cluster_image_map: HashMap<(u64, u64), usize>,
    /// Reusable per-line glyph placement scratch buffer.
    pub(crate) line_glyphs: Vec<DirectGpuLineGlyphEntry>,
    /// Reusable BiDi/shaped visual cluster buffer.
    pub(crate) visual_clusters: Vec<(usize, usize, usize, usize, bool, f32)>,
    /// Resident shelf-packed R8 monochrome glyph atlas avoiding per-frame `pack_rgba_atlas` rebuilds.
    pub(crate) r8_glyph_atlas: IncrementalGpuGlyphAtlas,
    /// Identity address of the last `GlyphAtlas` synchronized into `r8_glyph_atlas`.
    pub(crate) last_glyph_atlas_addr: usize,
    /// Last observed `GlyphAtlas::get_revision()` for `last_glyph_atlas_addr`.
    pub(crate) last_glyph_atlas_rev: u64,
    /// Last observed `GlyphAtlas::len()` for `last_glyph_atlas_addr`.
    pub(crate) last_glyph_atlas_len: usize,
    /// Content fingerprint of the most recently packed RGBA8 frame image atlas.
    pub(crate) cached_image_fingerprint: u64,
    /// Backing width of the cached RGBA8 frame image atlas.
    pub(crate) cached_image_width: u32,
    /// Backing height of the cached RGBA8 frame image atlas.
    pub(crate) cached_image_height: u32,
    /// Revision tag of the cached RGBA8 frame image atlas.
    pub(crate) cached_image_revision: u64,
    /// Cached normalized UV rectangles matching `cached_image_pixels`.
    pub(crate) cached_image_uvs: Vec<[u16; 4]>,
    /// Cached packed RGBA8 frame image atlas bytes avoiding redundant CPU resampling.
    pub(crate) cached_image_pixels: Vec<u8>,
}
