use super::*;

/// Pre-baked 2D affine UV transform implementing `KHR_texture_transform`.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct TextureTransform3D {
    /// UV translation offset `(u, v)`.
    #[get(type(copy))]
    pub(crate) offset: Vec2,
    /// Counter-clockwise UV rotation in radians.
    #[get(type(copy))]
    pub(crate) rotation: f32,
    /// UV scale `(su, sv)`.
    #[get(type(copy))]
    pub(crate) scale: Vec2,
    /// Pre-baked 2x3 affine matrix `[m00, m01, m02, m10, m11, m12]` for single-FMA shader UV evaluation.
    #[get(type(copy))]
    pub(crate) uv_matrix: [f32; 6],
}

/// Texture binding reference pairing a texture pool index, UV set, and optional `KHR_texture_transform`.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct TextureSlot3D {
    /// Texture asset index inside the scene texture table.
    #[get(type(copy))]
    pub(crate) texture_index: u32,
    /// UV attribute channel index (`0` = `TEXCOORD_0`, `1` = `TEXCOORD_1`).
    #[get(type(copy))]
    pub(crate) tex_coord: u8,
    /// Per-slot affine UV transform (`KHR_texture_transform`).
    #[get(type(copy))]
    pub(crate) transform: TextureTransform3D,
}

/// Complete 1:1 Blender 4.x/5.x Principled BSDF material supporting glTF 2.0 core and all KHR PBR extensions.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct PrincipledMaterial3D {
    /// Human-readable Blender material name.
    pub(crate) name: String,
    /// Linear base albedo RGBA multiplier (`[1.0, 1.0, 1.0, 1.0]` default).
    #[get(type(copy))]
    pub(crate) base_color_factor: [f32; 4],
    /// Optional sRGB base color texture binding.
    #[get(type(copy))]
    pub(crate) base_color_texture: Option<TextureSlot3D>,
    /// Metallic factor in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) metallic_factor: f32,
    /// Perceptual roughness factor in `[0.04, 1.0]`.
    #[get(type(copy))]
    pub(crate) roughness_factor: f32,
    /// Optional linear metallic-roughness texture (`G` = roughness, `B` = metallic).
    #[get(type(copy))]
    pub(crate) metallic_roughness_texture: Option<TextureSlot3D>,
    /// Optional tangent-space normal map binding.
    #[get(type(copy))]
    pub(crate) normal_texture: Option<TextureSlot3D>,
    /// Normal map tangent-plane scale multiplier.
    #[get(type(copy))]
    pub(crate) normal_scale: f32,
    /// Optional ambient occlusion map binding (`R` channel).
    #[get(type(copy))]
    pub(crate) occlusion_texture: Option<TextureSlot3D>,
    /// Ambient occlusion strength in `[0.0, 1.0]`.
    #[get(type(copy))]
    pub(crate) occlusion_strength: f32,
    /// Linear base emissive RGB color.
    #[get(type(copy))]
    pub(crate) emissive_factor: [f32; 3],
    /// Optional sRGB emissive texture binding.
    #[get(type(copy))]
    pub(crate) emissive_texture: Option<TextureSlot3D>,
    /// HDR emissive luminance multiplier from `KHR_materials_emissive_strength`.
    #[get(type(copy))]
    pub(crate) emissive_strength: f32,
    /// Alpha compositing mode (`Opaque`, `Mask`, `Blend`).
    #[get(type(copy))]
    pub(crate) alpha_mode: AlphaMode3D,
    /// Alpha cutout threshold when `alpha_mode == AlphaMode3D::Mask`.
    #[get(type(copy))]
    pub(crate) alpha_cutoff: f32,
    /// Whether backface culling is disabled for thin double-sided geometry.
    #[get(type(copy))]
    pub(crate) double_sided: bool,
    /// Whether lighting is bypassed (`KHR_materials_unlit`).
    #[get(type(copy))]
    pub(crate) unlit: bool,
    /// Dielectric index of refraction from `KHR_materials_ior` (default `1.5`).
    #[get(type(copy))]
    pub(crate) ior: f32,
    /// Dielectric specular intensity scalar from `KHR_materials_specular`.
    #[get(type(copy))]
    pub(crate) specular_factor: f32,
    /// Dielectric specular tint RGB from `KHR_materials_specular`.
    #[get(type(copy))]
    pub(crate) specular_color_factor: [f32; 3],
    /// Optional `KHR_materials_specular` factor texture (`A` channel).
    #[get(type(copy))]
    pub(crate) specular_texture: Option<TextureSlot3D>,
    /// Optional `KHR_materials_specular` RGB tint texture.
    #[get(type(copy))]
    pub(crate) specular_color_texture: Option<TextureSlot3D>,
    /// Clearcoat layer weight from `KHR_materials_clearcoat`.
    #[get(type(copy))]
    pub(crate) clearcoat_factor: f32,
    /// Clearcoat layer roughness from `KHR_materials_clearcoat`.
    #[get(type(copy))]
    pub(crate) clearcoat_roughness_factor: f32,
    /// Optional clearcoat intensity texture (`R` channel).
    #[get(type(copy))]
    pub(crate) clearcoat_texture: Option<TextureSlot3D>,
    /// Optional clearcoat roughness texture (`G` channel).
    #[get(type(copy))]
    pub(crate) clearcoat_roughness_texture: Option<TextureSlot3D>,
    /// Optional clearcoat tangent-space normal map.
    #[get(type(copy))]
    pub(crate) clearcoat_normal_texture: Option<TextureSlot3D>,
    /// Optical transmission factor from `KHR_materials_transmission` (`0.0..=1.0`).
    #[get(type(copy))]
    pub(crate) transmission_factor: f32,
    /// Optional optical transmission texture (`R` channel).
    #[get(type(copy))]
    pub(crate) transmission_texture: Option<TextureSlot3D>,
    /// Refractive volume thickness from `KHR_materials_volume` in meters.
    #[get(type(copy))]
    pub(crate) thickness_factor: f32,
    /// Beer-Lambert optical attenuation distance from `KHR_materials_volume`.
    #[get(type(copy))]
    pub(crate) attenuation_distance: f32,
    /// Beer-Lambert optical attenuation color from `KHR_materials_volume`.
    #[get(type(copy))]
    pub(crate) attenuation_color: [f32; 3],
    /// Grazing microfiber sheen RGB tint from `KHR_materials_sheen`.
    #[get(type(copy))]
    pub(crate) sheen_color_factor: [f32; 3],
    /// Sheen layer roughness from `KHR_materials_sheen`.
    #[get(type(copy))]
    pub(crate) sheen_roughness_factor: f32,
    /// Optional sRGB sheen color texture.
    #[get(type(copy))]
    pub(crate) sheen_color_texture: Option<TextureSlot3D>,
    /// Optional linear sheen roughness texture (`A` channel).
    #[get(type(copy))]
    pub(crate) sheen_roughness_texture: Option<TextureSlot3D>,
}

