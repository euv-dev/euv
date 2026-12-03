use super::*;

/// Safe optional coordinate accessor and builder helpers for `GpuComputeSceneInput`.
impl GpuComputeSceneInput {
    /// Returns the optional pointer hit-test coordinate `[x, y]` without unwrapping.
    ///
    /// # Returns
    ///
    /// - `Option<[f32; 2]>` - Pointer coordinate when hit-testing is requested.
    #[must_use]
    pub fn pick_point_value(&self) -> Option<[f32; 2]> {
        let Self { pick_point, .. } = *self;
        pick_point
    }
}

/// Default initialization probing native hardware compute support with automatic CPU reference parity fallback.
impl Default for GpuComputeLayoutEngine {
    /// Probes the active host for hardware compute pipelines and creates a ready `GpuComputeLayoutEngine`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized GPU compute layout engine.
    fn default() -> Self {
        Self::probe()
    }
}

/// Hardware initialization, persistent buffer management, and compute layout dispatch for `GpuComputeLayoutEngine`.
impl GpuComputeLayoutEngine {
    /// Probes physical Apple Metal compute pipelines when available, falling back cleanly to CPU reference parity.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready compute layout engine.
    #[must_use]
    pub fn probe() -> Self {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        {
            let cache: &MetalComputePipelineCache = init_metal_compute_cache();
            if cache.device != 0
                && cache.queue != 0
                && cache.measure_pso != 0
                && cache.solve_pso != 0
                && cache.cull_emit_pso != 0
                && cache.hit_test_pso != 0
            {
                return Self {
                    backend_kind: GpuComputeBackendKind::MetalHardware,
                    device_handle: mtl_retain_handle(cache.device),
                    queue_handle: mtl_retain_handle(cache.queue),
                    input_buffer_handle: 0,
                    input_contents_ptr: 0,
                    output_buffer_handle: 0,
                    output_contents_ptr: 0,
                    visual_buffer_handle: 0,
                    visual_contents_ptr: 0,
                    primitive_buffer_handle: 0,
                    primitive_contents_ptr: 0,
                    indirect_buffer_handle: 0,
                    indirect_contents_ptr: 0,
                    hit_buffer_handle: 0,
                    hit_contents_ptr: 0,
                    allocated_node_capacity: 0,
                    offscreen_texture_handle: 0,
                    offscreen_width: 0,
                    offscreen_height: 0,
                    total_dispatches: 0,
                };
            }
        }
        Self::cpu_reference_only()
    }

    /// Creates a deterministic CPU reference compute parity engine that never invokes hardware GPU APIs.
    ///
    /// # Returns
    ///
    /// - `Self` - CPU reference parity compute engine.
    #[must_use]
    pub fn cpu_reference_only() -> Self {
        Self {
            backend_kind: GpuComputeBackendKind::CpuReferenceParity,
            device_handle: 0,
            queue_handle: 0,
            input_buffer_handle: 0,
            input_contents_ptr: 0,
            output_buffer_handle: 0,
            output_contents_ptr: 0,
            visual_buffer_handle: 0,
            visual_contents_ptr: 0,
            primitive_buffer_handle: 0,
            primitive_contents_ptr: 0,
            indirect_buffer_handle: 0,
            indirect_contents_ptr: 0,
            hit_buffer_handle: 0,
            hit_contents_ptr: 0,
            allocated_node_capacity: 0,
            offscreen_texture_handle: 0,
            offscreen_width: 0,
            offscreen_height: 0,
            total_dispatches: 0,
        }
    }

    /// Returns `true` when physical GPU compute pipelines are compiled and ready for dispatch.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when executing on physical hardware compute pipelines.
    #[must_use]
    pub fn is_hardware_compute_ready(&self) -> bool {
        self.get_backend_kind() == GpuComputeBackendKind::MetalHardware
            && self.get_device_handle() != 0
            && self.get_queue_handle() != 0
    }

    /// Executes the 4-kernel GPU compute layout pipeline and optionally renders compacted primitives via indirect draw into an offscreen target.
    ///
    /// # Arguments
    ///
    /// - `&GpuComputeSceneInput` - Flat BFS layout inputs, styles, and level offsets.
    /// - `bool` - When `true`, also executes hardware `drawPrimitives:indirectBuffer:` into an offscreen `MTLTexture`.
    ///
    /// # Returns
    ///
    /// - `GpuComputeDispatchResult` - Resolved layout outputs, compacted primitives, indirect draw args, hit-test result, and GPU timing telemetry.
    pub fn dispatch(
        &mut self,
        scene: &GpuComputeSceneInput,
        render_offscreen: bool,
    ) -> GpuComputeDispatchResult {
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        if self.is_hardware_compute_ready()
            && let Some(hw_res) = metal_execute_compute_layout(self, scene, render_offscreen)
        {
            return hw_res;
        }
        let _: bool = render_offscreen;
        let Self {
            total_dispatches, ..
        } = self;
        *total_dispatches = total_dispatches.wrapping_add(1);
        execute_cpu_reference_compute(scene)
    }

