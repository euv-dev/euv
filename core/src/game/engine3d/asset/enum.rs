/// Typed payload section identifiers stored in an `.euv3d` section directory table.
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Euv3dSectionKind {
    /// UTF-8 JSON scene graph, materials, lights, cameras, skins, and table offsets.
    SceneMetadataJson = 1,
    /// Packed 64-byte `Vertex3D` binary array across all baked LOD meshes.
    Vertices = 2,
    /// Packed 12-byte `[u32; 3]` triangle index triplets.
    Indices = 3,
    /// Packed 48-byte `MeshSkinInfluence3D` skeletal weight sidecars.
    SkinInfluences = 4,
    /// Packed `[f32; 3]` morph target position/normal/tangent delta streams.
    MorphDeltas = 5,
    /// Packed 52-byte `Meshlet3D` spatial cluster descriptors.
    Meshlets = 6,
    /// Reserved packed LOD level descriptor stream.
    LodTable = 7,
    /// Packed 128-byte `Bvh4Node` SIMD acceleration tree nodes.
    Bvh4Nodes = 8,
    /// Packed 160-byte `BvhTri4` 4-lane leaf triangle packets.
    BvhTri4Packets = 9,
    /// Packed 120-byte `BvhTriangle` shading triangle metadata records.
    BvhTriangles = 10,
    /// Packed `f32` keyframe timestamp and value streams for all animations.
    AnimationsBlob = 11,
    /// Packed RGBA8 texture mip-level pixel payloads.
    TexturesBlob = 12,
}
