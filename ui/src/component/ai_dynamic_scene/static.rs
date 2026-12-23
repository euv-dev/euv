use super::*;

/// Lazily initialized unit-primitive 3D mesh cache shared across all `paint_ai_scene3d_commands` frames with zero per-frame geometry allocation.
pub(crate) static AI_SCENE3D_MESH_CACHE: OnceLock<[AiScene3dUnitMesh; 8]> = OnceLock::new();
