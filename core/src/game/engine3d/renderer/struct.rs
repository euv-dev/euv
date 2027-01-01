use super::*;

/// Per-worker atomic pending pointer eliminating shared-mutex contention and cache-line false sharing in `Engine3dWorkerPool`.
#[cfg(not(target_arch = "wasm32"))]
#[repr(align(128))]
#[derive(Debug, Default)]
pub(crate) struct Engine3dWorkerSlot {
    /// Stack-pinned job pointer awaiting an exclusive worker claim (`0` when idle or claimed).
    pub(crate) pending: AtomicUsize,
    /// Non-zero while this worker thread can accept dispatches; cleared before a panicking worker exits.
    pub(crate) alive: AtomicUsize,
    /// Set to `true` only while this worker is actively spinning/executing and cleared via a `SeqCst` Dekker barrier before `park()`, so callers skip `unpark()` during active spins and default to waking non-spinning workers.
    pub(crate) spinning: AtomicBool,
}

/// Shared lock-free dispatch state coordinating caller and persistent 3D background workers.
#[cfg(not(target_arch = "wasm32"))]
#[repr(align(128))]
#[derive(Debug)]
pub(crate) struct Engine3dPoolShared {
    /// Signals background workers to exit cleanly when the pool is dropped.
    pub(crate) shutdown: AtomicBool,
    /// Per-worker wakeup slots (`len == worker_count`).
    pub(crate) slots: Vec<Engine3dWorkerSlot>,
}

/// Active work-stealing range job executed synchronously across caller and persistent 3D worker threads with 128-byte isolated atomics.
#[cfg(not(target_arch = "wasm32"))]
#[repr(align(128))]
#[derive(Debug)]
pub(crate) struct Engine3dJob {
    /// Type-erased chunk execution trampoline.
    pub(crate) trampoline: fn(usize, usize, usize),
    /// Caller-pinned closure reference encoded as `usize`.
    pub(crate) ctx_ptr: usize,
    /// Total number of items in the dispatched range.
    pub(crate) total_items: usize,
    /// Number of items per dynamic work-stealing chunk.
    pub(crate) chunk_size: usize,
    /// Total chunks to claim (`total_items.div_ceil(chunk_size)`).
    pub(crate) total_chunks: usize,
    /// Active participant thread count (caller + dispatched workers) for guided chunk sizing.
    pub(crate) participant_count: usize,
    /// Calling thread handle unparked by the final completing worker when the parked marker is set.
    pub(crate) caller_thread: Thread,
    /// Cache-line-isolated outstanding invitation count with the caller-parked marker in its high bit.
    pub(crate) completion: AlignedAtomicUsize,
    /// Cache-line-isolated atomic cursor of the next unclaimed chunk index.
    pub(crate) next_chunk: AlignedAtomicUsize,
}

/// Unwind-safe cleanup guard keeping every published job pointer and in-flight completion valid until worker invitations are withdrawn.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Engine3dDispatchCleanup<'a> {
    /// Shared atomic dispatch state containing the published worker slots.
    pub(crate) shared: &'a Engine3dPoolShared,
    /// Caller-pinned job whose lifetime must outlast every claimed worker.
    pub(crate) job: &'a Engine3dJob,
    /// Worker slots that received this job invitation.
    pub(crate) dispatched_slots: &'a [usize],
}

/// Lock-free RAII guard releasing `Engine3dWorkerPool::dispatch_active` on exit or unwind.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Engine3dDispatchLockGuard<'a> {
    /// Atomic re-entrancy guard flag owned by the worker pool.
    pub(crate) active: &'a AtomicBool,
}

/// Persistent warm thread pool eliminating per-frame OS thread spawns in `Renderer3D`.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub(crate) struct Engine3dWorkerPool {
    /// Number of background worker threads (excluding the calling thread).
    pub(crate) worker_count: usize,
    /// Lock-free re-entrancy guard serializing top-level dispatches with a single atomic CAS.
    pub(crate) dispatch_active: AtomicBool,
    /// Shared lock-free atomic dispatch state and per-worker wakeup slots.
    pub(crate) shared: Arc<Engine3dPoolShared>,
    /// Owned persistent background worker thread handles used for sub-microsecond `unpark()` wakes.
    pub(crate) handles: Vec<JoinHandle<()>>,
}

/// Per-frame telemetry emitted by `Renderer3D` for live FPS/RT/LOD/Nanite/culling diagnostics.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct RenderStats3D {
    /// Internal rasterized framebuffer width in pixels.
    #[get(type(copy))]
    pub(crate) render_width: u32,
    /// Internal rasterized framebuffer height in pixels.
    #[get(type(copy))]
    pub(crate) render_height: u32,
    /// Active objects rendered inside frustum & chunk stream radius.
    #[get(type(copy))]
    pub(crate) visible_objects: usize,
    /// Objects rejected by 6-plane frustum culling or chunk draw distance.
    #[get(type(copy))]
    pub(crate) culled_objects: usize,
    /// Deduplicated GPU instancing draw batches.
    #[get(type(copy))]
    pub(crate) instanced_batches: usize,
    /// Triangles rasterized after backface culling.
    #[get(type(copy))]
    pub(crate) triangles_drawn: usize,
    /// BVH shadow/reflection/GI rays traced during this frame.
    #[get(type(copy))]
    pub(crate) rays_traced: usize,
    /// Total BVH nodes active in the acceleration structure.
    #[get(type(copy))]
    pub(crate) bvh_nodes: usize,
    /// Objects rendered at simplified distant LOD (`LOD1+`).
    #[get(type(copy))]
    pub(crate) lod_simplified_objects: usize,
    /// Nanite-style meshlet clusters drawn this frame.
    #[get(type(copy))]
    pub(crate) meshlets_drawn: usize,
    /// Nanite-style meshlet clusters culled by frustum or backface normal cones.
    #[get(type(copy))]
    pub(crate) meshlets_culled: usize,
    /// Objects occluded by the conservative Hi-Z occlusion pyramid pre-pass.
    #[get(type(copy))]
    pub(crate) hiz_culled_objects: usize,
    /// Active occupied cells inside the world-space Lumen Radiance Cache.
    #[get(type(copy))]
    pub(crate) lumen_cache_cells: usize,
    /// Active point and spot lights binned into the 16x9x16 clustered froxel grid.
    #[get(type(copy))]
    pub(crate) active_local_lights: usize,
    /// Depth-tested 3D Niagara particles composited this frame.
    #[get(type(copy))]
    pub(crate) particles_drawn: usize,
    /// Coarse RT probes reused via analytical motion-vector temporal reprojection.
    #[get(type(copy))]
    pub(crate) probe_reproj_hits: usize,
}

