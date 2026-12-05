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
    /// Procedural multi-archetype architectural facade with reflective curtain-wall glass, limestone ashlar, brick courses, and fluted concrete panels.
    ArchitecturalFacade,
    /// Procedural urban ground surface with wet asphalt, chamfered granite curbs, concrete slab sidewalks, cobblestone plazas, park grass, and winding river channel.
    RoadSurface,
    /// Animated photorealistic Beer-Lambert liquid ocean water with Gerstner waves, Fresnel reflections, sun glitter, and shoreline foam.
    OceanWater,
    /// Procedural running-bond architectural brick and terracotta masonry with mortar courses and subtle apartment windows.
    MasonryBrick,
    /// Procedural coursed travertine/granite ashlar stonework with beveled mortar joints and damp mossy crevices.
    StoneCobble,
    /// Procedural organic botanical foliage and meadow shading with cellular leaf variation and sunlit subsurface translucency.
    OrganicFoliage,
    /// Soft volumetric cumulus cloud shading with sunlit silver-lining forward scattering and cool atmospheric undersides.
    VolumetricCloud,
    /// Animated shimmering turquoise river water surface with directional current ripples, sky reflections, and caustics.
    RiverWater,
}
