use super::*;

/// Projected 2D screen bounding box recorded for one rendered 3D mesh to support click raycast picking.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AiScene3dHitBox {
    /// Mesh identifier returned to `on_pick` handlers.
    pub(crate) object_id: String,
    /// Minimum local canvas X coordinate.
    pub(crate) min_x: f32,
    /// Minimum local canvas Y coordinate.
    pub(crate) min_y: f32,
    /// Maximum local canvas X coordinate.
    pub(crate) max_x: f32,
    /// Maximum local canvas Y coordinate.
    pub(crate) max_y: f32,
    /// Average camera-space depth (smaller is closer to camera).
    pub(crate) depth: f32,
}

/// Depth-sorted projected 3D triangle ready for painter's-algorithm GPU `DisplayList` submission.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiScene3dProjectedTri {
    /// Projected screen-space vertices.
    pub(crate) p0: Point,
    /// Second projected vertex.
    pub(crate) p1: Point,
    /// Third projected vertex.
    pub(crate) p2: Point,
    /// Average camera-space depth for back-to-front sorting.
    pub(crate) depth: f32,
    /// Lit shaded fill color.
    pub(crate) fill: Color,
    /// Wireframe edge accent color.
    pub(crate) edge: Color,
    /// When `true`, draws wireframe edges only.
    pub(crate) wireframe: bool,
}

/// Cached static unit-primitive vertex and triangle index buffers for an `AiScene3dShape`.
#[derive(Clone, Debug)]
pub(crate) struct AiScene3dUnitMesh {
    /// Unit-space 3D vertex positions.
    pub(crate) verts: Vec<[f32; 3]>,
    /// Counter-clockwise triangle vertex index triples.
    pub(crate) tris: Vec<[usize; 3]>,
}

/// Resolved local 3D point light record evaluated during PBR triangle shading.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiScene3dPointLight {
    /// World position `[x, y, z]`.
    pub(crate) pos: [f32; 3],
    /// Normalized RGB light tint in `0.0..=1.0`.
    pub(crate) rgb: [f32; 3],
    /// Clamped light intensity multiplier.
    pub(crate) intensity: f32,
    /// Clamped falloff radius in world units.
    pub(crate) radius: f32,
}

/// Resolved atmospheric distance fog configuration for a 3D viewport frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiScene3dFog {
    /// Normalized RGB fog horizon color in `0.0..=1.0`.
    pub(crate) rgb: [f32; 3],
    /// Camera-space near distance where fog begins.
    pub(crate) near: f32,
    /// Camera-space far distance where fog saturates.
    pub(crate) far: f32,
    /// Maximum fog blend density in `0.0..=1.0`.
    pub(crate) density: f32,
}

/// Resolved horizontal contact shadow plane configuration for a 3D viewport frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct AiScene3dShadowPlane {
    /// Ground plane world height `y`.
    pub(crate) y: f32,
    /// Maximum shadow opacity in `0.0..=0.85`.
    pub(crate) opacity: f32,
    /// Shadow footprint spread multiplier.
    pub(crate) blur: f32,
}

/// Thread-local reusable 3D frame scratch buffers eliminating per-frame heap allocation churn.
#[derive(Clone, Debug, Default)]
pub(crate) struct AiScene3dScratchBuffers {
    /// Reusable depth-sorted triangle buffer.
    pub(crate) tris_out: Vec<AiScene3dProjectedTri>,
    /// Reusable world-space transformed vertex buffer.
    pub(crate) world_verts: Vec<[f32; 3]>,
    /// Reusable projected 2D screen vertex buffer.
    pub(crate) projected: Vec<Option<(Point, f32)>>,
    /// Reusable active point light list for the current frame.
    pub(crate) point_lights: Vec<AiScene3dPointLight>,
    /// Total 3D frames rendered using this thread-local scratch instance.
    pub(crate) frames_rendered: u64,
    /// High-water triangle capacity retained across frames.
    pub(crate) peak_tris: usize,
}
