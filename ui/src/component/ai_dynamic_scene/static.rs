use super::*;

/// Lazily initialized unit-primitive 3D mesh cache shared across all `paint_ai_scene3d_commands` frames with zero per-frame geometry allocation.
pub(crate) static AI_SCENE3D_MESH_CACHE: OnceLock<[AiScene3dUnitMesh; 8]> = OnceLock::new();

thread_local! {
    /// Thread-local reusable 3D rendering scratch buffers avoiding per-frame `Vec` allocations across 60-240Hz ticks.
    pub(crate) static AI_SCENE3D_SCRATCH: RefCell<AiScene3dScratchBuffers> =
        RefCell::new(AiScene3dScratchBuffers::default());
}