/// Precomputed 64-byte cache-line-aligned screen-space triangle rasterization setup record for branchless parallel tiled G-Buffer rasterization.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RasterTri2D {
    /// Inclusive clamped top scanline index after horizontal-edge clipping.
    pub(crate) min_y: i32,
    /// Inclusive clamped bottom scanline index after horizontal-edge clipping.
    pub(crate) max_y: i32,
    /// Inclusive clamped left pixel coordinate.
    pub(crate) min_x: i32,
    /// Horizontal bounding-box span width (`max_x - min_x`).
    pub(crate) span_max: i32,
    /// Index into `shaded_tris`.
    pub(crate) tri_id: u32,
    /// Reverse-Z `1/w` evaluated at `(min_x + 0.5, min_y + 0.5)`.
    pub(crate) inv_w_start: f32,
    /// Horizontal `1/w` derivative per pixel.
    pub(crate) d_inv_w_dx: f32,
    /// Vertical `1/w` derivative per scanline.
    pub(crate) d_inv_w_dy: f32,
    /// Pre-classified branchless edge intercepts `[left0, left1, right0, right1]` at `min_y`.
    pub(crate) edges: [f32; 4],
    /// Per-scanline vertical increments `[dleft0, dleft1, dright0, dright1]`.
    pub(crate) dedges: [f32; 4],
}

/// Precomputed per-triangle Cook-Torrance GGX PBR shading record referenced by deferred G-Buffer indices.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GShadeTri {
    /// Camera-facing unit shading normal.
    pub(crate) shade_n: Vec3,
    /// Material linear base albedo.
    pub(crate) mat_base: Vec3,
    /// Material linear emissive radiance.
    pub(crate) mat_emissive: Vec3,
    /// Precomputed hemisphere sky ambient tint.
    pub(crate) ambient_sky: Vec3,
    /// Precomputed Schlick base specular reflectance `F0 = lerp(0.04, albedo, metallic)`.
    pub(crate) f0: Vec3,
    /// Clamped directional sun Lambertian term `max(N·L, 0)`.
    pub(crate) n_dot_l: f32,
    /// GGX roughness squared (`alpha^2 = roughness^4`).
    pub(crate) alpha2: f32,
    /// Energy-conserving diffuse scale `(1.0 - metallic)`.
    pub(crate) diffuse_scale: f32,
    /// Surface base reflectivity weight `[0.0, 1.0]`.
    pub(crate) mat_refl: f32,
    /// Surface metallic scalar `[0.0, 1.0]`.
    pub(crate) metallic: f32,
    /// Whether this surface traces specular reflections.
    pub(crate) do_refl: bool,
    /// Procedural surface detail mode attached to the triangle's material.
    pub(crate) surface_detail: SurfaceDetailMode,
    /// Optional index into `smooth_tris` (`u32::MAX` selects the flat legacy fast path).
    pub(crate) smooth_idx: u32,
}

/// Perspective-correct per-vertex triangle attribute record enabling smooth normal/tangent/UV/color interpolation and full Blender Principled BSDF shading.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GSmoothTri {
    /// Clipped screen-space X coordinates `[sx0, sx1, sx2]`.
    pub(crate) screen_x: [f32; 3],
    /// Clipped screen-space Y coordinates `[sy0, sy1, sy2]`.
    pub(crate) screen_y: [f32; 3],
    /// Reciprocal clip W values `[inv_w0, inv_w1, inv_w2]` for perspective-correct interpolation.
    pub(crate) inv_w: [f32; 3],
    /// Reciprocal twice signed screen area `1.0 / area`.
    pub(crate) inv_area: f32,
    /// Per-vertex world-space unit surface normals.
    pub(crate) normals: [Vec3; 3],
    /// Per-vertex world-space tangent vectors `[tx, ty, tz, handedness_sign]`.
    pub(crate) tangents: [[f32; 4]; 3],
    /// Per-vertex primary UV coordinates (`TEXCOORD_0`).
    pub(crate) uv0: [[f32; 2]; 3],
    /// Per-vertex secondary UV coordinates (`TEXCOORD_1`).
    pub(crate) uv1: [[f32; 2]; 3],
    /// Per-vertex unpacked linear RGBA vertex colors (`COLOR_0`).
    pub(crate) color0: [[f32; 4]; 3],
    /// Optional index into `World3D::principled_materials` (`u32::MAX` uses legacy `PbrMaterial` with smooth normals).
    pub(crate) principled_material_id: u32,
    /// Whether back-facing fragments invert the interpolated normal (`double_sided`).
    pub(crate) double_sided: bool,
}

/// Clipped near-plane triangle vertex carrying clip position, world position, and original triangle barycentric weights.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ClippedBaryVert {
    /// Homogeneous clip-space position `(x, y, z, w)`.
    pub(crate) clip_pos: [f32; 4],
    /// Interpolated world-space position.
    pub(crate) world_pos: Vec3,
    /// Original source-triangle barycentric weights `[b0, b1, b2]`.
    pub(crate) bary: [f32; 3],
}

/// Structure-of-Arrays coarse deferred ray-tracing probe grid enabling contiguous SIMD bilateral denoise and upsampling.
#[derive(Clone, Debug, Default)]
pub(crate) struct RtProbeGridSoa {
    /// Sun visibility factor per probe (`1.0` lit, `0.22` shadowed).
    pub(crate) shadow: Vec<f32>,
    /// Traced reflection linear red radiance.
    pub(crate) refl_r: Vec<f32>,
    /// Traced reflection linear green radiance.
    pub(crate) refl_g: Vec<f32>,
    /// Traced reflection linear blue radiance.
    pub(crate) refl_b: Vec<f32>,
    /// Colored indirect Lumen GI bounce red radiance.
    pub(crate) gi_r: Vec<f32>,
    /// Colored indirect Lumen GI bounce green radiance.
    pub(crate) gi_g: Vec<f32>,
    /// Colored indirect Lumen GI bounce blue radiance.
    pub(crate) gi_b: Vec<f32>,
    /// Ambient occlusion factor in `[0.42, 1.0]`.
    pub(crate) ao: Vec<f32>,
    /// Camera-space linear depth at probe center.
    pub(crate) depth: Vec<f32>,
    /// Surface normal X for bilateral edge stopping.
    pub(crate) nx: Vec<f32>,
    /// Surface normal Y for bilateral edge stopping.
    pub(crate) ny: Vec<f32>,
    /// Surface normal Z for bilateral edge stopping.
    pub(crate) nz: Vec<f32>,
    /// World-space surface X coordinate for temporal probe reprojection validation.
    pub(crate) world_x: Vec<f32>,
    /// World-space surface Y coordinate for temporal probe reprojection validation.
    pub(crate) world_y: Vec<f32>,
    /// World-space surface Z coordinate for temporal probe reprojection validation.
    pub(crate) world_z: Vec<f32>,
    /// Non-zero when this probe sits on valid scene geometry.
    pub(crate) valid: Vec<u8>,
}

