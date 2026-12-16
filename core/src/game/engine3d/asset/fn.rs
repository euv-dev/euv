use super::*;

/// Rounds `value` upward to the next multiple of `EUV3D_SECTION_ALIGNMENT` (`64` bytes).
///
/// # Arguments
///
/// - `usize` - Unaligned byte offset or length.
///
/// # Returns
///
/// - `usize` - 64-byte-aligned offset `>= value`.
#[must_use]
pub(crate) fn align_up_64(value: usize) -> usize {
    let mask: usize = EUV3D_SECTION_ALIGNMENT - 1;
    (value + mask) & !mask
}

/// Computes a deterministic 64-bit FNV-1a content digest over `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice.
///
/// # Returns
///
/// - `u64` - 64-bit FNV-1a hash value.
#[must_use]
pub(crate) fn compute_fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = EUV3D_FNV1A_OFFSET;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(EUV3D_FNV1A_PRIME);
    }
    hash
}

/// Reads a little-endian `u16` at `offset` from `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<u16, String>` - Decoded unsigned 16-bit integer or bounds error.
pub(crate) fn read_u16_le(bytes: &[u8], offset: usize) -> Result<u16, String> {
    let end: usize = offset + 2;
    if end > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    Ok(u16::from_le_bytes([bytes[offset], bytes[offset + 1]]))
}

/// Reads a little-endian `u32` at `offset` from `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<u32, String>` - Decoded unsigned 32-bit integer or bounds error.
pub(crate) fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, String> {
    let end: usize = offset + 4;
    if end > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    Ok(u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ]))
}

/// Reads a little-endian `u64` at `offset` from `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<u64, String>` - Decoded unsigned 64-bit integer or bounds error.
pub(crate) fn read_u64_le(bytes: &[u8], offset: usize) -> Result<u64, String> {
    let end: usize = offset + 8;
    if end > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    Ok(u64::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
        bytes[offset + 4],
        bytes[offset + 5],
        bytes[offset + 6],
        bytes[offset + 7],
    ]))
}

/// Reads a little-endian `f32` at `offset` from `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<f32, String>` - Decoded 32-bit IEEE float or bounds error.
pub(crate) fn read_f32_le(bytes: &[u8], offset: usize) -> Result<f32, String> {
    let bits: u32 = read_u32_le(bytes, offset)?;
    Ok(f32::from_bits(bits))
}

/// Appends a 3D vector as 12 little-endian bytes onto `dst`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination binary stream.
/// - `Vec3` - Vector to serialize.
pub(crate) fn push_vec3_le(dst: &mut Vec<u8>, value: Vec3) {
    dst.extend_from_slice(&value.get_x().to_le_bytes());
    dst.extend_from_slice(&value.get_y().to_le_bytes());
    dst.extend_from_slice(&value.get_z().to_le_bytes());
}

/// Reads a 12-byte little-endian `Vec3` from `bytes` starting at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<Vec3, String>` - Decoded vector or truncation error.
pub(crate) fn read_vec3_le(bytes: &[u8], offset: usize) -> Result<Vec3, String> {
    let x: f32 = read_f32_le(bytes, offset)?;
    let y: f32 = read_f32_le(bytes, offset + 4)?;
    let z: f32 = read_f32_le(bytes, offset + 8)?;
    Ok(Vec3::new(x, y, z))
}

/// Serializes one 64-byte `Vertex3D` in deterministic little-endian layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination vertex byte buffer.
/// - `&Vertex3D` - Vertex to serialize.
pub(crate) fn push_vertex_bytes(dst: &mut Vec<u8>, vertex: &Vertex3D) {
    push_vec3_le(dst, vertex.get_position());
    push_vec3_le(dst, vertex.get_normal());
    let tangent: [f32; 4] = vertex.get_tangent();
    for lane in tangent {
        dst.extend_from_slice(&lane.to_le_bytes());
    }
    let uv0: [f32; 2] = vertex.get_uv0();
    dst.extend_from_slice(&uv0[0].to_le_bytes());
    dst.extend_from_slice(&uv0[1].to_le_bytes());
    let uv1: [f32; 2] = vertex.get_uv1();
    dst.extend_from_slice(&uv1[0].to_le_bytes());
    dst.extend_from_slice(&uv1[1].to_le_bytes());
    dst.extend_from_slice(&vertex.get_color0());
    dst.extend_from_slice(&vertex.get_flags().to_le_bytes());
}

/// Deserializes one 64-byte `Vertex3D` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source vertex section slice.
/// - `usize` - Byte offset of the vertex record.
///
/// # Returns
///
/// - `Result<Vertex3D, String>` - Decoded vertex or truncation error.
pub(crate) fn read_vertex_bytes(bytes: &[u8], offset: usize) -> Result<Vertex3D, String> {
    if offset + EUV3D_VERTEX_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let pos: Vec3 = read_vec3_le(bytes, offset)?;
    let norm: Vec3 = read_vec3_le(bytes, offset + 12)?;
    let tangent: [f32; 4] = [
        read_f32_le(bytes, offset + 24)?,
        read_f32_le(bytes, offset + 28)?,
        read_f32_le(bytes, offset + 32)?,
        read_f32_le(bytes, offset + 36)?,
    ];
    let uv0: [f32; 2] = [
        read_f32_le(bytes, offset + 40)?,
        read_f32_le(bytes, offset + 44)?,
    ];
    let uv1: [f32; 2] = [
        read_f32_le(bytes, offset + 48)?,
        read_f32_le(bytes, offset + 52)?,
    ];
    let color0: [u8; 4] = [
        bytes[offset + 56],
        bytes[offset + 57],
        bytes[offset + 58],
        bytes[offset + 59],
    ];
    let flags: u32 = read_u32_le(bytes, offset + 60)?;
    Ok(Vertex3D::from_full(
        pos, norm, tangent, uv0, uv1, color0, flags,
    ))
}

/// Serializes one 48-byte `MeshSkinInfluence3D` record in little-endian layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination skin section byte buffer.
/// - `&MeshSkinInfluence3D` - Skin influence record to serialize.
pub(crate) fn push_skin_bytes(dst: &mut Vec<u8>, skin: &MeshSkinInfluence3D) {
    for joint in skin.get_joints_0() {
        dst.extend_from_slice(&joint.to_le_bytes());
    }
    for weight in skin.get_weights_0() {
        dst.extend_from_slice(&weight.to_le_bytes());
    }
    for joint in skin.get_joints_1() {
        dst.extend_from_slice(&joint.to_le_bytes());
    }
    for weight in skin.get_weights_1() {
        dst.extend_from_slice(&weight.to_le_bytes());
    }
}

/// Deserializes one 48-byte `MeshSkinInfluence3D` record from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source skin section slice.
/// - `usize` - Byte offset of the record.
///
/// # Returns
///
/// - `Result<MeshSkinInfluence3D, String>` - Decoded skin influence record or truncation error.
pub(crate) fn read_skin_bytes(bytes: &[u8], offset: usize) -> Result<MeshSkinInfluence3D, String> {
    if offset + EUV3D_SKIN_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let joints_0: [u16; 4] = [
        read_u16_le(bytes, offset)?,
        read_u16_le(bytes, offset + 2)?,
        read_u16_le(bytes, offset + 4)?,
        read_u16_le(bytes, offset + 6)?,
    ];
    let weights_0: [f32; 4] = [
        read_f32_le(bytes, offset + 8)?,
        read_f32_le(bytes, offset + 12)?,
        read_f32_le(bytes, offset + 16)?,
        read_f32_le(bytes, offset + 20)?,
    ];
    let joints_1: [u16; 4] = [
        read_u16_le(bytes, offset + 24)?,
        read_u16_le(bytes, offset + 26)?,
        read_u16_le(bytes, offset + 28)?,
        read_u16_le(bytes, offset + 30)?,
    ];
    let weights_1: [f32; 4] = [
        read_f32_le(bytes, offset + 32)?,
        read_f32_le(bytes, offset + 36)?,
        read_f32_le(bytes, offset + 40)?,
        read_f32_le(bytes, offset + 44)?,
    ];
    Ok(MeshSkinInfluence3D::new(
        joints_0, weights_0, joints_1, weights_1,
    ))
}

/// Serializes one 52-byte `Meshlet3D` cluster descriptor in little-endian layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination meshlet byte buffer.
/// - `&Meshlet3D` - Meshlet cluster to serialize.
pub(crate) fn push_meshlet_bytes(dst: &mut Vec<u8>, meshlet: &Meshlet3D) {
    dst.extend_from_slice(&meshlet.get_first_tri().to_le_bytes());
    dst.extend_from_slice(&meshlet.get_tri_count().to_le_bytes());
    push_vec3_le(dst, meshlet.get_bounds().get_min());
    push_vec3_le(dst, meshlet.get_bounds().get_max());
    push_vec3_le(dst, meshlet.get_cone_axis());
    dst.extend_from_slice(&meshlet.get_cone_cutoff().to_le_bytes());
    dst.extend_from_slice(&meshlet.get_screen_error().to_le_bytes());
}

/// Deserializes one 52-byte `Meshlet3D` cluster descriptor from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source meshlet section slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<Meshlet3D, String>` - Decoded meshlet or truncation error.
pub(crate) fn read_meshlet_bytes(bytes: &[u8], offset: usize) -> Result<Meshlet3D, String> {
    if offset + EUV3D_MESHLET_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let first_tri: u32 = read_u32_le(bytes, offset)?;
    let tri_count: u32 = read_u32_le(bytes, offset + 4)?;
    let bmin: Vec3 = read_vec3_le(bytes, offset + 8)?;
    let bmax: Vec3 = read_vec3_le(bytes, offset + 20)?;
    let cone_axis: Vec3 = read_vec3_le(bytes, offset + 32)?;
    let cone_cutoff: f32 = read_f32_le(bytes, offset + 44)?;
    let screen_error: f32 = read_f32_le(bytes, offset + 48)?;
    Ok(Meshlet3D::new(
        first_tri,
        tri_count,
        AxisAlignedBox3D::new(bmin, bmax),
        cone_axis,
        cone_cutoff,
        screen_error,
    ))
}

/// Serializes one 128-byte SIMD `Bvh4Node` in little-endian layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination BVH4 node section buffer.
/// - `&Bvh4Node` - BVH4 node to serialize.
pub(crate) fn push_bvh4_node_bytes(dst: &mut Vec<u8>, node: &Bvh4Node) {
    let Bvh4Node {
        min_x,
        min_y,
        min_z,
        max_x,
        max_y,
        max_z,
        child,
        leaf_count,
        valid_count,
        _pad,
    } = *node;
    for arr in [min_x, min_y, min_z, max_x, max_y, max_z] {
        for value in arr {
            dst.extend_from_slice(&value.to_le_bytes());
        }
    }
    for lane in child {
        dst.extend_from_slice(&lane.to_le_bytes());
    }
    dst.extend_from_slice(&leaf_count);
    dst.push(valid_count);
    dst.extend_from_slice(&_pad);
}