    /// Ensures persistent Metal compute buffers can hold at least `node_count` BFS nodes without per-frame reallocation.
    ///
    /// # Arguments
    ///
    /// - `usize` - Required minimum node capacity.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub(crate) fn ensure_metal_buffers(&mut self, node_count: usize) {
        let dev: usize = self.get_device_handle();
        if dev == 0 {
            return;
        }
        let Self {
            input_buffer_handle,
            input_contents_ptr,
            output_buffer_handle,
            output_contents_ptr,
            visual_buffer_handle,
            visual_contents_ptr,
            primitive_buffer_handle,
            primitive_contents_ptr,
            indirect_buffer_handle,
            indirect_contents_ptr,
            hit_buffer_handle,
            hit_contents_ptr,
            allocated_node_capacity,
            ..
        } = self;
        if *indirect_buffer_handle == 0 {
            let (buf, ptr): (usize, usize) =
                metal_alloc_shared_buffer(dev, size_of::<GpuDrawIndirectArgs>());
            *indirect_buffer_handle = buf;
            *indirect_contents_ptr = ptr;
        }
        if *hit_buffer_handle == 0 {
            let (buf, ptr): (usize, usize) = metal_alloc_shared_buffer(dev, size_of::<u32>());
            *hit_buffer_handle = buf;
            *hit_contents_ptr = ptr;
        }
        if node_count <= *allocated_node_capacity && *input_buffer_handle != 0 {
            return;
        }
        let target_cap: usize = node_count.max(64).next_power_of_two();
        release_native_gpu_object(*input_buffer_handle);
        release_native_gpu_object(*output_buffer_handle);
        release_native_gpu_object(*visual_buffer_handle);
        release_native_gpu_object(*primitive_buffer_handle);
        let (in_buf, in_ptr): (usize, usize) = metal_alloc_shared_buffer(
            dev,
            target_cap.saturating_mul(size_of::<GpuLayoutNodeInput>()),
        );
        let (out_buf, out_ptr): (usize, usize) = metal_alloc_shared_buffer(
            dev,
            target_cap.saturating_mul(size_of::<GpuLayoutNodeOutput>()),
        );
        let (vis_buf, vis_ptr): (usize, usize) = metal_alloc_shared_buffer(
            dev,
            target_cap.saturating_mul(size_of::<GpuVisualStyleInput>()),
        );
        let (prim_buf, prim_ptr): (usize, usize) = metal_alloc_shared_buffer(
            dev,
            target_cap.saturating_mul(size_of::<GpuPrimitiveInstance>()),
        );
        *input_buffer_handle = in_buf;
        *input_contents_ptr = in_ptr;
        *output_buffer_handle = out_buf;
        *output_contents_ptr = out_ptr;
        *visual_buffer_handle = vis_buf;
        *visual_contents_ptr = vis_ptr;
        *primitive_buffer_handle = prim_buf;
        *primitive_contents_ptr = prim_ptr;
        *allocated_node_capacity = target_cap;
    }

    /// Ensures the offscreen `BGRA8Unorm` `MTLTexture` matches `(width, height)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Desired offscreen texture width in pixels.
    /// - `u32` - Desired offscreen texture height in pixels.
    /// - `bool` - Whether the active Metal device has unified shared memory.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub(crate) fn ensure_offscreen_texture(
        &mut self,
        width: u32,
        height: u32,
        has_unified_memory: bool,
    ) {
        let dev: usize = self.get_device_handle();
        let Self {
            offscreen_texture_handle,
            offscreen_width,
            offscreen_height,
            ..
        } = self;
        if *offscreen_texture_handle != 0
            && *offscreen_width == width
            && *offscreen_height == height
        {
            return;
        }
        release_native_gpu_object(*offscreen_texture_handle);
        *offscreen_texture_handle =
            metal_create_offscreen_render_texture(dev, width, height, has_unified_memory);
        *offscreen_width = width;
        *offscreen_height = height;
    }
}

/// Releases retained native Metal compute buffers and offscreen render textures cleanly on drop.
impl Drop for GpuComputeLayoutEngine {
    /// Releases all retained GPU compute buffers, offscreen textures, queue, and device handles.
    fn drop(&mut self) {
        let Self {
            device_handle,
            queue_handle,
            input_buffer_handle,
            output_buffer_handle,
            visual_buffer_handle,
            primitive_buffer_handle,
            indirect_buffer_handle,
            hit_buffer_handle,
            offscreen_texture_handle,
            ..
        } = self;
        release_native_gpu_object(*offscreen_texture_handle);
        release_native_gpu_object(*hit_buffer_handle);
        release_native_gpu_object(*indirect_buffer_handle);
        release_native_gpu_object(*primitive_buffer_handle);
        release_native_gpu_object(*visual_buffer_handle);
        release_native_gpu_object(*output_buffer_handle);
        release_native_gpu_object(*input_buffer_handle);
        release_native_gpu_object(*queue_handle);
        release_native_gpu_object(*device_handle);
    }
}