/// Fixed-capacity L1-stack single-row SoA probe buffer (`gw <= PROBE_ROW_STACK_CAP`) enabling zero-allocation streaming bilateral denoising inside `shade_deferred_band`.
#[derive(Clone, Debug)]
pub(crate) struct RtProbeRowStack {
    /// Sun visibility factor across one probe row.
    pub(crate) shadow: [f32; PROBE_ROW_STACK_CAP],
    /// Reflection linear red radiance across one probe row.
    pub(crate) refl_r: [f32; PROBE_ROW_STACK_CAP],
    /// Reflection linear green radiance across one probe row.
    pub(crate) refl_g: [f32; PROBE_ROW_STACK_CAP],
    /// Reflection linear blue radiance across one probe row.
    pub(crate) refl_b: [f32; PROBE_ROW_STACK_CAP],
    /// Colored Lumen GI red radiance across one probe row.
    pub(crate) gi_r: [f32; PROBE_ROW_STACK_CAP],
    /// Colored Lumen GI green radiance across one probe row.
    pub(crate) gi_g: [f32; PROBE_ROW_STACK_CAP],
    /// Colored Lumen GI blue radiance across one probe row.
    pub(crate) gi_b: [f32; PROBE_ROW_STACK_CAP],
    /// Ambient occlusion factor across one probe row.
    pub(crate) ao: [f32; PROBE_ROW_STACK_CAP],
    /// Linear probe depth across one probe row.
    pub(crate) depth: [f32; PROBE_ROW_STACK_CAP],
    /// Surface normal X across one probe row.
    pub(crate) nx: [f32; PROBE_ROW_STACK_CAP],
    /// Surface normal Y across one probe row.
    pub(crate) ny: [f32; PROBE_ROW_STACK_CAP],
    /// Surface normal Z across one probe row.
    pub(crate) nz: [f32; PROBE_ROW_STACK_CAP],
    /// Validity flags (`0` sky, `1` geometry) across one probe row.
    pub(crate) valid: [u8; PROBE_ROW_STACK_CAP],
}

/// Per-thread persistent L1-hot 2-row probe denoise scratch avoiding 25 KB per-band stack zero-initialization and reusing denoised boundary rows across contiguous chunks.
#[derive(Clone, Debug)]
pub(crate) struct RtProbeRowScratch {
    /// Monotonic frame generation tag invalidating cached rows across frames.
    pub(crate) frame_gen: u64,
    /// Probe row index cached in `buf_a` (`usize::MAX` if invalid).
    pub(crate) cached_gy_a: usize,
    /// Probe row index cached in `buf_b` (`usize::MAX` if invalid).
    pub(crate) cached_gy_b: usize,
    /// First L1-hot denoised probe row buffer.
    pub(crate) buf_a: RtProbeRowStack,
    /// Second L1-hot denoised probe row buffer.
    pub(crate) buf_b: RtProbeRowStack,
}

/// Zero-copy borrowed view over one contiguous row of SoA RT probes (stack-denoised or wide pre-denoised) storing pre-validated raw pointers and a shared maximum index to eliminate per-corner slice bounds checks.
#[derive(Clone, Copy)]
pub(crate) struct RtProbeRowView<'a> {
    /// Sun visibility pointer for this row.
    pub(crate) shadow: *const f32,
    /// Reflection red pointer.
    pub(crate) refl_r: *const f32,
    /// Reflection green pointer.
    pub(crate) refl_g: *const f32,
    /// Reflection blue pointer.
    pub(crate) refl_b: *const f32,
    /// Lumen GI red pointer.
    pub(crate) gi_r: *const f32,
    /// Lumen GI green pointer.
    pub(crate) gi_g: *const f32,
    /// Lumen GI blue pointer.
    pub(crate) gi_b: *const f32,
    /// Ambient occlusion pointer.
    pub(crate) ao: *const f32,
    /// Linear depth pointer.
    pub(crate) depth: *const f32,
    /// Normal X pointer.
    pub(crate) nx: *const f32,
    /// Normal Y pointer.
    pub(crate) ny: *const f32,
    /// Normal Z pointer.
    pub(crate) nz: *const f32,
    /// Validity flags pointer.
    pub(crate) valid: *const u8,
    /// Maximum in-bounds column index valid across all 13 pointers.
    pub(crate) max_idx: usize,
    /// Lifetime anchor tying all 13 pointers to the borrowed backing row.
    pub(crate) marker: PhantomData<&'a [f32]>,
}

/// 16-byte-aligned 2x2 bilinear probe cell packed into 4-lane SIMD arrays and cached across consecutive horizontal pixels sharing `(gx0, gx1, tid)`.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub(crate) struct CachedProbeCell {
    /// Four corner linear depths `[p00, p10, p01, p11]`.
    pub(crate) depth: [f32; 4],
    /// Four corner sun visibility factors.
    pub(crate) shadow: [f32; 4],
    /// Four corner reflection linear red samples.
    pub(crate) refl_r: [f32; 4],
    /// Four corner reflection linear green samples.
    pub(crate) refl_g: [f32; 4],
    /// Four corner reflection linear blue samples.
    pub(crate) refl_b: [f32; 4],
    /// Four corner GI linear red samples.
    pub(crate) gi_r: [f32; 4],
    /// Four corner GI linear green samples.
    pub(crate) gi_g: [f32; 4],
    /// Four corner GI linear blue samples.
    pub(crate) gi_b: [f32; 4],
    /// Four corner ambient occlusion samples.
    pub(crate) ao: [f32; 4],
    /// Four corner bilateral depth tolerance scale (`0.58` high-agreement, `0.20` low-agreement).
    pub(crate) tol_scale: [f32; 4],
    /// Four corner bilateral depth tolerance bias (`2.4` high-agreement, `0.75` low-agreement).
    pub(crate) tol_bias: [f32; 4],
    /// Four corner SIMD validity bitmasks (`0xFFFF_FFFF` when corner passes normal test, else `0`).
    pub(crate) valid_u32: [u32; 4],
    /// Compact 4-bit corner validity mask (`0` triggers immediate edge fallback).
    pub(crate) vmask: u8,
}