/// Deserializes one 128-byte SIMD `Bvh4Node` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source BVH4 node section slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<Bvh4Node, String>` - Decoded BVH4 node or truncation error.
pub(crate) fn read_bvh4_node_bytes(bytes: &[u8], offset: usize) -> Result<Bvh4Node, String> {
    if offset + EUV3D_BVH4_NODE_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let mut floats: [[f32; 4]; 6] = [[0.0; 4]; 6];
    let mut cursor: usize = offset;
    for group in floats.iter_mut() {
        for lane in group.iter_mut() {
            *lane = read_f32_le(bytes, cursor)?;
            cursor += 4;
        }
    }
    let mut child: [u32; 4] = [0; 4];
    for lane in child.iter_mut() {
        *lane = read_u32_le(bytes, cursor)?;
        cursor += 4;
    }
    let leaf_count: [u8; 4] = [
        bytes[cursor],
        bytes[cursor + 1],
        bytes[cursor + 2],
        bytes[cursor + 3],
    ];
    let valid_count: u8 = bytes[cursor + 4];
    Ok(Bvh4Node {
        min_x: floats[0],
        min_y: floats[1],
        min_z: floats[2],
        max_x: floats[3],
        max_y: floats[4],
        max_z: floats[5],
        child,
        leaf_count,
        valid_count,
        _pad: [0u8; 11],
    })
}

/// Serializes one 160-byte `BvhTri4` SIMD leaf packet in little-endian layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination BVH leaf packet section buffer.
/// - `&BvhTri4` - Leaf triangle packet to serialize.
pub(crate) fn push_bvh_tri4_bytes(dst: &mut Vec<u8>, packet: &BvhTri4) {
    let BvhTri4 {
        v0x,
        v0y,
        v0z,
        e1x,
        e1y,
        e1z,
        e2x,
        e2y,
        e2z,
        tri_indices,
    } = *packet;
    for arr in [v0x, v0y, v0z, e1x, e1y, e1z, e2x, e2y, e2z] {
        for value in arr {
            dst.extend_from_slice(&value.to_le_bytes());
        }
    }
    for tri_idx in tri_indices {
        dst.extend_from_slice(&tri_idx.to_le_bytes());
    }
}

/// Deserializes one 160-byte `BvhTri4` SIMD leaf packet from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source BVH leaf packet section slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<BvhTri4, String>` - Decoded leaf triangle packet or truncation error.
pub(crate) fn read_bvh_tri4_bytes(bytes: &[u8], offset: usize) -> Result<BvhTri4, String> {
    if offset + EUV3D_BVH_TRI4_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let mut floats: [[f32; 4]; 9] = [[0.0; 4]; 9];
    let mut cursor: usize = offset;
    for group in floats.iter_mut() {
        for lane in group.iter_mut() {
            *lane = read_f32_le(bytes, cursor)?;
            cursor += 4;
        }
    }
    let mut tri_indices: [u32; 4] = [u32::MAX; 4];
    for lane in tri_indices.iter_mut() {
        *lane = read_u32_le(bytes, cursor)?;
        cursor += 4;
    }
    Ok(BvhTri4 {
        v0x: floats[0],
        v0y: floats[1],
        v0z: floats[2],
        e1x: floats[3],
        e1y: floats[4],
        e1z: floats[5],
        e2x: floats[6],
        e2y: floats[7],
        e2z: floats[8],
        tri_indices,
    })
}

/// Encodes `SurfaceDetailMode` to a compact byte discriminant.
///
/// # Arguments
///
/// - `SurfaceDetailMode` - Procedural surface detail enum.
///
/// # Returns
///
/// - `u8` - Compact numeric discriminant.
#[must_use]
pub(crate) fn surface_detail_to_u8(mode: SurfaceDetailMode) -> u8 {
    match mode {
        SurfaceDetailMode::None => 0,
        SurfaceDetailMode::ArchitecturalFacade => 1,
        SurfaceDetailMode::RoadSurface => 2,
        SurfaceDetailMode::OceanWater => 3,
        SurfaceDetailMode::MasonryBrick => 4,
        SurfaceDetailMode::StoneCobble => 5,
        SurfaceDetailMode::OrganicFoliage => 6,
        SurfaceDetailMode::VolumetricCloud => 7,
        SurfaceDetailMode::RiverWater => 8,
    }
}

/// Decodes a compact byte discriminant into `SurfaceDetailMode`.
///
/// # Arguments
///
/// - `u8` - Encoded byte tag.
///
/// # Returns
///
/// - `SurfaceDetailMode` - Restored procedural surface detail enum.
#[must_use]
pub(crate) fn u8_to_surface_detail(tag: u8) -> SurfaceDetailMode {
    match tag {
        1 => SurfaceDetailMode::ArchitecturalFacade,
        2 => SurfaceDetailMode::RoadSurface,
        3 => SurfaceDetailMode::OceanWater,
        4 => SurfaceDetailMode::MasonryBrick,
        5 => SurfaceDetailMode::StoneCobble,
        6 => SurfaceDetailMode::OrganicFoliage,
        7 => SurfaceDetailMode::VolumetricCloud,
        8 => SurfaceDetailMode::RiverWater,
        _ => SurfaceDetailMode::None,
    }
}

/// Serializes one 128-byte padded `BvhTriangle` shading record in little-endian layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination BVH triangle section buffer.
/// - `&BvhTriangle` - Shading triangle to serialize.
pub(crate) fn push_bvh_tri_bytes(dst: &mut Vec<u8>, tri: &BvhTriangle) {
    push_vec3_le(dst, tri.get_v0());
    push_vec3_le(dst, tri.get_edge1());
    push_vec3_le(dst, tri.get_edge2());
    push_vec3_le(dst, tri.get_normal());
    push_vec3_le(dst, tri.get_centroid());
    push_vec3_le(dst, tri.get_bounds().get_min());
    push_vec3_le(dst, tri.get_bounds().get_max());
    let mat: PbrMaterial = tri.get_material();
    push_vec3_le(dst, mat.get_base_color());
    dst.extend_from_slice(&mat.get_metallic().to_le_bytes());
    dst.extend_from_slice(&mat.get_roughness().to_le_bytes());
    push_vec3_le(dst, mat.get_emissive());
    dst.extend_from_slice(&mat.get_reflectivity().to_le_bytes());
    dst.push(surface_detail_to_u8(mat.get_surface_detail()));
    dst.extend_from_slice(&tri.get_material_slot().to_le_bytes());
    dst.extend_from_slice(&[0u8; 5]);
}

/// Deserializes one 128-byte padded `BvhTriangle` shading record from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Source BVH triangle section slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<BvhTriangle, String>` - Decoded shading triangle or truncation error.
pub(crate) fn read_bvh_tri_bytes(bytes: &[u8], offset: usize) -> Result<BvhTriangle, String> {
    if offset + EUV3D_BVH_TRI_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let v0: Vec3 = read_vec3_le(bytes, offset)?;
    let edge1: Vec3 = read_vec3_le(bytes, offset + 12)?;
    let edge2: Vec3 = read_vec3_le(bytes, offset + 24)?;
    let normal: Vec3 = read_vec3_le(bytes, offset + 36)?;
    let centroid: Vec3 = read_vec3_le(bytes, offset + 48)?;
    let bmin: Vec3 = read_vec3_le(bytes, offset + 60)?;
    let bmax: Vec3 = read_vec3_le(bytes, offset + 72)?;
    let base_color: Vec3 = read_vec3_le(bytes, offset + 84)?;
    let metallic: f32 = read_f32_le(bytes, offset + 96)?;
    let roughness: f32 = read_f32_le(bytes, offset + 100)?;
    let emissive: Vec3 = read_vec3_le(bytes, offset + 104)?;
    let reflectivity: f32 = read_f32_le(bytes, offset + 116)?;
    let surface_detail: SurfaceDetailMode = u8_to_surface_detail(bytes[offset + 120]);
    let material_slot: u16 = read_u16_le(bytes, offset + 121)?;
    let material: PbrMaterial = PbrMaterial {
        base_color,
        metallic,
        roughness,
        emissive,
        reflectivity,
        surface_detail,
    };
    Ok(BvhTriangle {
        v0,
        edge1,
        edge2,
        normal,
        centroid,
        bounds: AxisAlignedBox3D::new(bmin, bmax),
        material,
        material_slot,
    })
}

/// Converts a `PbrMaterial` into its serializable `.euv3d` record.
///
/// # Arguments
///
/// - `PbrMaterial` - Source legacy PBR material.
///
/// # Returns
///
/// - `Euv3dLegacyPbrRecord` - Serializable record.
#[must_use]
pub(crate) fn pbr_to_record(mat: PbrMaterial) -> Euv3dLegacyPbrRecord {
    Euv3dLegacyPbrRecord {
        base_color: mat.get_base_color().to_array(),
        metallic: mat.get_metallic(),
        roughness: mat.get_roughness(),
        emissive: mat.get_emissive().to_array(),
        reflectivity: mat.get_reflectivity(),
        surface_detail: surface_detail_to_u8(mat.get_surface_detail()),
    }
}

/// Restores a `PbrMaterial` from its `.euv3d` record.
///
/// # Arguments
///
/// - `&Euv3dLegacyPbrRecord` - Serialized material record.
///
/// # Returns
///
/// - `PbrMaterial` - Restored PBR material.
#[must_use]
pub(crate) fn record_to_pbr(rec: &Euv3dLegacyPbrRecord) -> PbrMaterial {
    PbrMaterial {
        base_color: Vec3::from_array(rec.base_color),
        metallic: rec.metallic,
        roughness: rec.roughness,
        emissive: Vec3::from_array(rec.emissive),
        reflectivity: rec.reflectivity,
        surface_detail: u8_to_surface_detail(rec.surface_detail),
    }
}

/// Converts an optional `TextureSlot3D` into a serializable record.
///
/// # Arguments
///
/// - `Option<TextureSlot3D>` - Source texture slot.
///
/// # Returns
///
/// - `Option<Euv3dTextureSlotRecord>` - Serializable slot record.
#[must_use]
pub(crate) fn slot_to_record(slot: Option<TextureSlot3D>) -> Option<Euv3dTextureSlotRecord> {
    slot.map(|entry: TextureSlot3D| {
        let transform: TextureTransform3D = entry.get_transform();
        Euv3dTextureSlotRecord {
            texture_index: entry.get_texture_index(),
            tex_coord: entry.get_tex_coord(),
            offset: [
                transform.get_offset().get_x(),
                transform.get_offset().get_y(),
            ],
            rotation: transform.get_rotation(),
            uv_scale: [transform.get_scale().get_x(), transform.get_scale().get_y()],
        }
    })
}

/// Restores an optional `TextureSlot3D` from its serialized record.
///
/// # Arguments
///
/// - `Option<Euv3dTextureSlotRecord>` - Serialized slot record.
///
/// # Returns
///
/// - `Option<TextureSlot3D>` - Restored texture slot with pre-baked 2x3 transform matrix.
#[must_use]
pub(crate) fn record_to_slot(record: Option<Euv3dTextureSlotRecord>) -> Option<TextureSlot3D> {
    record.map(|entry: Euv3dTextureSlotRecord| {
        let transform: TextureTransform3D = TextureTransform3D::from_trs(
            Vec2::new(entry.offset[0], entry.offset[1]),
            entry.rotation,
            Vec2::new(entry.uv_scale[0], entry.uv_scale[1]),
        );
        let mut slot: TextureSlot3D =
            TextureSlot3D::from_index(entry.texture_index, entry.tex_coord);
        slot.set_transform(transform);
        slot
    })
}