/// Cache-aligned 160-byte GPU std140 material block uploaded to Metal/WGSL/GLSL/HLSL storage buffers.
#[repr(C, align(16))]
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct GpuMaterialData3D {
    /// Linear base albedo RGBA multiplier.
    #[get(type(copy))]
    pub(crate) base_color_factor: [f32; 4],
    /// Linear HDR emissive RGB (`emissive * emissive_strength`) and `alpha_cutoff` in `.w`.
    #[get(type(copy))]
    pub(crate) emissive_alpha_cutoff: [f32; 4],
    /// `[metallic, roughness, ior, specular_factor]`.
    #[get(type(copy))]
    pub(crate) pbr_ior_specular: [f32; 4],
    /// `[specular_color.r, specular_color.g, specular_color.b, clearcoat_factor]`.
    #[get(type(copy))]
    pub(crate) specular_color_clearcoat: [f32; 4],
    /// `[clearcoat_roughness, normal_scale, occlusion_strength, transmission_factor]`.
    #[get(type(copy))]
    pub(crate) clearcoat_normal_occ_trans: [f32; 4],
    /// `[attenuation_color.r, attenuation_color.g, attenuation_color.b, thickness_factor]`.
    #[get(type(copy))]
    pub(crate) volume_attenuation: [f32; 4],
    /// `[sheen_color.r, sheen_color.g, sheen_color.b, sheen_roughness]`.
    #[get(type(copy))]
    pub(crate) sheen_color_roughness: [f32; 4],
    /// Primary bindless texture indices `[base_color, metallic_roughness, normal, occlusion]`.
    #[get(type(copy))]
    pub(crate) tex_indices_a: [u32; 4],
    /// Secondary bindless texture indices `[emissive, clearcoat, sheen, transmission]`.
    #[get(type(copy))]
    pub(crate) tex_indices_b: [u32; 4],
    /// `[flags_bitmask, attenuation_distance.to_bits(), clearcoat_normal_tex, specular_tex]`.
    #[get(type(copy))]
    pub(crate) flags_volume: [u32; 4],
}