/// 16-byte-aligned 32-pixel L1-hot Structure-of-Arrays run scratch decoupling probe bilateral upsampling from zero-spill specialized PBR shading kernels.
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub(crate) struct RunScratch32 {
    /// Linear camera depth for up to 32 contiguous pixels of one triangle.
    pub(crate) depths: [f32; 32],
    /// Interpolated sun shadow factor for up to 32 pixels.
    pub(crate) shadow: [f32; 32],
    /// Interpolated reflection linear red for up to 32 pixels.
    pub(crate) refl_r: [f32; 32],
    /// Interpolated reflection linear green for up to 32 pixels.
    pub(crate) refl_g: [f32; 32],
    /// Interpolated reflection linear blue for up to 32 pixels.
    pub(crate) refl_b: [f32; 32],
    /// Interpolated Lumen GI linear red for up to 32 pixels.
    pub(crate) gi_r: [f32; 32],
    /// Interpolated Lumen GI linear green for up to 32 pixels.
    pub(crate) gi_g: [f32; 32],
    /// Interpolated Lumen GI linear blue for up to 32 pixels.
    pub(crate) gi_b: [f32; 32],
    /// Interpolated ambient occlusion for up to 32 pixels.
    pub(crate) ao: [f32; 32],
}

/// Writable 4-pixel scanline slice targets and optional quarter-res HDR bloom slot for `shade_span_4x_specialized`.
pub(crate) struct SpanShadeOut<'a> {
    /// 16-byte RGBA8 destination span.
    pub(crate) rgba: &'a mut [u8],
    /// 4-byte Rec.601 luma destination span.
    pub(crate) luma: &'a mut [u8],
    /// Optional `(lane_index, bloom_cell)` HDR excess radiance slot.
    pub(crate) bloom: Option<(usize, &'a mut [f32; 4])>,
}

/// Writable full-scanline color, luma, and quarter-res bloom buffers passed to 32-pixel run shaders.
pub(crate) struct RunRowOut<'a> {
    /// Full scanline RGBA8 output slice.
    pub(crate) color: &'a mut [u8],
    /// Full scanline Rec.601 luma output slice.
    pub(crate) luma: &'a mut [u8],
    /// Whether bloom extraction is active on this scanline (`(py & 3) == 0`).
    pub(crate) write_bloom: bool,
    /// Starting index of this scanline's bloom row inside `bloom_band`.
    pub(crate) bloom_off: usize,
    /// Writable quarter-resolution HDR bloom band slice.
    pub(crate) bloom_band: &'a mut [[f32; 4]],
    /// Pre-baked hemi-octahedral atmospheric sky dome LUT for animated ocean reflections.
    pub(crate) sky_lut: &'a [[f32; 3]],
    /// Precomputed L1-resident ACES filmic + sRGB gamma LUT (`ACES3D_LUT_SIZE`).
    pub(crate) aces_lut: &'a [u8],
}

/// Shared read-only probe rows and horizontal bilinear stepping context for `upsample_run_probes_32` and `shade_tri_run_4x`.
#[derive(Clone, Copy)]
pub(crate) struct ProbeBandContext<'a> {
    /// Top denoised probe row view `gy0`.
    pub(crate) top_row: &'a RtProbeRowView<'a>,
    /// Bottom denoised probe row view `gy1`.
    pub(crate) bottom_row: &'a RtProbeRowView<'a>,
    /// Vertical bilinear weight for `r0`.
    pub(crate) wy0: f32,
    /// Vertical bilinear weight for `r1`.
    pub(crate) wy1: f32,
    /// Maximum valid coarse probe column index `gw - 1`.
    pub(crate) gw_max: usize,
    /// Doubled integer probe stride `rt_step * 2`.
    pub(crate) step2_i32: i32,
    /// Precomputed fractional horizontal lookup table indexed by `sub_x`.
    pub(crate) fx_lut: &'a [f32; 16],
}

/// Raw writable base addresses for lock-free disjoint-tile writes into `RtProbeGridSoa`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RtProbeGridMutPtrs {
    /// Base pointer for `shadow`.
    pub(crate) shadow: RawAddr,
    /// Base pointer for `refl_r`.
    pub(crate) refl_r: RawAddr,
    /// Base pointer for `refl_g`.
    pub(crate) refl_g: RawAddr,
    /// Base pointer for `refl_b`.
    pub(crate) refl_b: RawAddr,
    /// Base pointer for `gi_r`.
    pub(crate) gi_r: RawAddr,
    /// Base pointer for `gi_g`.
    pub(crate) gi_g: RawAddr,
    /// Base pointer for `gi_b`.
    pub(crate) gi_b: RawAddr,
    /// Base pointer for `ao`.
    pub(crate) ao: RawAddr,
    /// Base pointer for `depth`.
    pub(crate) depth: RawAddr,
    /// Base pointer for `nx`.
    pub(crate) nx: RawAddr,
    /// Base pointer for `ny`.
    pub(crate) ny: RawAddr,
    /// Base pointer for `nz`.
    pub(crate) nz: RawAddr,
    /// Base pointer for `world_x`.
    pub(crate) world_x: RawAddr,
    /// Base pointer for `world_y`.
    pub(crate) world_y: RawAddr,
    /// Base pointer for `world_z`.
    pub(crate) world_z: RawAddr,
    /// Base pointer for `valid`.
    pub(crate) valid: RawAddr,
}