/// Converts a `PrincipledMaterial3D` into its serializable `.euv3d` record.
///
/// # Arguments
///
/// - `&PrincipledMaterial3D` - Source Principled BSDF material.
///
/// # Returns
///
/// - `Euv3dMaterialRecord` - Serializable record preserving all KHR extensions.
#[must_use]
pub(crate) fn material_to_record(mat: &PrincipledMaterial3D) -> Euv3dMaterialRecord {
    let alpha_mode: u8 = match mat.get_alpha_mode() {
        AlphaMode3D::Opaque => 0,
        AlphaMode3D::Mask => 1,
        AlphaMode3D::Blend => 2,
    };
    let raw_attenuation: f32 = mat.get_attenuation_distance();
    let attenuation_distance: f32 = if raw_attenuation.is_finite() && raw_attenuation > 0.0 {
        raw_attenuation.min(1.0e9_f32)
    } else {
        1.0e9_f32
    };
    Euv3dMaterialRecord {
        name: mat.get_name().clone(),
        base_color_factor: mat.get_base_color_factor(),
        metallic_factor: mat.get_metallic_factor(),
        roughness_factor: mat.get_roughness_factor(),
        normal_scale: mat.get_normal_scale(),
        occlusion_strength: mat.get_occlusion_strength(),
        emissive_factor: mat.get_emissive_factor(),
        emissive_strength: mat.get_emissive_strength(),
        ior: mat.get_ior(),
        specular_factor: mat.get_specular_factor(),
        specular_color_factor: mat.get_specular_color_factor(),
        clearcoat_factor: mat.get_clearcoat_factor(),
        clearcoat_roughness_factor: mat.get_clearcoat_roughness_factor(),
        transmission_factor: mat.get_transmission_factor(),
        thickness_factor: mat.get_thickness_factor(),
        attenuation_distance,
        attenuation_color: mat.get_attenuation_color(),
        sheen_color_factor: mat.get_sheen_color_factor(),
        sheen_roughness_factor: mat.get_sheen_roughness_factor(),
        unlit: mat.get_unlit(),
        alpha_mode,
        alpha_cutoff: mat.get_alpha_cutoff(),
        double_sided: mat.get_double_sided(),
        base_color_texture: slot_to_record(mat.try_get_base_color_texture()),
        metallic_roughness_texture: slot_to_record(mat.try_get_metallic_roughness_texture()),
        normal_texture: slot_to_record(mat.try_get_normal_texture()),
        occlusion_texture: slot_to_record(mat.try_get_occlusion_texture()),
        emissive_texture: slot_to_record(mat.try_get_emissive_texture()),
        specular_texture: slot_to_record(mat.try_get_specular_texture()),
        specular_color_texture: slot_to_record(mat.try_get_specular_color_texture()),
        clearcoat_texture: slot_to_record(mat.try_get_clearcoat_texture()),
        clearcoat_roughness_texture: slot_to_record(mat.try_get_clearcoat_roughness_texture()),
        clearcoat_normal_texture: slot_to_record(mat.try_get_clearcoat_normal_texture()),
        transmission_texture: slot_to_record(mat.try_get_transmission_texture()),
        sheen_color_texture: slot_to_record(mat.try_get_sheen_color_texture()),
        sheen_roughness_texture: slot_to_record(mat.try_get_sheen_roughness_texture()),
    }
}

/// Restores a `PrincipledMaterial3D` from its serialized `.euv3d` record.
///
/// # Arguments
///
/// - `&Euv3dMaterialRecord` - Serialized material record.
///
/// # Returns
///
/// - `PrincipledMaterial3D` - Restored Principled BSDF material.
#[must_use]
pub(crate) fn record_to_material(rec: &Euv3dMaterialRecord) -> PrincipledMaterial3D {
    let alpha_mode: AlphaMode3D = match rec.alpha_mode {
        1 => AlphaMode3D::Mask,
        2 => AlphaMode3D::Blend,
        _ => AlphaMode3D::Opaque,
    };
    let mut mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    mat.set_name(rec.name.clone());
    mat.set_base_color_factor(rec.base_color_factor);
    mat.set_metallic_factor(rec.metallic_factor);
    mat.set_roughness_factor(rec.roughness_factor);
    mat.set_normal_scale(rec.normal_scale);
    mat.set_occlusion_strength(rec.occlusion_strength);
    mat.set_emissive_factor(rec.emissive_factor);
    mat.set_emissive_strength(rec.emissive_strength);
    mat.set_ior(rec.ior);
    mat.set_specular_factor(rec.specular_factor);
    mat.set_specular_color_factor(rec.specular_color_factor);
    mat.set_clearcoat_factor(rec.clearcoat_factor);
    mat.set_clearcoat_roughness_factor(rec.clearcoat_roughness_factor);
    mat.set_transmission_factor(rec.transmission_factor);
    mat.set_thickness_factor(rec.thickness_factor);
    mat.set_attenuation_distance(rec.attenuation_distance);
    mat.set_attenuation_color(rec.attenuation_color);
    mat.set_sheen_color_factor(rec.sheen_color_factor);
    mat.set_sheen_roughness_factor(rec.sheen_roughness_factor);
    mat.set_unlit(rec.unlit);
    mat.set_alpha_mode(alpha_mode);
    mat.set_alpha_cutoff(rec.alpha_cutoff);
    mat.set_double_sided(rec.double_sided);
    mat.set_base_color_texture(record_to_slot(rec.base_color_texture));
    mat.set_metallic_roughness_texture(record_to_slot(rec.metallic_roughness_texture));
    mat.set_normal_texture(record_to_slot(rec.normal_texture));
    mat.set_occlusion_texture(record_to_slot(rec.occlusion_texture));
    mat.set_emissive_texture(record_to_slot(rec.emissive_texture));
    mat.set_specular_texture(record_to_slot(rec.specular_texture));
    mat.set_specular_color_texture(record_to_slot(rec.specular_color_texture));
    mat.set_clearcoat_texture(record_to_slot(rec.clearcoat_texture));
    mat.set_clearcoat_roughness_texture(record_to_slot(rec.clearcoat_roughness_texture));
    mat.set_clearcoat_normal_texture(record_to_slot(rec.clearcoat_normal_texture));
    mat.set_transmission_texture(record_to_slot(rec.transmission_texture));
    mat.set_sheen_color_texture(record_to_slot(rec.sheen_color_texture));
    mat.set_sheen_roughness_texture(record_to_slot(rec.sheen_roughness_texture));
    mat
}

/// Pushes an edge collapse candidate onto a binary min-heap keyed by ascending QEM `cost`.
///
/// # Arguments
///
/// - `&mut Vec<QemEdgeCandidate>` - Mutable binary min-heap buffer.
/// - `QemEdgeCandidate` - Candidate to insert.
pub(crate) fn qem_heap_push(heap: &mut Vec<QemEdgeCandidate>, candidate: QemEdgeCandidate) {
    let mut index: usize = heap.len();
    heap.push(candidate);
    while index > 0 {
        let parent: usize = (index - 1) >> 1;
        if heap[index].cost < heap[parent].cost {
            heap.swap(index, parent);
            index = parent;
        } else {
            break;
        }
    }
}

/// Pops the lowest-cost edge collapse candidate from a binary min-heap.
///
/// # Arguments
///
/// - `&mut Vec<QemEdgeCandidate>` - Mutable binary min-heap buffer.
///
/// # Returns
///
/// - `Option<QemEdgeCandidate>` - Minimum-cost candidate, or `None` when empty.
pub(crate) fn qem_heap_pop(heap: &mut Vec<QemEdgeCandidate>) -> Option<QemEdgeCandidate> {
    if heap.is_empty() {
        return None;
    }
    let last_idx: usize = heap.len() - 1;
    heap.swap(0, last_idx);
    let best: QemEdgeCandidate = heap.pop()?;
    let len: usize = heap.len();
    let mut index: usize = 0;
    loop {
        let left: usize = (index << 1) + 1;
        let right: usize = left + 1;
        let mut smallest: usize = index;
        if left < len && heap[left].cost < heap[smallest].cost {
            smallest = left;
        }
        if right < len && heap[right].cost < heap[smallest].cost {
            smallest = right;
        }
        if smallest != index {
            heap.swap(index, smallest);
            index = smallest;
        } else {
            break;
        }
    }
    Some(best)
}

/// Evaluates the optimal Garland-Heckbert contraction position and quadric cost for edge `(vert_a, vert_b)`.
///
/// # Arguments
///
/// - `usize` - First vertex index.
/// - `usize` - Second vertex index.
/// - `&[[f64; 3]]` - Current vertex position table.
/// - `&[QemMatrix]` - Per-vertex error quadric table.
/// - `&[u32]` - Per-vertex revision counters.
///
/// # Returns
///
/// - `QemEdgeCandidate` - Evaluated edge candidate ready for heap insertion.
#[must_use]
pub(crate) fn evaluate_qem_edge(
    vert_a: usize,
    vert_b: usize,
    positions: &[[f64; 3]],
    quadrics: &[QemMatrix],
    versions: &[u32],
) -> QemEdgeCandidate {
    let combined: QemMatrix = quadrics[vert_a].add(quadrics[vert_b]);
    let pos_a: [f64; 3] = positions[vert_a];
    let pos_b: [f64; 3] = positions[vert_b];
    let mid: [f64; 3] = [
        0.5 * (pos_a[0] + pos_b[0]),
        0.5 * (pos_a[1] + pos_b[1]),
        0.5 * (pos_a[2] + pos_b[2]),
    ];
    let edge_dx: f64 = pos_b[0] - pos_a[0];
    let edge_dy: f64 = pos_b[1] - pos_a[1];
    let edge_dz: f64 = pos_b[2] - pos_a[2];
    let edge_len_sq: f64 = edge_dx * edge_dx + edge_dy * edge_dy + edge_dz * edge_dz;
    let mut best_pos: [f64; 3] = mid;
    let mut best_cost: f64 = combined.evaluate(mid);
    let cost_a: f64 = combined.evaluate(pos_a);
    if cost_a < best_cost {
        best_cost = cost_a;
        best_pos = pos_a;
    }
    let cost_b: f64 = combined.evaluate(pos_b);
    if cost_b < best_cost {
        best_cost = cost_b;
        best_pos = pos_b;
    }
    if let Some(solved) = combined.solve_optimal() {
        let dmx: f64 = solved[0] - mid[0];
        let dmy: f64 = solved[1] - mid[1];
        let dmz: f64 = solved[2] - mid[2];
        let dist_sq: f64 = dmx * dmx + dmy * dmy + dmz * dmz;
        let max_radius_sq: f64 = (edge_len_sq * 4.0).max(1e-6);
        if dist_sq <= max_radius_sq {
            let solved_cost: f64 = combined.evaluate(solved);
            if solved_cost <= best_cost {
                best_cost = solved_cost;
                best_pos = solved;
            }
        }
    }
    let interp_t: f32 = if edge_len_sq > EUV3D_QEM_EPSILON {
        let proj: f64 = ((best_pos[0] - pos_a[0]) * edge_dx
            + (best_pos[1] - pos_a[1]) * edge_dy
            + (best_pos[2] - pos_a[2]) * edge_dz)
            / edge_len_sq;
        (proj as f32).clamp(0.0, 1.0)
    } else {
        0.5
    };
    QemEdgeCandidate {
        cost: best_cost.max(0.0),
        vert_a,
        vert_b,
        ver_a: versions[vert_a],
        ver_b: versions[vert_b],
        target_pos: best_pos,
        interp_t,
    }
}

