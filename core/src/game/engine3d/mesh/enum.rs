/// Supported 3D model interchange formats parsed natively by `ModelImporter3D`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ModelFormat {
    /// Wavefront `.obj` ASCII geometry format (`v`, `vt`, `vn`, `f`, `usemtl`, `mtllib`).
    #[default]
    Obj,
    /// Khronos glTF 2.0 `.gltf` JSON descriptor with buffer views, accessors, and Principled PBR materials.
    GltfJson,
    /// Khronos glTF 2.0 `.glb` self-contained binary container.
    GlbBinary,
    /// Zero-copy baked `.euv3d` runtime asset bundle (meshlets, QEM LODs, pre-baked BVH4).
    Euv3dBinary,
    /// Native Blender `.blend` header and DNA metadata inspection payload.
    BlendInspect,
}

/// Optional procedural micro-detail shading mode attached to a `PbrMaterial`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SurfaceDetailMode {
    /// Pure physically based Cook-Torrance GGX material without procedural pattern overlays.
    #[default]
    None,
    /// Procedural glass facade grid with emissive office windows for architectural towers.
    ArchitecturalFacade,
    /// Procedural urban road surface with curb/sidewalk borders and asphalt micro-grain.
    RoadSurface,
    /// Animated photorealistic Beer-Lambert liquid ocean water with Gerstner waves, Fresnel reflections, sun glitter, and shoreline foam.
    OceanWater,
}