/// Shared read-only inputs for fused Barrier 1 tiled rasterization and L1-hot coherent 2x2 probe packet tracing.
pub(crate) struct TileRasterProbeInputs<'a> {
    /// Screen-space triangle setup records.
    pub(crate) raster_tris: &'a [RasterTri2D],
    /// Flat CSR prefix offsets per tile (`len == total_tiles + 1`).
    pub(crate) tile_offsets: &'a [u32],
    /// Binned triangle indices into `raster_tris`.
    pub(crate) tile_tri_indices: &'a [u32],
    /// Precomputed GGX triangle shading records.
    pub(crate) shaded_tris: &'a [GShadeTri],
    /// Static world BVH4/BVH8 acceleration structure.
    pub(crate) static_bvh: &'a Bvh3D,
    /// Active object-space dynamic raytracing instances.
    pub(crate) dyn_instances: &'a [DynamicRayInstance],
    /// Aggregate world-space bounding box enclosing all active `dyn_instances`.
    pub(crate) dyn_bounds: AxisAlignedBox3D,
    /// Local-space BVH4/BVH8 cache indexed by `mesh_id`.
    pub(crate) local_bvhs: &'a [Option<Bvh3D>],
    /// Previous frame coarse RT probe grid for world-space-validated temporal checkerboard reuse.
    pub(crate) prev_probes: Option<&'a RtProbeGridSoa>,
    /// Previous frame view-projection matrix for analytical motion-vector probe reprojection.
    pub(crate) prev_view_proj: Mat4,
    /// Previous frame internal framebuffer `(width, height)` for motion-vector reprojection.
    pub(crate) prev_render_dims: (usize, usize),
    /// Previous frame coarse RT probe stride.
    pub(crate) prev_rt_step: usize,
    /// Previous frame coarse RT probe grid width.
    pub(crate) prev_gw: usize,
    /// Previous frame coarse RT probe grid height.
    pub(crate) prev_gh: usize,
    /// Optional read-only world-space Lumen Radiance Cache for O(1) multi-bounce indirect GI lookups.
    pub(crate) lumen_cache: Option<&'a LumenRadianceCache>,
    /// Optional read-only Clustered Deferred local light grid evaluated per coarse probe.
    pub(crate) light_clusters: Option<&'a LightClusterGrid3D>,
    /// Optional read-only Virtual Shadow Map for zero-BVH-ray distant shadow sampling.
    pub(crate) vsm: Option<&'a VirtualShadowMap>,
    /// Enables O(1) VSM lookup for distant probes (`depth > 42m`) instead of long-range BVH shadow rays.
    pub(crate) use_vsm_far_shadows: bool,
    /// Alternating checkerboard parity (`0` or `1`) selecting which 2x2 probe blocks refresh vs reuse.
    pub(crate) probe_checker_parity: usize,
    /// Whether the camera projection, dimensions, and RT probe stride match the previous frame identically.
    pub(crate) same_camera_pose: bool,
    /// Tile edge dimension in pixels (`<= 64`, multiple of `rt_step` when RT active).
    pub(crate) tile_px: usize,
    /// Number of tiles horizontally.
    pub(crate) tiles_x: usize,
    /// Pre-baked hemi-octahedral atmospheric sky dome LUT for clouded/starry reflection hits.
    pub(crate) sky_lut: &'a [[f32; 3]],
}

/// Shared read-only inputs for fused Barrier 2 streaming bilateral denoise and vectorized deferred PBR shading.
pub(crate) struct ShadeBandInputs<'a> {
    /// Reverse-Z `1/w` depth buffer.
    pub(crate) depth_buf: &'a [f32],
    /// Deferred G-Buffer triangle IDs.
    pub(crate) g_tri_idx: &'a [u32],
    /// Precomputed GGX triangle shading records.
    pub(crate) shaded_tris: &'a [GShadeTri],
    /// Perspective-correct smooth vertex attribute records indexed by `GShadeTri::smooth_idx`.
    pub(crate) smooth_tris: &'a [GSmoothTri],
    /// Blender Principled BSDF materials from `World3D`.
    pub(crate) principled_materials: &'a [PrincipledMaterial3D],
    /// Mipmapped 2D texture pool from `World3D`.
    pub(crate) textures: &'a [Texture2D3D],
    /// Active Blender rectangular and disk area lights.
    pub(crate) area_lights: &'a [AreaLight3D],
    /// Optional 3D clustered point/spot light grid for per-pixel Principled shading.
    pub(crate) light_clusters: Option<&'a LightClusterGrid3D>,
    /// Optional 4-cascade CSM shadow map for direct per-pixel Vogel-disk PCF visibility.
    pub(crate) vsm: Option<&'a VirtualShadowMap>,
    /// Optional precomputed SH9 + octahedral specular + BRDF LUT environment IBL.
    pub(crate) environment_ibl: Option<&'a EnvironmentIbl3D>,
    /// Whether Blender AgX (`true`) or ACES Filmic (`false`) tonemapping is active.
    pub(crate) use_agx_tonemap: bool,
    /// Raw coarse RT probe SoA grid written by Barrier 1.
    pub(crate) raw_probes: &'a RtProbeGridSoa,
    /// Optional pre-denoised full probe grid used only when `gw > 256` (e.g. 4K viewports).
    pub(crate) wide_denoised_probes: &'a RtProbeGridSoa,
    /// Whether bilateral 3x3 probe denoising is active during row streaming (`gw <= 256`).
    pub(crate) denoise_probes: bool,
    /// Whether GI/AO channels require 3x3 bilateral denoising (`true` for `FullPathTracedGi`, `false` for analytic clustered local lights).
    pub(crate) denoise_gi_channels: bool,
    /// Static world BVH4/BVH8 acceleration structure.
    pub(crate) static_bvh: &'a Bvh3D,
    /// Active object-space dynamic raytracing instances.
    pub(crate) dyn_instances: &'a [DynamicRayInstance],
    /// Aggregate world-space bounding box enclosing all active `dyn_instances`.
    pub(crate) dyn_bounds: AxisAlignedBox3D,
    /// Local-space BVH4/BVH8 cache indexed by `mesh_id`.
    pub(crate) local_bvhs: &'a [Option<Bvh3D>],
    /// Atomic bitset marking quarter-resolution bloom rows that received non-zero HDR radiance (`576` bits -> `bh <= 576`).
    pub(crate) bloom_row_bits: &'a [AtomicU64; 9],
    /// Pre-baked hemi-octahedral atmospheric sky dome LUT for primary sky and edge reflection hits.
    pub(crate) sky_lut: &'a [[f32; 3]],
    /// Precomputed L1-resident ACES filmic + sRGB gamma LUT (`ACES3D_LUT_SIZE`).
    pub(crate) aces_lut: &'a [u8],
}

/// Shared read-only inputs for Barrier 3 vectorized FXAA/MLAA/TAA and bilinear HDR bloom compositing.
pub(crate) struct PostProcessInputs<'a> {
    /// Tone-mapped RGBA8 intermediate framebuffer.
    pub(crate) color_src: &'a [u8],
    /// Rec.601 luma buffer populated during deferred shading.
    pub(crate) luma: &'a [u8],
    /// Deferred G-Buffer triangle IDs for geometry-aware AA edge detection.
    pub(crate) g_tri_idx: &'a [u32],
    /// Blurred quarter-resolution HDR bloom buffer (`[r, g, b, 0]`).
    pub(crate) bloom: &'a [[f32; 4]],
    /// Active bloom tile mask (`1` where bloom contributes `>= 1` RGB LSB).
    pub(crate) bloom_tile_active: &'a [u8],
    /// Previous frame RGBA8 TAA temporal history buffer.
    pub(crate) taa_history: &'a [u8],
}