/// Computes an unnormalized triangle cross-product normal from three 64-bit positions.
///
/// # Arguments
///
/// - `[f64; 3]` - Triangle vertex A.
/// - `[f64; 3]` - Triangle vertex B.
/// - `[f64; 3]` - Triangle vertex C.
///
/// # Returns
///
/// - `[f64; 3]` - Unnormalized face normal `(B - A) x (C - A)`.
#[must_use]
pub(crate) fn triangle_cross_f64(pa: [f64; 3], pb: [f64; 3], pc: [f64; 3]) -> [f64; 3] {
    let e1x: f64 = pb[0] - pa[0];
    let e1y: f64 = pb[1] - pa[1];
    let e1z: f64 = pb[2] - pa[2];
    let e2x: f64 = pc[0] - pa[0];
    let e2y: f64 = pc[1] - pa[1];
    let e2z: f64 = pc[2] - pa[2];
    [
        e1y * e2z - e1z * e2y,
        e1z * e2x - e1x * e2z,
        e1x * e2y - e1y * e2x,
    ]
}

/// Tests whether collapsing `vert_b` into `vert_a` at `target_pos` would flip or degenerate any surviving neighbor face.
///
/// # Arguments
///
/// - `usize` - Surviving vertex index `vert_a`.
/// - `usize` - Removed vertex index `vert_b`.
/// - `[f64; 3]` - Proposed contracted position.
/// - `&[[f64; 3]]` - Current vertex positions.
/// - `&[[usize; 3]]` - Triangle vertex index table.
/// - `&[bool]` - Triangle alive flags.
/// - `&[Vec<usize>]` - Per-vertex incident triangle index lists.
///
/// # Returns
///
/// - `bool` - `true` when all surviving incident triangles preserve orientation without folding.
#[must_use]
pub(crate) fn collapse_preserves_normals(
    vert_a: usize,
    vert_b: usize,
    target_pos: [f64; 3],
    positions: &[[f64; 3]],
    tris: &[[usize; 3]],
    tri_alive: &[bool],
    vert_tris: &[Vec<usize>],
) -> bool {
    for &owner in &[vert_a, vert_b] {
        for &tri_idx in &vert_tris[owner] {
            if !tri_alive[tri_idx] {
                continue;
            }
            let tri: [usize; 3] = tris[tri_idx];
            let has_a: bool = tri[0] == vert_a || tri[1] == vert_a || tri[2] == vert_a;
            let has_b: bool = tri[0] == vert_b || tri[1] == vert_b || tri[2] == vert_b;
            if has_a && has_b {
                continue;
            }
            let old_cross: [f64; 3] =
                triangle_cross_f64(positions[tri[0]], positions[tri[1]], positions[tri[2]]);
            let old_len_sq: f64 = old_cross[0] * old_cross[0]
                + old_cross[1] * old_cross[1]
                + old_cross[2] * old_cross[2];
            if old_len_sq <= EUV3D_QEM_EPSILON {
                continue;
            }
            let p0: [f64; 3] = if tri[0] == vert_a || tri[0] == vert_b {
                target_pos
            } else {
                positions[tri[0]]
            };
            let p1: [f64; 3] = if tri[1] == vert_a || tri[1] == vert_b {
                target_pos
            } else {
                positions[tri[1]]
            };
            let p2: [f64; 3] = if tri[2] == vert_a || tri[2] == vert_b {
                target_pos
            } else {
                positions[tri[2]]
            };
            let new_cross: [f64; 3] = triangle_cross_f64(p0, p1, p2);
            let new_len_sq: f64 = new_cross[0] * new_cross[0]
                + new_cross[1] * new_cross[1]
                + new_cross[2] * new_cross[2];
            if new_len_sq <= EUV3D_QEM_EPSILON {
                return false;
            }
            let dot_val: f64 = (old_cross[0] * new_cross[0]
                + old_cross[1] * new_cross[1]
                + old_cross[2] * new_cross[2])
                / (old_len_sq.sqrt() * new_len_sq.sqrt());
            if (dot_val as f32) < EUV3D_NORMAL_FLIP_MIN_DOT {
                return false;
            }
        }
    }
    true
}

/// Linearly blends two `Vertex3D` attribute records at factor `interp_t` with `new_pos`.
///
/// # Arguments
///
/// - `&Vertex3D` - First source vertex (`interp_t = 0.0`).
/// - `&Vertex3D` - Second source vertex (`interp_t = 1.0`).
/// - `[f64; 3]` - Contracted 3D position.
/// - `f32` - Normalized blend weight in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `Vertex3D` - Interpolated vertex with unit normal and orthonormal tangent.
#[must_use]
pub(crate) fn blend_qem_vertex(
    va: &Vertex3D,
    vb: &Vertex3D,
    new_pos: [f64; 3],
    interp_t: f32,
) -> Vertex3D {
    let inv_t: f32 = 1.0 - interp_t;
    let pos: Vec3 = Vec3::new(new_pos[0] as f32, new_pos[1] as f32, new_pos[2] as f32);
    let norm_raw: Vec3 = va
        .get_normal()
        .scale(inv_t)
        .add(vb.get_normal().scale(interp_t));
    let norm: Vec3 = if norm_raw.length_sq() > 1e-10 {
        norm_raw.normalize()
    } else {
        va.get_normal()
    };
    let ta: [f32; 4] = va.get_tangent();
    let tb: [f32; 4] = vb.get_tangent();
    let tan_vec: Vec3 = Vec3::new(
        ta[0] * inv_t + tb[0] * interp_t,
        ta[1] * inv_t + tb[1] * interp_t,
        ta[2] * inv_t + tb[2] * interp_t,
    );
    let tan_unit: Vec3 = if tan_vec.length_sq() > 1e-10 {
        tan_vec.normalize()
    } else {
        Vec3::new(ta[0], ta[1], ta[2])
    };
    let tangent: [f32; 4] = [tan_unit.get_x(), tan_unit.get_y(), tan_unit.get_z(), ta[3]];
    let uv0_a: [f32; 2] = va.get_uv0();
    let uv0_b: [f32; 2] = vb.get_uv0();
    let uv0: [f32; 2] = [
        uv0_a[0] * inv_t + uv0_b[0] * interp_t,
        uv0_a[1] * inv_t + uv0_b[1] * interp_t,
    ];
    let uv1_a: [f32; 2] = va.get_uv1();
    let uv1_b: [f32; 2] = vb.get_uv1();
    let uv1: [f32; 2] = [
        uv1_a[0] * inv_t + uv1_b[0] * interp_t,
        uv1_a[1] * inv_t + uv1_b[1] * interp_t,
    ];
    let col_a: [u8; 4] = va.get_color0();
    let col_b: [u8; 4] = vb.get_color0();
    let mut color0: [u8; 4] = [255; 4];
    for ch in 0..4usize {
        let blended: f32 = f32::from(col_a[ch]) * inv_t + f32::from(col_b[ch]) * interp_t;
        color0[ch] = blended.round().clamp(0.0, 255.0) as u8;
    }
    let flags: u32 = va.get_flags() | vb.get_flags();
    Vertex3D::from_full(pos, norm, tangent, uv0, uv1, color0, flags)
}

