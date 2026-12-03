use super::*;

/// Single 64-byte cache/GPU-aligned 3D mesh vertex storing position, normal, Lengyel tangent, dual UVs, and vertex color.
#[repr(C, align(16))]
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct Vertex3D {
    /// Local-space 3D position.
    #[get(type(copy))]
    pub(crate) position: Vec3,
    /// Local-space unit surface normal.
    #[get(type(copy))]
    pub(crate) normal: Vec3,
    /// Tangent vector `(tx, ty, tz, handedness_sign)` with `w` in `{-1.0, +1.0}`.
    #[get(type(copy))]
    pub(crate) tangent: [f32; 4],
    /// Primary texture coordinate (`TEXCOORD_0`).
    #[get(type(copy))]
    pub(crate) uv0: [f32; 2],
    /// Secondary texture coordinate (`TEXCOORD_1`).
    #[get(type(copy))]
    pub(crate) uv1: [f32; 2],
    /// Packed UNORM8 vertex RGBA color (`COLOR_0`, defaults to opaque white `[255, 255, 255, 255]`).
    #[get(type(copy))]
    pub(crate) color0: [u8; 4],
    /// Bit flags indicating populated attributes (`bit0=uv0`, `bit1=uv1`, `bit2=tangent`, `bit3=color0`).
    #[get(type(copy))]
    pub(crate) flags: u32,
}

/// Optional per-vertex skeletal skinning sidecar supporting up to 8 bone influences (`JOINTS_0/1`, `WEIGHTS_0/1`).
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct MeshSkinInfluence3D {
    /// Primary four influencing joint indices (`JOINTS_0`).
    #[get(type(copy))]
    pub(crate) joints_0: [u16; 4],
    /// Primary four normalized weights (`WEIGHTS_0`).
    #[get(type(copy))]
    pub(crate) weights_0: [f32; 4],
    /// Secondary four influencing joint indices (`JOINTS_1`).
    #[get(type(copy))]
    pub(crate) joints_1: [u16; 4],
    /// Secondary four normalized weights (`WEIGHTS_1`).
    #[get(type(copy))]
    pub(crate) weights_1: [f32; 4],
}

/// Named Blender Shape Key / glTF morph target storing per-vertex displacement deltas.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct MorphTarget3D {
    /// Human-readable Blender shape key name (e.g., `"BlinkLeft"`, `"Smile"`).
    pub(crate) name: String,
    /// Per-vertex local position deltas (`len == 0` or `len == vertices.len()`).
    pub(crate) delta_positions: Vec<[f32; 3]>,
    /// Per-vertex local normal deltas (`len == 0` or `len == vertices.len()`).
    pub(crate) delta_normals: Vec<[f32; 3]>,
    /// Per-vertex tangent XYZ deltas (`len == 0` or `len == vertices.len()`).
    pub(crate) delta_tangents: Vec<[f32; 3]>,
}

/// Physically based metallic-roughness material parameters for 3D surfaces.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct PbrMaterial {
    /// Base linear albedo RGB color.
    #[get(type(copy))]
    pub(crate) base_color: Vec3,
    /// Metallic factor in `[0.0, 1.0]` (`1.0` = conductor/mirror/chrome).
    #[get(type(copy))]
    pub(crate) metallic: f32,
    /// Surface roughness in `[0.04, 1.0]` (`0.04` = mirror gloss, `1.0` = matte).
    #[get(type(copy))]
    pub(crate) roughness: f32,
    /// Emissive HDR RGB glow (neon windows, headlights, streetlights).
    #[get(type(copy))]
    pub(crate) emissive: Vec3,
    /// Reflectivity multiplier used for ray-traced reflection blending (`0.0..=1.0`).
    #[get(type(copy))]
    pub(crate) reflectivity: f32,
    /// Optional procedural surface detail overlay evaluated during deferred shading.
    #[get(type(copy))]
    pub(crate) surface_detail: SurfaceDetailMode,
}

/// Ergonomic descriptor for constructing an axis-aligned box `Mesh3D`.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct BoxMeshDesc {
    /// Human-readable mesh name.
    pub(crate) name: String,
    /// Box extents `(width, height, depth)` along `(X, Y, Z)`.
    #[get(type(copy))]
    pub(crate) size: Vec3,
    /// When `true`, base rests on `y = 0`; otherwise centered at the origin.
    #[get(type(copy))]
    pub(crate) ground_pivot: bool,
    /// Surface PBR material.
    #[get(type(copy))]
    pub(crate) material: PbrMaterial,
}