/// Immutable per-frame camera, lighting, volumetric, and ray-tracing configuration shared across worker threads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DeferredFrameContext {
    /// Framebuffer width in pixels.
    pub(crate) width: usize,
    /// Framebuffer height in pixels.
    pub(crate) height: usize,
    /// Coarse RT grid width in probes.
    pub(crate) grid_width: usize,
    /// Coarse RT grid height in probes.
    pub(crate) grid_height: usize,
    /// Quarter-res HDR bloom width.
    pub(crate) bloom_width: usize,
    /// Pixel stride per coarse RT probe.
    pub(crate) raytrace_step: usize,
    /// Reciprocal framebuffer width.
    pub(crate) inv_width: f32,
    /// Reciprocal framebuffer height.
    pub(crate) inv_height: f32,
    /// Camera world position.
    pub(crate) camera_position: Vec3,
    /// Camera unit forward basis.
    pub(crate) camera_forward: Vec3,
    /// Camera right basis scaled by `half_w`.
    pub(crate) camera_right_scaled: Vec3,
    /// Camera up basis scaled by `half_h`.
    pub(crate) camera_up_scaled: Vec3,
    /// Active directional sun & sky parameters.
    pub(crate) sun: DirectionalLight3D,
    /// Precomputed safe reciprocal sun direction for fast shadow BVH traversal.
    pub(crate) inv_sun_dir: Vec3,
    /// Precomputed 16-tap Vogel-disk blue-noise soft-shadow `(dir, inv_dir)` ray table hoisted once per frame.
    pub(crate) soft_shadow_rays: [(Vec3, Vec3); 16],
    /// Active ray-tracing quality tier.
    pub(crate) raytrace_mode: RayTracingMode,
    /// Maximum reflection/GI bounce depth (`0..=3`).
    pub(crate) reflection_bounces: u8,
    /// Whether volumetric height/distance fog and crepuscular sun-shafts are enabled.
    pub(crate) fog_on: bool,
    /// Precomputed inverse fog attenuation distance.
    pub(crate) inv_fog_distance: f32,
    /// Exposure scale derived from physically based camera EV100.
    pub(crate) exposure_scale: f32,
    /// Whether quarter-res emissive/specular bloom extraction is active.
    pub(crate) bloom_on: bool,
    /// Whether dynamic local point/spot lights are active in `LightClusterGrid3D` and injected into the GI probe channels.
    pub(crate) has_clustered_lights: bool,
    /// Monotonic frame generation tag for per-thread probe denoise scratch cache invalidation.
    pub(crate) probe_frame_generation: u64,
    /// Monotonic world simulation time in seconds driving animated 3D ocean waves, caustics, and shoreline foam.
    pub(crate) world_time_secs: f32,
    /// Player vehicle ground contact shadow and wet-taillight reflection descriptor `[car_x, car_z, car_y, fwd_x, fwd_z, tail_strength]`.
    pub(crate) car_contact: [f32; 6],
}

/// Per-chunk reusable scratch buffers eliminating heap allocations in the 8-way parallel geometry front-end.
#[derive(Clone, Debug, Default)]
pub(crate) struct GeomChunkScratch {
    /// Per-chunk precomputed GGX shading triangle records.
    pub(crate) shaded_tris: Vec<GShadeTri>,
    /// Per-chunk perspective-correct smooth vertex attribute records.
    pub(crate) smooth_tris: Vec<GSmoothTri>,
    /// Per-chunk precomputed screen-space rasterization setup records.
    pub(crate) raster_tris: Vec<RasterTri2D>,
    /// Per-chunk packed `[tx0, tx1, ty0, ty1]` screen-tile bounds avoiding duplicate binning math in Pass 2.
    pub(crate) tri_tile_bounds: Vec<[u8; 4]>,
    /// Per-chunk transformed vertex scratch `(clip_pos, world_pos)`.
    pub(crate) projected_verts: Vec<([f32; 4], Vec3)>,
    /// Per-chunk visible meshlet triangle ranges.
    pub(crate) cluster_ranges: Vec<(usize, usize)>,
    /// Per-chunk visible object count.
    pub(crate) visible_objects: usize,
    /// Per-chunk Hi-Z occluded object count.
    pub(crate) hiz_culled_objects: usize,
    /// Per-chunk simplified LOD object count.
    pub(crate) lod_simplified_objects: usize,
    /// Per-chunk drawn meshlet count.
    pub(crate) meshlets_drawn: usize,
    /// Per-chunk culled meshlet count.
    pub(crate) meshlets_culled: usize,
    /// Per-chunk unique mesh IDs for instanced batch telemetry.
    pub(crate) mesh_ids: Vec<usize>,
    /// Per-chunk local screen-tile triangle counts populated during the parallel geometry front-end.
    pub(crate) tile_counts: Vec<u32>,
    /// Per-chunk disjoint scatter write cursors into `tile_tri_indices_scratch` for lock-free parallel binning.
    pub(crate) tile_cursors: Vec<u32>,
}

/// Shared read-only scene, frustum, Hi-Z, Nanite DAG, and lighting state passed to per-object geometry front-end projection.
pub(crate) struct GeomPassContext<'a> {
    /// All scene objects in the world.
    pub(crate) objects: &'a [SceneObject3D],
    /// Mesh LOD chain library indexed by `mesh_id`.
    pub(crate) mesh_lib: &'a [MeshLodChain],
    /// Optional per-object live deformed meshes (morphed/skinned).
    pub(crate) deformed_meshes: &'a [Option<Mesh3D>],
    /// Blender Principled BSDF materials from `World3D`.
    pub(crate) principled_materials: &'a [PrincipledMaterial3D],
    /// Cached `NaniteClusterDag` hierarchy per `mesh_id` for screen-error cluster LOD cuts.
    pub(crate) nanite_dags: &'a [Option<NaniteClusterDag>],
    /// Conservative Hi-Z depth pyramid for occlusion queries.
    pub(crate) hiz_pyramid: &'a HiZPyramid,
    /// Flags marking near pre-pass occluders (`1` = stamped occluder).
    pub(crate) hiz_occluder_flags: &'a [u8],
    /// Active view frustum planes.
    pub(crate) frustum: Frustum3D,
    /// Current frame view-projection matrix.
    pub(crate) view_proj: Mat4,
    /// Camera world-space position.
    pub(crate) cam_pos: Vec3,
    /// Normalized directional sun vector.
    pub(crate) sun_dir: Vec3,
    /// Linear HDR horizon sky color.
    pub(crate) sky_horizon: Vec3,
    /// Linear HDR zenith sky color.
    pub(crate) sky_zenith: Vec3,
    /// Vertical projection focal length in pixels.
    pub(crate) focal_px: f32,
    /// LOD distance bias multiplier.
    pub(crate) lod_bias: f32,
    /// Clamped near clip plane distance.
    pub(crate) near_plane: f32,
    /// Render viewport width in pixels as `f32`.
    pub(crate) w_f: f32,
    /// Render viewport height in pixels as `f32`.
    pub(crate) h_f: f32,
    /// Maximum valid pixel X coordinate (`width - 1`).
    pub(crate) w_max_i: i32,
    /// Maximum valid pixel Y coordinate (`height - 1`).
    pub(crate) h_max_i: i32,
    /// Subpixel temporal jitter X in pixels.
    pub(crate) jitter_x: f32,
    /// Subpixel temporal jitter Y in pixels.
    pub(crate) jitter_y: f32,
    /// Whether frustum and meshlet culling are active.
    pub(crate) frustum_on: bool,
    /// Whether Hi-Z occlusion culling is active.
    pub(crate) hiz_active: bool,
    /// Whether ray-traced reflections are enabled.
    pub(crate) use_rt_refl: bool,
    /// Optional `(player_obj_idx, cockpit_mesh_id)` override when `CameraMode3D::Cockpit` is active.
    pub(crate) cockpit_override: Option<(usize, usize)>,
    /// Whether Blender AgX tonemapping is active (forces smooth shading path for Principled parity).
    pub(crate) use_agx_tonemap: bool,
}