/// Clusters mesh triangles into spatially coherent, vertex-cache-friendly Nanite-style meshlets with tight bounds and normal cones.
///
/// # Arguments
///
/// - `&[Vertex3D]` - Mesh vertex buffer.
/// - `&[[u32; 3]]` - Mesh triangle index buffer.
///
/// # Returns
///
/// - `(Vec<[u32; 3]>, Vec<Meshlet3D>)` - Reordered contiguous triangle indices and spatial meshlet descriptors.
#[must_use]
pub(crate) fn build_spatial_meshlets(
    vertices: &[Vertex3D],
    indices: &[[u32; 3]],
) -> (Vec<[u32; 3]>, Vec<Meshlet3D>) {
    let tri_count: usize = indices.len();
    if tri_count == 0 || vertices.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let vert_count: usize = vertices.len();
    let mut centroids: Vec<Vec3> = Vec::with_capacity(tri_count);
    let mut face_normals: Vec<Vec3> = Vec::with_capacity(tri_count);
    let mut vert_to_tris: Vec<Vec<usize>> = vec![Vec::new(); vert_count];
    for (tri_idx, tri) in indices.iter().enumerate() {
        let i0: usize = (tri[0] as usize).min(vert_count - 1);
        let i1: usize = (tri[1] as usize).min(vert_count - 1);
        let i2: usize = (tri[2] as usize).min(vert_count - 1);
        let p0: Vec3 = vertices[i0].get_position();
        let p1: Vec3 = vertices[i1].get_position();
        let p2: Vec3 = vertices[i2].get_position();
        centroids.push(p0.add(p1).add(p2).scale(1.0 / 3.0));
        let raw_n: Vec3 = p1.sub(p0).cross(p2.sub(p0));
        let unit_n: Vec3 = if raw_n.length_sq() > 1e-12 {
            raw_n.normalize()
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        face_normals.push(unit_n);
        vert_to_tris[i0].push(tri_idx);
        vert_to_tris[i1].push(tri_idx);
        vert_to_tris[i2].push(tri_idx);
    }
    let mut seed_order: Vec<usize> = (0..tri_count).collect();
    seed_order.sort_by(|a: &usize, b: &usize| {
        let ca: Vec3 = centroids[*a];
        let cb: Vec3 = centroids[*b];
        ca.get_x()
            .total_cmp(&cb.get_x())
            .then_with(|| ca.get_y().total_cmp(&cb.get_y()))
            .then_with(|| ca.get_z().total_cmp(&cb.get_z()))
    });
    let mut visited: Vec<bool> = vec![false; tri_count];
    let mut visited_count: usize = 0;
    let mut seed_cursor: usize = 0;
    let mut reordered: Vec<[u32; 3]> = Vec::with_capacity(tri_count);
    let mut meshlets: Vec<Meshlet3D> =
        Vec::with_capacity(tri_count.div_ceil(EUV3D_MESHLET_MAX_TRIS));
    let mut cluster_tris: Vec<usize> = Vec::with_capacity(EUV3D_MESHLET_MAX_TRIS);
    let mut cluster_verts: HashSet<u32> = HashSet::with_capacity(EUV3D_MESHLET_MAX_VERTS);
    let mut frontier: Vec<usize> = Vec::new();
    let mut in_frontier: Vec<u32> = vec![0u32; tri_count];
    let mut frontier_stamp: u32 = 1;
    while visited_count < tri_count {
        while seed_cursor < tri_count && visited[seed_order[seed_cursor]] {
            seed_cursor += 1;
        }
        if seed_cursor >= tri_count {
            break;
        }
        let seed_tri: usize = seed_order[seed_cursor];
        cluster_tris.clear();
        cluster_verts.clear();
        frontier.clear();
        frontier_stamp = frontier_stamp.wrapping_add(1);
        if frontier_stamp == 0 {
            in_frontier.fill(0);
            frontier_stamp = 1;
        }
        let mut centroid_sum: Vec3 = Vec3::zero();
        let mut current_tri: usize = seed_tri;
        loop {
            visited[current_tri] = true;
            visited_count += 1;
            cluster_tris.push(current_tri);
            centroid_sum = centroid_sum.add(centroids[current_tri]);
            let tri_verts: [u32; 3] = indices[current_tri];
            for &v_raw in &tri_verts {
                let _: bool = cluster_verts.insert(v_raw);
                let v_idx: usize = (v_raw as usize).min(vert_count - 1);
                for &nbr_tri in &vert_to_tris[v_idx] {
                    if !visited[nbr_tri] && in_frontier[nbr_tri] != frontier_stamp {
                        in_frontier[nbr_tri] = frontier_stamp;
                        frontier.push(nbr_tri);
                    }
                }
            }
            if cluster_tris.len() >= EUV3D_MESHLET_MAX_TRIS
                || cluster_verts.len() >= EUV3D_MESHLET_MAX_VERTS
            {
                break;
            }
            let cluster_center: Vec3 = centroid_sum.scale(1.0 / (cluster_tris.len() as f32));
            let mut best_pos: Option<usize> = None;
            let mut best_score: f32 = f32::NEG_INFINITY;
            let mut f_idx: usize = 0;
            while f_idx < frontier.len() {
                let cand_tri: usize = frontier[f_idx];
                if visited[cand_tri] {
                    let _: usize = frontier.swap_remove(f_idx);
                    continue;
                }
                let cand_verts: [u32; 3] = indices[cand_tri];
                let mut new_verts: usize = 0;
                let mut shared_verts: usize = 0;
                for &v_raw in &cand_verts {
                    if cluster_verts.contains(&v_raw) {
                        shared_verts += 1;
                    } else {
                        new_verts += 1;
                    }
                }
                if cluster_verts.len() + new_verts <= EUV3D_MESHLET_MAX_VERTS {
                    let dist: f32 = centroids[cand_tri].sub(cluster_center).length();
                    let score: f32 = (shared_verts as f32) * 4.0 - dist;
                    if score > best_score {
                        best_score = score;
                        best_pos = Some(f_idx);
                    }
                }
                f_idx += 1;
            }
            if let Some(chosen_pos) = best_pos {
                current_tri = frontier.swap_remove(chosen_pos);
            } else {
                break;
            }
        }
        let first_tri: u32 = reordered.len() as u32;
        let mut bmin: Vec3 = Vec3::splat(f32::INFINITY);
        let mut bmax: Vec3 = Vec3::splat(f32::NEG_INFINITY);
        let mut normal_sum: Vec3 = Vec3::zero();
        for &tri_idx in &cluster_tris {
            let tri: [u32; 3] = indices[tri_idx];
            reordered.push(tri);
            normal_sum = normal_sum.add(face_normals[tri_idx]);
            for &v_raw in &tri {
                let p: Vec3 = vertices[(v_raw as usize).min(vert_count - 1)].get_position();
                bmin = bmin.min(p);
                bmax = bmax.max(p);
            }
        }
        let cone_axis: Vec3 = if normal_sum.length_sq() > 1e-10 {
            normal_sum.normalize()
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let mut min_dot: f32 = 1.0;
        for &tri_idx in &cluster_tris {
            let d: f32 = face_normals[tri_idx].dot(cone_axis);
            if d < min_dot {
                min_dot = d;
            }
        }
        let bounds: AxisAlignedBox3D = AxisAlignedBox3D::new(bmin, bmax);
        let half_diag: f32 = bmax.sub(bmin).length() * 0.5;
        let screen_error: f32 = (half_diag * 0.015).max(0.001);
        meshlets.push(Meshlet3D::new(
            first_tri,
            cluster_tris.len() as u32,
            bounds,
            cone_axis,
            min_dot.clamp(-1.0, 1.0),
            screen_error,
        ));
    }
    (reordered, meshlets)
}

/// Simplifies a `Mesh3D` to approximately `target_triangles` using true Garland-Heckbert Quadric Error Metrics (QEM) with boundary preservation and normal-flip rejection.
///
/// # Arguments
///
/// - `&Mesh3D` - Source high-detail mesh.
/// - `usize` - Desired maximum triangle count (`>= 4`).
///
/// # Returns
///
/// - `Mesh3D` - Simplified watertight mesh with compacted vertices, updated bounds, and spatial meshlets.
#[must_use]
pub(crate) fn simplify_mesh_qem(mesh: &Mesh3D, target_triangles: usize) -> Mesh3D {
    let orig_verts: &[Vertex3D] = mesh.get_vertices();
    let orig_indices: &[[u32; 3]] = mesh.get_indices();
    let goal_tris: usize = target_triangles.max(4);
    if orig_indices.len() <= goal_tris || orig_verts.len() < 4 {
        let mut cloned: Mesh3D = mesh.clone();
        let (reordered, meshlets): (Vec<[u32; 3]>, Vec<Meshlet3D>) =
            build_spatial_meshlets(cloned.get_vertices(), cloned.get_indices());
        cloned.set_indices(reordered);
        cloned.set_meshlets(meshlets);
        return cloned;
    }
    let vert_count: usize = orig_verts.len();
    let tri_count: usize = orig_indices.len();
    let mut positions: Vec<[f64; 3]> = orig_verts
        .iter()
        .map(|v: &Vertex3D| {
            let p: Vec3 = v.get_position();
            [
                f64::from(p.get_x()),
                f64::from(p.get_y()),
                f64::from(p.get_z()),
            ]
        })
        .collect();
    let mut work_verts: Vec<Vertex3D> = orig_verts.to_vec();
    let mut work_skins: Vec<MeshSkinInfluence3D> = mesh.get_skin_influences().clone();
    let has_skins: bool = work_skins.len() == vert_count;
    let mut tris: Vec<[usize; 3]> = orig_indices
        .iter()
        .map(|t: &[u32; 3]| [t[0] as usize, t[1] as usize, t[2] as usize])
        .collect();
    let mut tri_alive: Vec<bool> = vec![true; tri_count];
    let mut vert_alive: Vec<bool> = vec![true; vert_count];
    let mut versions: Vec<u32> = vec![0u32; vert_count];
    let mut quadrics: Vec<QemMatrix> = vec![QemMatrix::default(); vert_count];
    let mut vert_tris: Vec<Vec<usize>> = vec![Vec::new(); vert_count];
    let mut edge_counts: HashMap<(usize, usize), (u32, usize)> =
        HashMap::with_capacity(tri_count * 2);
    let mut live_tri_count: usize = 0;
    for (tri_idx, &tri) in tris.iter().enumerate() {
        if tri[0] >= vert_count
            || tri[1] >= vert_count
            || tri[2] >= vert_count
            || tri[0] == tri[1]
            || tri[1] == tri[2]
            || tri[2] == tri[0]
        {
            tri_alive[tri_idx] = false;
            continue;
        }
        live_tri_count += 1;
        for &v_idx in &tri {
            vert_tris[v_idx].push(tri_idx);
        }
        let cross: [f64; 3] =
            triangle_cross_f64(positions[tri[0]], positions[tri[1]], positions[tri[2]]);
        let len: f64 = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
        if len > EUV3D_QEM_EPSILON {
            let nx: f64 = cross[0] / len;
            let ny: f64 = cross[1] / len;
            let nz: f64 = cross[2] / len;
            let p0: [f64; 3] = positions[tri[0]];
            let d: f64 = -(nx * p0[0] + ny * p0[1] + nz * p0[2]);
            let plane_q: QemMatrix = QemMatrix::from_plane(nx, ny, nz, d);
            quadrics[tri[0]] = quadrics[tri[0]].add(plane_q);
            quadrics[tri[1]] = quadrics[tri[1]].add(plane_q);
            quadrics[tri[2]] = quadrics[tri[2]].add(plane_q);
        }
        let edges: [(usize, usize); 3] = [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])];
        for (ea, eb) in edges {
            let key: (usize, usize) = if ea < eb { (ea, eb) } else { (eb, ea) };
            let entry: &mut (u32, usize) = edge_counts.entry(key).or_insert((0, tri_idx));
            entry.0 += 1;
        }
    }
    for (&(ea, eb), &(use_count, tri_idx)) in &edge_counts {
        if use_count == 1 {
            let tri: [usize; 3] = tris[tri_idx];
            let face_n: [f64; 3] =
                triangle_cross_f64(positions[tri[0]], positions[tri[1]], positions[tri[2]]);
            let edge_v: [f64; 3] = [
                positions[eb][0] - positions[ea][0],
                positions[eb][1] - positions[ea][1],
                positions[eb][2] - positions[ea][2],
            ];
            let bn: [f64; 3] = [
                edge_v[1] * face_n[2] - edge_v[2] * face_n[1],
                edge_v[2] * face_n[0] - edge_v[0] * face_n[2],
                edge_v[0] * face_n[1] - edge_v[1] * face_n[0],
            ];
            let blen: f64 = (bn[0] * bn[0] + bn[1] * bn[1] + bn[2] * bn[2]).sqrt();
            if blen > EUV3D_QEM_EPSILON {
                let nx: f64 = bn[0] / blen;
                let ny: f64 = bn[1] / blen;
                let nz: f64 = bn[2] / blen;
                let d: f64 =
                    -(nx * positions[ea][0] + ny * positions[ea][1] + nz * positions[ea][2]);
                let bq: QemMatrix =
                    QemMatrix::from_plane(nx, ny, nz, d).scale(EUV3D_BOUNDARY_WEIGHT);
                quadrics[ea] = quadrics[ea].add(bq);
                quadrics[eb] = quadrics[eb].add(bq);
            }
        }
    }
    let mut heap: Vec<QemEdgeCandidate> = Vec::with_capacity(edge_counts.len());
    for &(ea, eb) in edge_counts.keys() {
        let cand: QemEdgeCandidate = evaluate_qem_edge(ea, eb, &positions, &quadrics, &versions);
        qem_heap_push(&mut heap, cand);
    }
    let mut neighbor_scratch: Vec<usize> = Vec::with_capacity(32);
    while live_tri_count > goal_tris {
        let Some(cand) = qem_heap_pop(&mut heap) else {
            break;
        };
        let va: usize = cand.vert_a;
        let vb: usize = cand.vert_b;
        if va == vb
            || !vert_alive[va]
            || !vert_alive[vb]
            || versions[va] != cand.ver_a
            || versions[vb] != cand.ver_b
        {
            continue;
        }
        if !collapse_preserves_normals(
            va,
            vb,
            cand.target_pos,
            &positions,
            &tris,
            &tri_alive,
            &vert_tris,
        ) {
            continue;
        }
        positions[va] = cand.target_pos;
        work_verts[va] = blend_qem_vertex(
            &work_verts[va],
            &work_verts[vb],
            cand.target_pos,
            cand.interp_t,
        );
        if has_skins && cand.interp_t > 0.5 {
            work_skins[va] = work_skins[vb];
        }
        quadrics[va] = quadrics[va].add(quadrics[vb]);
        vert_alive[vb] = false;
        versions[va] = versions[va].wrapping_add(1);
        let moved_tris: Vec<usize> = take(&mut vert_tris[vb]);
        for tri_idx in moved_tris {
            if !tri_alive[tri_idx] {
                continue;
            }
            let tri: &mut [usize; 3] = &mut tris[tri_idx];
            for slot in tri.iter_mut() {
                if *slot == vb {
                    *slot = va;
                }
            }
            if tri[0] == tri[1] || tri[1] == tri[2] || tri[2] == tri[0] {
                tri_alive[tri_idx] = false;
                live_tri_count = live_tri_count.saturating_sub(1);
            } else {
                vert_tris[va].push(tri_idx);
            }
        }
        vert_tris[va].retain(|ti: &usize| tri_alive[*ti]);
        neighbor_scratch.clear();
        for &tri_idx in &vert_tris[va] {
            let tri: [usize; 3] = tris[tri_idx];
            for &v_nbr in &tri {
                if v_nbr != va && vert_alive[v_nbr] && !neighbor_scratch.contains(&v_nbr) {
                    neighbor_scratch.push(v_nbr);
                }
            }
        }
        for &v_nbr in &neighbor_scratch {
            let (e0, e1): (usize, usize) = if va < v_nbr { (va, v_nbr) } else { (v_nbr, va) };
            let next_cand: QemEdgeCandidate =
                evaluate_qem_edge(e0, e1, &positions, &quadrics, &versions);
            qem_heap_push(&mut heap, next_cand);
        }
    }
    let mut remap: Vec<u32> = vec![u32::MAX; vert_count];
    let mut out_verts: Vec<Vertex3D> = Vec::with_capacity(vert_count);
    let mut out_skins: Vec<MeshSkinInfluence3D> = if has_skins {
        Vec::with_capacity(vert_count)
    } else {
        Vec::new()
    };
    let mut out_indices: Vec<[u32; 3]> = Vec::with_capacity(live_tri_count);
    for (tri_idx, &tri) in tris.iter().enumerate() {
        if !tri_alive[tri_idx] {
            continue;
        }
        let mut mapped: [u32; 3] = [0u32; 3];
        for lane in 0..3usize {
            let orig_v: usize = tri[lane];
            if remap[orig_v] == u32::MAX {
                let new_id: u32 = out_verts.len() as u32;
                remap[orig_v] = new_id;
                out_verts.push(work_verts[orig_v]);
                if has_skins {
                    out_skins.push(work_skins[orig_v]);
                }
            }
            mapped[lane] = remap[orig_v];
        }
        out_indices.push(mapped);
    }
    if out_indices.is_empty() {
        return mesh.clone();
    }
    let (reordered_indices, meshlets): (Vec<[u32; 3]>, Vec<Meshlet3D>) =
        build_spatial_meshlets(&out_verts, &out_indices);
    let mut simplified: Mesh3D = Mesh3D::from_parts(
        mesh.get_name().clone(),
        out_verts,
        reordered_indices,
        mesh.get_material(),
    );
    simplified.set_meshlets(meshlets);
    simplified.set_is_closed(mesh.get_is_closed());
    simplified.set_material_index(mesh.try_get_material_index());
    if has_skins {
        simplified.set_skin_influences(out_skins);
    }
    simplified
}

