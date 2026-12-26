use super::*;

/// Process-wide monotonic revision allocator for `GpuPbrMeshBuffer` uploads so distinct `World3D` instances never collide on `revision == 1`.
pub(crate) static NEXT_GPU_PBR_MESH_REVISION: AtomicU64 = AtomicU64::new(1);

/// Process-wide monotonic revision allocator for `GpuWorld3dMeshBuffer` uploads so distinct `World3D` instances never collide on cached GPU VBOs.
pub(crate) static NEXT_GPU_WORLD3D_MESH_REVISION: AtomicU64 = AtomicU64::new(1);

/// Process-wide monotonic revision allocator for packed `GpuPbrScenePass::materials` tables so distinct worlds and clones never alias revision stamps.
pub(crate) static NEXT_GPU_PBR_MATERIALS_REVISION: AtomicU64 = AtomicU64::new(1);

/// Process-wide monotonic revision allocator for packed `GpuPbrScenePass::local_lights` tables so distinct worlds and clones never alias revision stamps.
pub(crate) static NEXT_GPU_PBR_LIGHTS_REVISION: AtomicU64 = AtomicU64::new(1);

/// Process-wide monotonic GPU texture context epoch incremented on WebGL2 `webglcontextrestored` or device reset so every `World3D` re-uploads its resident PBR texture mips.
pub(crate) static GPU_PBR_TEXTURE_CONTEXT_EPOCH: AtomicU64 = AtomicU64::new(0);

/// Process-wide immutable Vice Boulevard open-world city template populated once and reused across `/game3d` entries without regenerating meshes or BVHs.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static OPEN_WORLD_CITY_TEMPLATE: OnceLock<OpenWorldCityTemplate3D> = OnceLock::new();

thread_local! {
    /// Per-thread reusable `World3dGpuPassScratch` eliminating per-frame `Vec<Vec<_>>` heap allocations when `&World3D` builds GPU passes.
    pub(crate) static WORLD3D_GPU_PASS_SCRATCH: RefCell<World3dGpuPassScratch> =
        const { RefCell::new(World3dGpuPassScratch {
            dynamic_pose_epochs: Vec::new(),
            dynamic_pose_transforms: Vec::new(),
            current_epoch: 0,
            mesh_counts: Vec::new(),
            mesh_cursors: Vec::new(),
            visible_scratch: Vec::new(),
            lod1_mesh_counts: Vec::new(),
            lod1_mesh_cursors: Vec::new(),
            lod1_visible_scratch: Vec::new(),
            alpha_mesh_counts: Vec::new(),
            alpha_mesh_cursors: Vec::new(),
            alpha_visible_scratch: Vec::new(),
            object_bvh: ObjectBvh4::new_const(),
            visible_object_indices: Vec::new(),
        }) };
    /// Single-threaded WebAssembly cache holding the immutable Vice Boulevard open-world city template without regenerating meshes or BVHs.
    #[cfg(target_arch = "wasm32")]
    pub(crate) static OPEN_WORLD_CITY_TEMPLATE_WASM: RefCell<Option<OpenWorldCityTemplate3D>> =
        const { RefCell::new(None) };
}
