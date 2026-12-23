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