/// Builds a progressive Garland-Heckbert QEM Level-of-Detail chain (`LOD0..LOD3`) with spatial meshlets on every level.
///
/// # Arguments
///
/// - `&Mesh3D` - Base full-resolution `LOD0` mesh.
/// - `usize` - Maximum number of LOD levels to generate (`1..=4`).
///
/// # Returns
///
/// - `MeshLodChain` - Ordered chain from `LOD0` (highest detail) through progressively simplified LODs.
#[must_use]
pub(crate) fn build_qem_lod_chain(mesh: &Mesh3D, max_levels: usize) -> MeshLodChain {
    let clamped_levels: usize = max_levels.clamp(1, EUV3D_DEFAULT_LOD_LEVELS);
    let mut lod0: Mesh3D = mesh.clone();
    let (reordered0, meshlets0): (Vec<[u32; 3]>, Vec<Meshlet3D>) =
        build_spatial_meshlets(lod0.get_vertices(), lod0.get_indices());
    if lod0.get_tri_materials().is_empty() {
        lod0.set_indices(reordered0);
        lod0.set_meshlets(meshlets0);
    } else if lod0.get_meshlets().is_empty() {
        lod0.set_meshlets(meshlets0);
    }
    let base_tris: usize = lod0.get_indices().len();
    let mut levels: Vec<Mesh3D> = Vec::with_capacity(clamped_levels);
    levels.push(lod0);
    let mut prev_tris: usize = base_tris;
    for &ratio in EUV3D_LOD_RATIOS.iter().skip(1).take(clamped_levels - 1) {
        let target: usize = ((base_tris as f32) * ratio).round().max(4.0) as usize;
        if target >= prev_tris {
            continue;
        }
        let next_lod: Mesh3D = simplify_mesh_qem(&levels[levels.len() - 1], target);
        let next_tris: usize = next_lod.get_indices().len();
        if next_tris < prev_tris && next_tris >= 4 {
            prev_tris = next_tris;
            levels.push(next_lod);
        }
    }
    MeshLodChain { levels }
}

/// Builds a local-space SIMD BVH4 acceleration structure directly from `mesh` triangles for `.euv3d` baking.
///
/// # Arguments
///
/// - `&Mesh3D` - Source mesh in local space.
///
/// # Returns
///
/// - `Bvh3D` - Constructed local-space BVH4 tree.
#[must_use]
pub(crate) fn build_local_mesh_bvh(mesh: &Mesh3D) -> Bvh3D {
    let verts: &[Vertex3D] = mesh.get_vertices();
    let indices: &[[u32; 3]] = mesh.get_indices();
    let mat: PbrMaterial = mesh.get_material();
    let sub_mats: &[PbrMaterial] = mesh.get_sub_materials();
    let tri_mats: &[u16] = mesh.get_tri_materials();
    let mut bvh_tris: Vec<BvhTriangle> = Vec::with_capacity(indices.len());
    for (tri_idx, tri) in indices.iter().enumerate() {
        let i0: usize = tri[0] as usize;
        let i1: usize = tri[1] as usize;
        let i2: usize = tri[2] as usize;
        if i0 >= verts.len() || i1 >= verts.len() || i2 >= verts.len() {
            continue;
        }
        let slot: u16 = tri_mats.get(tri_idx).copied().unwrap_or(0);
        let tri_mat: PbrMaterial = if slot > 0 {
            sub_mats.get((slot - 1) as usize).copied().unwrap_or(mat)
        } else {
            mat
        };
        let p0: Vec3 = verts[i0].get_position();
        let p1: Vec3 = verts[i1].get_position();
        let p2: Vec3 = verts[i2].get_position();
        if p1.sub(p0).cross(p2.sub(p0)).length_sq() > 1e-12 {
            bvh_tris.push(BvhTriangle::from_points_with_slot(
                p0, p1, p2, tri_mat, slot,
            ));
        }
    }
    Bvh3D::build(bvh_tris)
}

/// Converts a 32-bit IEEE-754 float to a 16-bit IEEE-754 half-precision (`f16`) bit pattern.
///
/// # Arguments
///
/// - `f32` - Source 32-bit floating-point scalar.
///
/// # Returns
///
/// - `u16` - Encoded IEEE-754 binary16 bit representation.
#[must_use]
pub(crate) fn f32_to_f16(val: f32) -> u16 {
    let bits: u32 = val.to_bits();
    let sign: u16 = ((bits >> 16) & 0x8000) as u16;
    let exp: i32 = ((bits >> 23) & 0xff) as i32;
    let mant: u32 = bits & 0x007f_ffff;
    if exp == 255 {
        if mant == 0 {
            return sign | 0x7c00;
        }
        let nan_bits: u16 = sign | 0x7e00;
        return nan_bits | ((mant >> 13) as u16);
    }
    let unbiased: i32 = exp - 127 + 15;
    if unbiased >= 31 {
        return sign | 0x7c00;
    }
    if unbiased <= 0 {
        if unbiased < -10 {
            return sign;
        }
        let full_mant: u32 = mant | 0x0080_0000;
        let shift: u32 = (14 - unbiased) as u32;
        let half_mant: u32 = (full_mant + (1u32 << (shift - 1))) >> shift;
        return sign | (half_mant as u16);
    }
    let rounded: u32 = mant + 0x0000_1000;
    if (rounded & 0x0080_0000) != 0 {
        let next_exp: i32 = unbiased + 1;
        if next_exp >= 31 {
            return sign | 0x7c00;
        }
        return sign | ((next_exp as u16) << 10);
    }
    sign | ((unbiased as u16) << 10) | ((rounded >> 13) as u16)
}

/// Converts a 16-bit IEEE-754 half-precision (`f16`) bit pattern back to `f32`.
///
/// # Arguments
///
/// - `u16` - IEEE-754 binary16 bit pattern.
///
/// # Returns
///
/// - `f32` - Restored 32-bit floating-point scalar.
#[must_use]
pub(crate) fn f16_to_f32(bits: u16) -> f32 {
    let sign: u32 = u32::from(bits & 0x8000) << 16;
    let exp: u32 = u32::from((bits >> 10) & 0x1f);
    let mant: u32 = u32::from(bits & 0x03ff);
    if exp == 0 {
        if mant == 0 {
            return f32::from_bits(sign);
        }
        let mut m: u32 = mant;
        let mut e: i32 = -14;
        while (m & 0x0400) == 0 {
            m <<= 1;
            e -= 1;
        }
        m &= 0x03ff;
        let f_exp: u32 = ((e + 127) as u32) << 23;
        let combined: u32 = sign | f_exp;
        return f32::from_bits(combined | (m << 13));
    }
    if exp == 31 {
        let f_mant: u32 = if mant == 0 {
            0
        } else {
            (mant << 13) | 0x0040_0000
        };
        let inf_bits: u32 = sign | 0x7f80_0000;
        return f32::from_bits(inf_bits | f_mant);
    }
    let f_exp: u32 = (exp + 112) << 23;
    let combined: u32 = sign | f_exp;
    f32::from_bits(combined | (mant << 13))
}