/// Ergonomic descriptor for constructing a subdivided ground plane `Mesh3D`.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct GroundPlaneDesc {
    /// Human-readable mesh name.
    pub(crate) name: String,
    /// Plane width along X.
    #[get(type(copy))]
    pub(crate) width: f32,
    /// Plane depth along Z.
    #[get(type(copy))]
    pub(crate) depth: f32,
    /// Grid subdivisions per axis (clamped to `1..=16`).
    #[get(type(copy))]
    pub(crate) subdivisions: usize,
    /// Surface PBR material.
    #[get(type(copy))]
    pub(crate) material: PbrMaterial,
}

/// Nanite-style virtualized geometry cluster storing tight bounds, normal cone, and triangle slice.
#[derive(Clone, Copy, Data, Debug, New, PartialEq)]
pub struct Meshlet3D {
    /// First triangle index inside `Mesh3D::indices`.
    #[get(type(copy))]
    pub(crate) first_tri: u32,
    /// Number of triangles belonging to this meshlet cluster (`<= 64`).
    #[get(type(copy))]
    pub(crate) tri_count: u32,
    /// Tight local-space bounding box enclosing all cluster vertices.
    #[get(type(copy))]
    pub(crate) bounds: AxisAlignedBox3D,
    /// Average outward normal cone axis for backface cluster culling.
    #[get(type(copy))]
    pub(crate) cone_axis: Vec3,
    /// Minimum dot product between member face normals and `cone_axis`.
    #[get(type(copy))]
    pub(crate) cone_cutoff: f32,
    /// Geometric screen-space error metric used for continuous LOD transitions.
    #[get(type(copy))]
    pub(crate) screen_error: f32,
}

/// Indexed triangle mesh with local axis-aligned bounding box, Nanite-style meshlet clusters, and default PBR material.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct Mesh3D {
    /// Human-readable asset name.
    pub(crate) name: String,
    /// Contiguous vertex buffer.
    pub(crate) vertices: Vec<Vertex3D>,
    /// Triangle index triplets `[i0, i1, i2]`.
    pub(crate) indices: Vec<[u32; 3]>,
    /// Precomputed local-space bounding box.
    #[get(type(copy))]
    pub(crate) bounds: AxisAlignedBox3D,
    /// Default PBR surface material.
    #[get(type(copy))]
    pub(crate) material: PbrMaterial,
    /// Optional per-part sub-materials indexed by `tri_materials[tri_idx] - 1` when non-zero.
    pub(crate) sub_materials: Vec<PbrMaterial>,
    /// Optional per-triangle material slot table (`0` uses the instance primary material, `k > 0` uses `sub_materials[k - 1]`).
    pub(crate) tri_materials: Vec<u16>,
    /// Partitioned Nanite-style meshlet clusters for hierarchical culling and LOD streaming.
    pub(crate) meshlets: Vec<Meshlet3D>,
    /// Optional per-vertex skeletal skinning sidecar (empty for static meshes -> zero overhead).
    pub(crate) skin_influences: Vec<MeshSkinInfluence3D>,
    /// Optional Blender shape key / glTF morph target sidecars (empty when unmorphed).
    pub(crate) morph_targets: Vec<MorphTarget3D>,
    /// Optional index into the scene `PrincipledMaterial3D` table.
    #[get(type(copy))]
    pub(crate) material_index: Option<u32>,
    /// Whether this mesh is a closed outward-wound volume eligible for screen-space backface and normal-cone culling.
    #[get(type(copy))]
    pub(crate) is_closed: bool,
}

/// Multi-level Level-of-Detail (LOD) mesh chain (`LOD0` full detail through `LOD2` distant proxy).
#[derive(Clone, Data, Debug, PartialEq)]
pub struct MeshLodChain {
    /// Ordered detail levels from highest (`[0]`) to lowest (`[len - 1]`).
    pub(crate) levels: Vec<Mesh3D>,
}

/// Result returned by `ModelImporter3D` containing imported mesh LOD chains and telemetry.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct ImportedModel3D {
    /// Model name extracted from source or fallback label.
    pub(crate) name: String,
    /// Source interchange format.
    #[get(type(copy))]
    pub(crate) format: ModelFormat,
    /// Imported mesh LOD chains.
    pub(crate) meshes: Vec<MeshLodChain>,
    /// Total imported `LOD0` vertices.
    #[get(type(copy))]
    pub(crate) total_vertices: usize,
    /// Total imported `LOD0` triangles.
    #[get(type(copy))]
    pub(crate) total_triangles: usize,
}

/// Stateless 3D model importer supporting Wavefront `.obj` and glTF 2.0 `.gltf` JSON assets.
#[derive(Clone, Copy, Debug, Default)]
pub struct ModelImporter3D;