/// Writable per-pass or per-chunk geometry buffers and counters updated by `process_visible_object_geom`.
pub(crate) struct GeomPassOut<'a> {
    /// Destination precomputed GGX triangle shading list.
    pub(crate) shaded_tris: &'a mut Vec<GShadeTri>,
    /// Destination perspective-correct smooth vertex attribute list.
    pub(crate) smooth_tris: &'a mut Vec<GSmoothTri>,
    /// Destination 2D screen-space raster setup list.
    pub(crate) raster_tris: &'a mut Vec<RasterTri2D>,
    /// Reusable per-object transformed vertex buffer.
    pub(crate) projected_verts: &'a mut Vec<([f32; 4], Vec3)>,
    /// Reusable per-object visible meshlet triangle ranges.
    pub(crate) cluster_ranges: &'a mut Vec<(usize, usize)>,
    /// Optional mesh ID accumulator for parallel chunks (`None` when writing directly to `unique_meshes`).
    pub(crate) mesh_ids: Option<&'a mut Vec<usize>>,
    /// Optional direct unique mesh set for sequential processing.
    pub(crate) unique_meshes: Option<&'a mut HashSet<usize>>,
    /// Visible object count accumulator.
    pub(crate) visible_objects: usize,
    /// Hi-Z occluded object count accumulator.
    pub(crate) hiz_culled_objects: usize,
    /// Simplified LOD object count accumulator.
    pub(crate) lod_simplified_objects: usize,
    /// Drawn meshlet count accumulator.
    pub(crate) meshlets_drawn: usize,
    /// Culled meshlet count accumulator.
    pub(crate) meshlets_culled: usize,
}