/// Encodes a unit 3D direction vector using 16-bit signed octahedral mapping (`< 0.01 deg` angular error).
///
/// # Arguments
///
/// - `Vec3` - Unit direction vector (normalized defensively).
///
/// # Returns
///
/// - `[i16; 2]` - Signed 16-bit octahedral coordinates in `-32767..=32767`.
#[must_use]
pub(crate) fn encode_octahedral_i16(vec_val: Vec3) -> [i16; 2] {
    let vx: f64 = f64::from(vec_val.get_x());
    let vy: f64 = f64::from(vec_val.get_y());
    let vz: f64 = f64::from(vec_val.get_z());
    let len: f64 = (vx * vx + vy * vy + vz * vz).sqrt().max(1e-12);
    let nx: f64 = vx / len;
    let ny: f64 = vy / len;
    let nz: f64 = vz / len;
    let l1: f64 = (nx.abs() + ny.abs() + nz.abs()).max(1e-12);
    let mut ox: f64 = nx / l1;
    let mut oy: f64 = ny / l1;
    if nz < 0.0 {
        let old_x: f64 = ox;
        let old_y: f64 = oy;
        let sx: f64 = if old_x >= 0.0 { 1.0 } else { -1.0 };
        let sy: f64 = if old_y >= 0.0 { 1.0 } else { -1.0 };
        ox = (1.0 - old_y.abs()) * sx;
        oy = (1.0 - old_x.abs()) * sy;
    }
    let qx: i16 = (ox.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
    let qy: i16 = (oy.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
    [qx, qy]
}

/// Decodes a 16-bit signed octahedral pair back into a unit `Vec3`.
///
/// # Arguments
///
/// - `[i16; 2]` - Signed 16-bit octahedral coordinates.
///
/// # Returns
///
/// - `Vec3` - Reconstructed unit 3D vector.
#[must_use]
pub(crate) fn decode_octahedral_i16(oct: [i16; 2]) -> Vec3 {
    let ox: f64 = (f64::from(oct[0]) / 32_767.0).clamp(-1.0, 1.0);
    let oy: f64 = (f64::from(oct[1]) / 32_767.0).clamp(-1.0, 1.0);
    let nz: f64 = 1.0 - ox.abs() - oy.abs();
    let t: f64 = (-nz).max(0.0);
    let nx: f64 = ox + if ox >= 0.0 { -t } else { t };
    let ny: f64 = oy + if oy >= 0.0 { -t } else { t };
    let len: f64 = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-12);
    Vec3::new((nx / len) as f32, (ny / len) as f32, (nz / len) as f32)
}

/// Quantizes a 64-byte `Vertex3D` into an exact 24-byte `QuantizedVertex3D` normalized against `[bounds_min, bounds_max]`.
///
/// # Arguments
///
/// - `&Vertex3D` - Full-precision source vertex.
/// - `Vec3` - Owning mesh LOD bounding box minimum corner.
/// - `Vec3` - Owning mesh LOD bounding box maximum corner.
///
/// # Returns
///
/// - `QuantizedVertex3D` - Exact 24-byte quantized vertex (`< 1e-4 * extent` position error, `< 0.01 deg` normal error).
#[must_use]
pub(crate) fn quantize_euv3d_vertex(
    vertex: &Vertex3D,
    bounds_min: Vec3,
    bounds_max: Vec3,
) -> QuantizedVertex3D {
    let pos: Vec3 = vertex.get_position();
    let ext_x: f32 = (bounds_max.get_x() - bounds_min.get_x()).max(1e-6);
    let ext_y: f32 = (bounds_max.get_y() - bounds_min.get_y()).max(1e-6);
    let ext_z: f32 = (bounds_max.get_z() - bounds_min.get_z()).max(1e-6);
    let qx: u16 =
        (((pos.get_x() - bounds_min.get_x()) / ext_x).clamp(0.0, 1.0) * 65_535.0).round() as u16;
    let qy: u16 =
        (((pos.get_y() - bounds_min.get_y()) / ext_y).clamp(0.0, 1.0) * 65_535.0).round() as u16;
    let qz: u16 =
        (((pos.get_z() - bounds_min.get_z()) / ext_z).clamp(0.0, 1.0) * 65_535.0).round() as u16;
    let normal_oct: [i16; 2] = encode_octahedral_i16(vertex.get_normal());
    let tan: [f32; 4] = vertex.get_tangent();
    let tangent_oct_sign: [i16; 2] = encode_octahedral_i16(Vec3::new(tan[0], tan[1], tan[2]));
    let mut pad_flags: u16 = (vertex.get_flags() & 0x00ff) as u16;
    if tan[3] < 0.0 {
        pad_flags |= QUANTIZED_FLAG_TANGENT_NEG_W;
    }
    let uv0: [f32; 2] = vertex.get_uv0();
    let uv0_f16: [u16; 2] = [f32_to_f16(uv0[0]), f32_to_f16(uv0[1])];
    QuantizedVertex3D::new(
        [qx, qy, qz],
        pad_flags,
        normal_oct,
        tangent_oct_sign,
        uv0_f16,
        vertex.get_color0(),
    )
}

/// Dequantizes a 24-byte `QuantizedVertex3D` back into a 64-byte `Vertex3D` using `[bounds_min, bounds_max]`.
///
/// # Arguments
///
/// - `&QuantizedVertex3D` - Quantized 24-byte vertex.
/// - `Vec3` - Owning mesh LOD bounding box minimum corner.
/// - `Vec3` - Owning mesh LOD bounding box maximum corner.
///
/// # Returns
///
/// - `Vertex3D` - Reconstructed vertex.
#[must_use]
pub(crate) fn dequantize_euv3d_vertex(
    qv: &QuantizedVertex3D,
    bounds_min: Vec3,
    bounds_max: Vec3,
) -> Vertex3D {
    let qpos: [u16; 3] = qv.get_pos_q16();
    let ext_x: f32 = bounds_max.get_x() - bounds_min.get_x();
    let ext_y: f32 = bounds_max.get_y() - bounds_min.get_y();
    let ext_z: f32 = bounds_max.get_z() - bounds_min.get_z();
    let px: f32 = bounds_min.get_x() + (f32::from(qpos[0]) / 65_535.0) * ext_x;
    let py: f32 = bounds_min.get_y() + (f32::from(qpos[1]) / 65_535.0) * ext_y;
    let pz: f32 = bounds_min.get_z() + (f32::from(qpos[2]) / 65_535.0) * ext_z;
    let normal: Vec3 = decode_octahedral_i16(qv.get_normal_oct());
    let tan_v: Vec3 = decode_octahedral_i16(qv.get_tangent_oct_sign());
    let pad_flags: u16 = qv.get_pad_flags();
    let handedness: f32 = if (pad_flags & QUANTIZED_FLAG_TANGENT_NEG_W) != 0 {
        -1.0
    } else {
        1.0
    };
    let uv0_raw: [u16; 2] = qv.get_uv0_f16();
    let uv0: [f32; 2] = [f16_to_f32(uv0_raw[0]), f16_to_f32(uv0_raw[1])];
    Vertex3D {
        position: Vec3::new(px, py, pz),
        normal,
        tangent: [tan_v.get_x(), tan_v.get_y(), tan_v.get_z(), handedness],
        uv0,
        uv1: [0.0, 0.0],
        color0: qv.get_color0_rgba8(),
        flags: u32::from(pad_flags & 0x00ff),
    }
}

/// Quantizes a 48-byte `MeshSkinInfluence3D` into an exact 16-byte `QuantizedSkinVertex3D`.
///
/// # Arguments
///
/// - `&MeshSkinInfluence3D` - Full-precision skeletal skin weights.
///
/// # Returns
///
/// - `QuantizedSkinVertex3D` - Exact 16-byte quantized skinning vertex sidecar.
#[must_use]
pub(crate) fn quantize_euv3d_skin_vertex(skin: &MeshSkinInfluence3D) -> QuantizedSkinVertex3D {
    let w_in: [f32; 4] = skin.get_weights_0();
    let sum: f32 = w_in[0].max(0.0) + w_in[1].max(0.0) + w_in[2].max(0.0) + w_in[3].max(0.0);
    let mut weights_u8: [u8; 4] = [0; 4];
    if sum > 1e-6 {
        let mut total_u16: u16 = 0;
        let mut max_lane: usize = 0;
        for lane in 0..4 {
            let scaled: u8 = ((w_in[lane].max(0.0) / sum).clamp(0.0, 1.0) * 255.0).round() as u8;
            weights_u8[lane] = scaled;
            total_u16 += u16::from(scaled);
            if weights_u8[lane] > weights_u8[max_lane] {
                max_lane = lane;
            }
        }
        if total_u16 != 255 {
            let diff: i32 = 255 - i32::from(total_u16);
            weights_u8[max_lane] = (i32::from(weights_u8[max_lane]) + diff).clamp(0, 255) as u8;
        }
    }
    QuantizedSkinVertex3D::new(skin.get_joints_0(), weights_u8, 0)
}

/// Dequantizes a 16-byte `QuantizedSkinVertex3D` back into a `MeshSkinInfluence3D`.
///
/// # Arguments
///
/// - `&QuantizedSkinVertex3D` - Quantized 16-byte skinning vertex sidecar.
///
/// # Returns
///
/// - `MeshSkinInfluence3D` - Restored skeletal skin weights.
#[must_use]
pub(crate) fn dequantize_euv3d_skin_vertex(qs: &QuantizedSkinVertex3D) -> MeshSkinInfluence3D {
    let w_u8: [u8; 4] = qs.get_weights_u8();
    let weights_0: [f32; 4] = [
        f32::from(w_u8[0]) / 255.0,
        f32::from(w_u8[1]) / 255.0,
        f32::from(w_u8[2]) / 255.0,
        f32::from(w_u8[3]) / 255.0,
    ];
    MeshSkinInfluence3D::new(qs.get_joints(), weights_0, [0; 4], [0.0; 4])
}

/// Serializes one 24-byte `QuantizedVertex3D` in deterministic little-endian wire layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination quantized vertex buffer.
/// - `&QuantizedVertex3D` - Quantized vertex to append.
pub(crate) fn push_quantized_vertex_bytes(dst: &mut Vec<u8>, qv: &QuantizedVertex3D) {
    let pos: [u16; 3] = qv.get_pos_q16();
    dst.extend_from_slice(&pos[0].to_le_bytes());
    dst.extend_from_slice(&pos[1].to_le_bytes());
    dst.extend_from_slice(&pos[2].to_le_bytes());
    dst.extend_from_slice(&qv.get_pad_flags().to_le_bytes());
    let norm: [i16; 2] = qv.get_normal_oct();
    dst.extend_from_slice(&norm[0].to_le_bytes());
    dst.extend_from_slice(&norm[1].to_le_bytes());
    let tan: [i16; 2] = qv.get_tangent_oct_sign();
    dst.extend_from_slice(&tan[0].to_le_bytes());
    dst.extend_from_slice(&tan[1].to_le_bytes());
    let uv0: [u16; 2] = qv.get_uv0_f16();
    dst.extend_from_slice(&uv0[0].to_le_bytes());
    dst.extend_from_slice(&uv0[1].to_le_bytes());
    dst.extend_from_slice(&qv.get_color0_rgba8());
}

/// Deserializes one 24-byte `QuantizedVertex3D` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Quantized vertex section bytes.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<QuantizedVertex3D, String>` - Decoded 24-byte vertex or truncation error.
pub(crate) fn read_quantized_vertex_bytes(
    bytes: &[u8],
    offset: usize,
) -> Result<QuantizedVertex3D, String> {
    if offset + EUV3D_V2_VERTEX_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let pos_q16: [u16; 3] = [
        read_u16_le(bytes, offset)?,
        read_u16_le(bytes, offset + 2)?,
        read_u16_le(bytes, offset + 4)?,
    ];
    let pad_flags: u16 = read_u16_le(bytes, offset + 6)?;
    let normal_oct: [i16; 2] = [
        read_u16_le(bytes, offset + 8)? as i16,
        read_u16_le(bytes, offset + 10)? as i16,
    ];
    let tangent_oct_sign: [i16; 2] = [
        read_u16_le(bytes, offset + 12)? as i16,
        read_u16_le(bytes, offset + 14)? as i16,
    ];
    let uv0_f16: [u16; 2] = [
        read_u16_le(bytes, offset + 16)?,
        read_u16_le(bytes, offset + 18)?,
    ];
    let color0_rgba8: [u8; 4] = [
        bytes[offset + 20],
        bytes[offset + 21],
        bytes[offset + 22],
        bytes[offset + 23],
    ];
    Ok(QuantizedVertex3D::new(
        pos_q16,
        pad_flags,
        normal_oct,
        tangent_oct_sign,
        uv0_f16,
        color0_rgba8,
    ))
}

/// Serializes one 16-byte `QuantizedSkinVertex3D` in little-endian layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination quantized skin buffer.
/// - `&QuantizedSkinVertex3D` - Quantized skin record to append.
pub(crate) fn push_quantized_skin_bytes(dst: &mut Vec<u8>, qs: &QuantizedSkinVertex3D) {
    for j in qs.get_joints() {
        dst.extend_from_slice(&j.to_le_bytes());
    }
    dst.extend_from_slice(&qs.get_weights_u8());
    dst.extend_from_slice(&qs.get_extra_offset().to_le_bytes());
}

/// Deserializes one 16-byte `QuantizedSkinVertex3D` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Quantized skin section bytes.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<QuantizedSkinVertex3D, String>` - Decoded 16-byte skin record or truncation error.
pub(crate) fn read_quantized_skin_bytes(
    bytes: &[u8],
    offset: usize,
) -> Result<QuantizedSkinVertex3D, String> {
    if offset + EUV3D_V2_SKIN_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let joints: [u16; 4] = [
        read_u16_le(bytes, offset)?,
        read_u16_le(bytes, offset + 2)?,
        read_u16_le(bytes, offset + 4)?,
        read_u16_le(bytes, offset + 6)?,
    ];
    let weights_u8: [u8; 4] = [
        bytes[offset + 8],
        bytes[offset + 9],
        bytes[offset + 10],
        bytes[offset + 11],
    ];
    let extra_offset: u32 = read_u32_le(bytes, offset + 12)?;
    Ok(QuantizedSkinVertex3D::new(joints, weights_u8, extra_offset))
}

/// Serializes one 64-byte `QuantizedMeshlet3D` descriptor in little-endian layout.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination quantized meshlet buffer.
/// - `&QuantizedMeshlet3D` - Cache-line meshlet descriptor to append.
pub(crate) fn push_quantized_meshlet_bytes(dst: &mut Vec<u8>, qm: &QuantizedMeshlet3D) {
    dst.extend_from_slice(&qm.get_first_tri().to_le_bytes());
    dst.extend_from_slice(&qm.get_tri_count().to_le_bytes());
    for v in qm.get_bounds_min() {
        dst.extend_from_slice(&v.to_le_bytes());
    }
    for v in qm.get_bounds_max() {
        dst.extend_from_slice(&v.to_le_bytes());
    }
    for v in qm.get_sphere_center() {
        dst.extend_from_slice(&v.to_le_bytes());
    }
    dst.extend_from_slice(&qm.get_sphere_radius().to_le_bytes());
    for v in qm.get_cone_apex() {
        dst.extend_from_slice(&v.to_le_bytes());
    }
    for a in qm.get_cone_axis_s8() {
        dst.push(a as u8);
    }
    dst.push(qm.get_cone_cutoff_s8() as u8);
}

/// Deserializes one 64-byte `QuantizedMeshlet3D` from `bytes` at `offset`.
///
/// # Arguments
///
/// - `&[u8]` - Quantized meshlet section slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<QuantizedMeshlet3D, String>` - Decoded 64-byte meshlet descriptor or truncation error.
pub(crate) fn read_quantized_meshlet_bytes(
    bytes: &[u8],
    offset: usize,
) -> Result<QuantizedMeshlet3D, String> {
    if offset + EUV3D_V2_MESHLET_STRIDE_BYTES > bytes.len() {
        return Err(ERR_EUV3D_TRUNCATED_BLOB.to_string());
    }
    let first_tri: u32 = read_u32_le(bytes, offset)?;
    let tri_count: u32 = read_u32_le(bytes, offset + 4)?;
    let bounds_min: [f32; 3] = [
        read_f32_le(bytes, offset + 8)?,
        read_f32_le(bytes, offset + 12)?,
        read_f32_le(bytes, offset + 16)?,
    ];
    let bounds_max: [f32; 3] = [
        read_f32_le(bytes, offset + 20)?,
        read_f32_le(bytes, offset + 24)?,
        read_f32_le(bytes, offset + 28)?,
    ];
    let sphere_center: [f32; 3] = [
        read_f32_le(bytes, offset + 32)?,
        read_f32_le(bytes, offset + 36)?,
        read_f32_le(bytes, offset + 40)?,
    ];
    let sphere_radius: f32 = read_f32_le(bytes, offset + 44)?;
    let cone_apex: [f32; 3] = [
        read_f32_le(bytes, offset + 48)?,
        read_f32_le(bytes, offset + 52)?,
        read_f32_le(bytes, offset + 56)?,
    ];
    let cone_axis_s8: [i8; 3] = [
        bytes[offset + 60] as i8,
        bytes[offset + 61] as i8,
        bytes[offset + 62] as i8,
    ];
    let cone_cutoff_s8: i8 = bytes[offset + 63] as i8;
    Ok(QuantizedMeshlet3D {
        first_tri,
        tri_count,
        bounds_min,
        bounds_max,
        sphere_center,
        sphere_radius,
        cone_apex,
        cone_axis_s8,
        cone_cutoff_s8,
    })
}

/// Clusters triangles into cache-friendly 64-triangle meshlets with bounding spheres and quantized normal cones for `.euv3d` v2.
///
/// # Arguments
///
/// - `&[Vertex3D]` - Mesh vertex buffer.
/// - `&[[u32; 3]]` - Source triangle index buffer.
///
/// # Returns
///
/// - `(Vec<[u32; 3]>, Vec<Meshlet3D>, Vec<QuantizedMeshlet3D>)` - Reordered indices, runtime `Meshlet3D`s, and 64-byte quantized descriptors.
#[must_use]
pub(crate) fn build_quantized_meshlets_v2(
    vertices: &[Vertex3D],
    indices: &[[u32; 3]],
) -> (Vec<[u32; 3]>, Vec<Meshlet3D>, Vec<QuantizedMeshlet3D>) {
    let tri_count: usize = indices.len();
    if tri_count == 0 || vertices.is_empty() {
        return (Vec::new(), Vec::new(), Vec::new());
    }
    let (reordered, base_meshlets): (Vec<[u32; 3]>, Vec<Meshlet3D>) =
        build_spatial_meshlets(vertices, indices);
    let vert_count: usize = vertices.len();
    let mut final_meshlets: Vec<Meshlet3D> =
        Vec::with_capacity(tri_count.div_ceil(EUV3D_V2_MESHLET_MAX_TRIS));
    let mut quantized_meshlets: Vec<QuantizedMeshlet3D> =
        Vec::with_capacity(tri_count.div_ceil(EUV3D_V2_MESHLET_MAX_TRIS));
    for mlet in base_meshlets.iter() {
        let base_start: usize = mlet.get_first_tri() as usize;
        let base_cnt: usize = mlet.get_tri_count() as usize;
        let mut sub_offset: usize = 0;
        while sub_offset < base_cnt {
            let chunk_cnt: usize = (base_cnt - sub_offset).min(EUV3D_V2_MESHLET_MAX_TRIS);
            let first_tri: usize = base_start + sub_offset;
            let mut bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
            let mut normal_sum: Vec3 = Vec3::zero();
            let mut face_normals: Vec<Vec3> = Vec::with_capacity(chunk_cnt);
            for tri in reordered[first_tri..(first_tri + chunk_cnt)].iter() {
                let p0: Vec3 = vertices[(tri[0] as usize).min(vert_count - 1)].get_position();
                let p1: Vec3 = vertices[(tri[1] as usize).min(vert_count - 1)].get_position();
                let p2: Vec3 = vertices[(tri[2] as usize).min(vert_count - 1)].get_position();
                bounds.expand_point(p0);
                bounds.expand_point(p1);
                bounds.expand_point(p2);
                let raw_n: Vec3 = p1.sub(p0).cross(p2.sub(p0));
                let unit_n: Vec3 = if raw_n.length_sq() > 1e-12 {
                    raw_n.normalize()
                } else {
                    Vec3::new(0.0, 1.0, 0.0)
                };
                normal_sum = normal_sum.add(unit_n);
                face_normals.push(unit_n);
            }
            let sphere_center: Vec3 = bounds.center();
            let mut sphere_radius: f32 = 0.0;
            for tri in reordered[first_tri..(first_tri + chunk_cnt)].iter() {
                for &v_raw in tri.iter() {
                    let p: Vec3 = vertices[(v_raw as usize).min(vert_count - 1)].get_position();
                    let d: f32 = p.sub(sphere_center).length();
                    if d > sphere_radius {
                        sphere_radius = d;
                    }
                }
            }
            let cone_axis: Vec3 = if normal_sum.length_sq() > 1e-10 {
                normal_sum.normalize()
            } else {
                Vec3::new(0.0, 1.0, 0.0)
            };
            let mut min_dot: f32 = 1.0;
            for &fn_v in face_normals.iter() {
                let d: f32 = fn_v.dot(cone_axis);
                if d < min_dot {
                    min_dot = d;
                }
            }
            let sin_half_angle: f32 = (1.0 - min_dot * min_dot).max(0.0).sqrt();
            let cutoff_val: f32 = if min_dot <= 0.1 {
                1.0
            } else {
                sin_half_angle.clamp(-1.0, 1.0)
            };
            let cone_axis_s8: [i8; 3] = [
                (cone_axis.get_x().clamp(-1.0, 1.0) * 127.0).round() as i8,
                (cone_axis.get_y().clamp(-1.0, 1.0) * 127.0).round() as i8,
                (cone_axis.get_z().clamp(-1.0, 1.0) * 127.0).round() as i8,
            ];
            let cone_cutoff_s8: i8 = (cutoff_val * 127.0).round().clamp(-127.0, 127.0) as i8;
            let mut max_proj: f32 = f32::NEG_INFINITY;
            for tri in reordered[first_tri..(first_tri + chunk_cnt)].iter() {
                for &v_raw in tri.iter() {
                    let p: Vec3 = vertices[(v_raw as usize).min(vert_count - 1)].get_position();
                    let proj: f32 = sphere_center.sub(p).dot(cone_axis);
                    if proj > max_proj {
                        max_proj = proj;
                    }
                }
            }
            let apex_dist: f32 = if min_dot > 0.1 {
                max_proj / min_dot
            } else {
                0.0
            };
            let cone_apex: Vec3 = sphere_center.sub(cone_axis.scale(apex_dist));
            let screen_error: f32 = sphere_radius * 0.01;
            final_meshlets.push(Meshlet3D::new(
                first_tri as u32,
                chunk_cnt as u32,
                bounds,
                cone_axis,
                min_dot,
                screen_error,
            ));
            quantized_meshlets.push(QuantizedMeshlet3D {
                first_tri: first_tri as u32,
                tri_count: chunk_cnt as u32,
                bounds_min: bounds.get_min().to_array(),
                bounds_max: bounds.get_max().to_array(),
                sphere_center: sphere_center.to_array(),
                sphere_radius,
                cone_apex: cone_apex.to_array(),
                cone_axis_s8,
                cone_cutoff_s8,
            });
            sub_offset += chunk_cnt;
        }
    }
    (reordered, final_meshlets, quantized_meshlets)
}
