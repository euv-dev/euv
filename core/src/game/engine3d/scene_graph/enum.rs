/// Collision proxy shape tag imported from Blender `extras.euv` custom properties.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SceneColliderShape3D {
    /// No physics collider attached.
    #[default]
    None,
    /// Axis-aligned or oriented bounding box collider.
    Box,
    /// Bounding sphere collider.
    Sphere,
    /// Convex hull collider.
    ConvexHull,
    /// Exact triangle mesh collider.
    Mesh,
}