/// Zero-allocation UE5-class Deferred GGX PBR + Persistent Multi-Core SIMD BVH4/BVH8 + Nanite Hi-Z + Lumen GI + VSM + Clustered Lighting + TSR 3D renderer.
#[derive(Clone, Data, Debug)]
pub struct Renderer3D {
    /// Pre-allocated RGBA8 tone-mapped intermediate pixel buffer.
    pub(crate) color_buffer: Vec<u8>,
    /// Pre-allocated RGBA8 temporal history buffer for variance-clamped TAA.
    pub(crate) aa_buffer: Vec<u8>,
    /// Pre-allocated floating-point linear `1/w` reverse-Z depth buffer (`0.0` = sky).
    pub(crate) depth_buffer: Vec<f32>,
    /// Deferred G-Buffer triangle index per pixel (`u32::MAX` = sky).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) g_tri_idx: Vec<u32>,
    /// Single-byte per-pixel Rec.601 luma buffer populated during deferred shading for fast morphological AA.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) luma_buffer: Vec<u8>,
    /// Per-frame precomputed GGX triangle shading records.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) shaded_tris: Vec<GShadeTri>,
    /// Per-frame perspective-correct smooth vertex attribute records for Principled BSDF parity.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) smooth_tris: Vec<GSmoothTri>,
    /// Lazily populated `NaniteClusterDag` hierarchy cache indexed by `World3D::mesh_library` ID.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) nanite_dags_cache: Vec<Option<NaniteClusterDag>>,
    /// Cached compiled render-graph schedule executed actively during frame rendering.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cached_rdg_schedule: RenderGraphSchedule3D,
    /// Viewport and quality key validating `cached_rdg_schedule` without per-frame recompilation.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cached_rdg_key: u64,
    /// Number of active `RenderGraph3D` passes executed during the most recent frame.
    #[get(type(copy))]
    pub(crate) last_executed_rdg_passes: usize,
    /// Persistent reusable RGBA8 final output buffer eliminating per-frame allocations in `render_world_rgba`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) rgba_scratch: Vec<u8>,
    /// Persistent shared RGBA8 output storage reused by `render_world` while retained frames keep independent copy-on-write storage.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) output_image: ImageBuffer,
    /// Structure-of-Arrays coarse coherent ray-tracing probe grid.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) rt_probes: RtProbeGridSoa,
    /// Previous frame coarse RT probe grid swapped in O(1) for temporal checkerboard probe reuse.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_rt_probes: RtProbeGridSoa,
    /// Whether `prev_rt_probes` holds valid history matching `(prev_probe_gw, prev_probe_gh, prev_probe_rt_mode)`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) has_probe_history: bool,
    /// Coarse probe width stored in `prev_rt_probes`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_probe_gw: usize,
    /// Coarse probe height stored in `prev_rt_probes`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_probe_gh: usize,
    /// Ray-tracing mode stored in `prev_rt_probes`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_probe_rt_mode: RayTracingMode,
    /// Previous frame directional sun vector for invalidating temporal probes on lighting changes.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_sun_dir: Vec3,
    /// Fallback full-grid denoised SoA probe buffer used only when `gw > 256` (4K+).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) rt_probes_wide_denoised: RtProbeGridSoa,
    /// Quarter-res 16-byte-aligned HDR bloom extraction and vertical blur buffer.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) bloom_a: Vec<[f32; 4]>,
    /// Quarter-res 16-byte-aligned HDR bloom horizontal blur scratch buffer.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) bloom_b: Vec<[f32; 4]>,
    /// Quarter-res active-bloom tile mask (`1` when any bilinear corner contributes `>= 1` RGB LSB) skipping dark tiles in post-processing.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) bloom_tile_active: Vec<u8>,
    /// Reusable front-to-back object sorting scratch buffer.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) visible_scratch: Vec<(f32, usize)>,
    /// Reusable meshlet triangle-range scratch buffer eliminating per-object heap allocations.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cluster_ranges_scratch: Vec<(usize, usize)>,
    /// Reusable per-object transformed vertex cache `(clip_pos, world_pos)` avoiding redundant vertex transforms.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) projected_verts_scratch: Vec<([f32; 4], Vec3)>,
    /// Reusable unique mesh-id set for instancing telemetry.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) unique_meshes_scratch: HashSet<usize>,
    /// Reusable saved dynamic-object transforms for zero-allocation interpolated rendering.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) saved_objs_scratch: Vec<(usize, Transform3D, AxisAlignedBox3D)>,
    /// Reusable screen-space triangle setup list for parallel tiled rasterization.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) raster_tris_scratch: Vec<RasterTri2D>,
    /// Reusable per-tile triangle count array for flat CSR binning.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tile_counts_scratch: Vec<u32>,
    /// Reusable flat CSR prefix-sum offset array (`total_tiles + 1`).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tile_offsets_scratch: Vec<u32>,
    /// Reusable per-tile insertion cursor array for flat CSR binning.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tile_cursors_scratch: Vec<u32>,
    /// Reusable flat array of binned triangle indices across all screen tiles.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tile_tri_indices_scratch: Vec<u32>,
    /// Reusable packed `[tx0, tx1, ty0, ty1]` screen-tile bounds for single-pass sequential triangle binning.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tri_tile_bounds_scratch: Vec<[u8; 4]>,
    /// Cached 4-wide hierarchical object BVH accelerating frustum and draw-distance culling in dense scenes.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) object_bvh: ObjectBvh4,
    /// Last `World3D::world_revision` synchronized into `object_bvh`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) object_bvh_rev: u64,
    /// Last object count synchronized into `object_bvh`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) object_bvh_obj_len: usize,
    /// Optional shared-device GPU composite target for zero-readback single-pass UI+3D compositing.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gpu_target: GpuCompositeTarget,
    /// Whether `aa_buffer` holds a valid previous frame compatible with temporal anti-aliasing.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) has_taa_history: bool,
    /// Previous frame view-projection fingerprint used to detect camera cuts for TAA.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_vp_m0: f32,
    /// Full previous frame view-projection matrix driving analytical motion-vector probe reprojection and TSR.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_view_proj: Mat4,
    /// Whether `prev_view_proj` contains a valid previous frame transform.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) has_prev_vp: bool,
    /// Previous frame internal render dimensions `(width, height)`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_render_dims: (usize, usize),
    /// Previous frame coarse RT probe stride.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) prev_rt_step: usize,
    /// Conservative reverse-Z hierarchical depth pyramid for Nanite-style occlusion culling.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) hiz_pyramid: HiZPyramid,
    /// Reusable occluder pre-pass flags marking stamped near occluders (`len == visible_scratch.len()`).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) hiz_occluder_flags_scratch: Vec<u8>,
    /// Persistent 2-cascade world-space Lumen Radiance Cache enabling O(1) multi-bounce indirect GI.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) lumen_cache: LumenRadianceCache,
    /// Pre-allocated 16x9x16 logarithmic-Z froxel grid for UE5 Clustered Deferred local lighting.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) light_clusters: LightClusterGrid3D,
    /// Two-cascade texel-snapped Virtual Shadow Map with static page caching and 4-tap PCF.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) virtual_shadow_map: VirtualShadowMap,
    /// UE5 Temporal Super Resolution upscaler reconstructing sub-native frames with motion vectors and RCAS.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tsr_upscaler: TsrUpscaler,
    /// Reusable intermediate RGBA8 scratch buffer for sub-native TSR upscaling and bloom-to-TSR handoff.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tsr_internal_scratch: Vec<u8>,
    /// Damped PI frame-pacing governor preventing FPS oscillation across variable GPU/CPU workloads.
    pub(crate) frame_governor: AdaptiveFrameGovernor,
    /// Compile-once UE5 Render Dependency Graph describing frame pass order and transient memory aliasing.
    pub(crate) render_graph: RenderGraph3D,
    /// Optional additive RT probe stride bias (`0..=2`) modulated by `AdaptiveFrameGovernor` under heavy load.
    #[get(type(copy))]
    pub(crate) rt_stride_bias: usize,
    /// Persistent reusable per-chunk buffers for deterministic 8-way parallel geometry front-end processing in dense worlds.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) geom_chunks_scratch: Vec<GeomChunkScratch>,
    /// Smoothly adapted UE5-style eye-adaptation exposure multiplier (`1.0` on frame 0).
    #[get(type(copy))]
    pub(crate) adapted_exposure: f32,
    /// Monotonic frame counter driving Halton(2, 3) temporal subpixel jitter.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) frame_index: u32,
    /// Last rendered `World3D::world_revision` enabling HUD-only dirty frames to reuse the cached 3D frame.
    #[get(type(copy))]
    pub(crate) last_world_revision: u64,
    /// Quality and viewport configuration fingerprint paired with `last_world_revision`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) last_quality_fingerprint: u64,
    /// Number of consecutive static-world TAA accumulation frames completed since the last world change.
    #[get(type(copy))]
    pub(crate) taa_accumulated_frames: u32,
    /// Total HUD-only dirty frames satisfied from the cached 3D framebuffer without re-rasterizing.
    #[get(type(copy))]
    pub(crate) cached_world_reuses: u64,
    /// Last rendered internal width.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Last rendered internal height.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Telemetry from the most recent frame.
    #[get(type(copy))]
    pub(crate) last_stats: RenderStats3D,
    /// Pre-baked hemi-octahedral 3D atmospheric sky+cloud+star radiance LUT (`SKY3D_LUT_W * SKY3D_LUT_H`).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) sky_lut: Vec<[f32; 3]>,
    /// Fingerprint of the `DirectionalLight3D` baked into `sky_lut` (`0` = uninitialized).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) sky_lut_key: u64,
    /// Precomputed L1-resident ACES filmic + sRGB gamma LUT (`ACES3D_LUT_SIZE`).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) aces_lut: Vec<u8>,
    /// High-water scene object count for which steady-state scratch buffers are pre-reserved.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) reserved_object_cap: usize,
    /// High-water mesh library count for which steady-state scratch buffers are pre-reserved.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) reserved_mesh_cap: usize,
}
