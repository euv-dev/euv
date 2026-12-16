use super::*;

/// Decodes a minimal uncompressed or RLE-compressed Truevision TGA image into RGBA8 pixels.
///
/// # Arguments
///
/// - `&[u8]` - Raw TGA byte slice.
///
/// # Returns
///
/// - `Result<(u32, u32, Vec<u8>), String>` - Decoded `(width, height, rgba8)` tuple or format error.
fn decode_tga_rgba(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    if bytes.len() < 18 {
        return Err(ERR_BLEND_TGA_INVALID.to_string());
    }
    let id_len: usize = usize::from(bytes[0]);
    let color_map_type: u8 = bytes[1];
    let image_type: u8 = bytes[2];
    let width: usize = usize::from(u16::from_le_bytes([bytes[12], bytes[13]]));
    let height: usize = usize::from(u16::from_le_bytes([bytes[14], bytes[15]]));
    let bpp: usize = usize::from(bytes[16]);
    let descriptor: u8 = bytes[17];
    let zero_dims: bool = width == 0 || height == 0;
    let huge_dims: bool = width > 16_384 || height > 16_384;
    let bad_dims: bool = zero_dims || huge_dims;
    if color_map_type != 0 || bad_dims {
        return Err(ERR_BLEND_TGA_INVALID.to_string());
    }
    let bytes_per_pixel: usize = match bpp {
        8 => 1,
        24 => 3,
        32 => 4,
        _ => return Err(ERR_BLEND_TGA_INVALID.to_string()),
    };
    let is_rle: bool = match image_type {
        2 | 3 => false,
        10 | 11 => true,
        _ => return Err(ERR_BLEND_TGA_INVALID.to_string()),
    };
    let mut cursor: usize = 18 + id_len;
    if cursor > bytes.len() {
        return Err(ERR_BLEND_TGA_INVALID.to_string());
    }
    let total_pixels: usize = width.saturating_mul(height);
    let mut raw_rgba: Vec<u8> = Vec::with_capacity(total_pixels.saturating_mul(4));
    let push_pixel: fn(&mut Vec<u8>, &[u8], usize) =
        |dst: &mut Vec<u8>, src: &[u8], bpp_bytes: usize| match bpp_bytes {
            1 => dst.extend_from_slice(&[src[0], src[0], src[0], 255]),
            3 => dst.extend_from_slice(&[src[2], src[1], src[0], 255]),
            _ => dst.extend_from_slice(&[src[2], src[1], src[0], src[3]]),
        };
    if !is_rle {
        let needed: usize = total_pixels.saturating_mul(bytes_per_pixel);
        if cursor.saturating_add(needed) > bytes.len() {
            return Err(ERR_BLEND_TGA_INVALID.to_string());
        }
        for p_idx in 0..total_pixels {
            let off: usize = cursor + p_idx * bytes_per_pixel;
            push_pixel(
                &mut raw_rgba,
                &bytes[off..(off + bytes_per_pixel)],
                bytes_per_pixel,
            );
        }
    } else {
        let mut decoded_pixels: usize = 0;
        while decoded_pixels < total_pixels {
            if cursor >= bytes.len() {
                return Err(ERR_BLEND_TGA_INVALID.to_string());
            }
            let packet: u8 = bytes[cursor];
            cursor += 1;
            let run_len: usize = usize::from(packet & 0x7f) + 1;
            if (packet & 0x80) != 0 {
                if cursor + bytes_per_pixel > bytes.len() {
                    return Err(ERR_BLEND_TGA_INVALID.to_string());
                }
                let px: &[u8] = &bytes[cursor..(cursor + bytes_per_pixel)];
                cursor += bytes_per_pixel;
                for _ in 0..run_len.min(total_pixels - decoded_pixels) {
                    push_pixel(&mut raw_rgba, px, bytes_per_pixel);
                    decoded_pixels += 1;
                }
            } else {
                for _ in 0..run_len.min(total_pixels - decoded_pixels) {
                    if cursor + bytes_per_pixel > bytes.len() {
                        return Err(ERR_BLEND_TGA_INVALID.to_string());
                    }
                    push_pixel(
                        &mut raw_rgba,
                        &bytes[cursor..(cursor + bytes_per_pixel)],
                        bytes_per_pixel,
                    );
                    cursor += bytes_per_pixel;
                    decoded_pixels += 1;
                }
            }
        }
    }
    let top_origin: bool = (descriptor & 0x20) != 0;
    if !top_origin {
        let row_bytes: usize = width * 4;
        let mut flipped: Vec<u8> = vec![0u8; raw_rgba.len()];
        for row in 0..height {
            let src_off: usize = (height - 1 - row) * row_bytes;
            let dst_off: usize = row * row_bytes;
            flipped[dst_off..(dst_off + row_bytes)]
                .copy_from_slice(&raw_rgba[src_off..(src_off + row_bytes)]);
        }
        return Ok((width as u32, height as u32, flipped));
    }
    Ok((width as u32, height as u32, raw_rgba))
}

/// Converts a Blender Z-up 4x4 column-major matrix into Engine Y-up space via similarity transform `C * M * C^-1`.
///
/// # Arguments
///
/// - `Mat4` - Matrix in Blender Z-up coordinates.
///
/// # Returns
///
/// - `Mat4` - Equivalent matrix in Engine Y-up coordinates.
#[must_use]
fn blend_mat4_to_y_up(mat_blend: Mat4) -> Mat4 {
    let c_to_y: Mat4 = Mat4::blender_z_up_to_y_up();
    let c_to_z: Mat4 = Mat4::y_up_to_blender_z_up();
    c_to_y.mul(mat_blend).mul(c_to_z)
}

/// Converts a Blender Z-up XYZ Euler rotation triple (radians) into a Blender Z-up unit quaternion.
///
/// # Arguments
///
/// - `[f32; 3]` - Euler XYZ angles `(rx, ry, rz)` in radians.
///
/// # Returns
///
/// - `Quat` - Equivalent unit quaternion in Blender Z-up space.
#[must_use]
fn blend_euler_xyz_to_quat(rot: [f32; 3]) -> Quat {
    let qx: Quat = Quat::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), rot[0]);
    let qy: Quat = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), rot[1]);
    let qz: Quat = Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), rot[2]);
    qz.mul_quat(qy).mul_quat(qx).normalize()
}

/// Reads a column-major 4x4 matrix from an inline `float[4][4]` SDNA field.
///
/// # Arguments
///
/// - `&BlendStructView<'_>` - Struct view owning the matrix field.
/// - `&str` - Clean field name (`"obmat"`, `"arm_mat"`, etc.).
///
/// # Returns
///
/// - `Option<Mat4>` - Non-zero parsed 4x4 matrix, or `None` if missing or all-zero.
#[must_use]
fn read_blend_mat4(view: &BlendStructView<'_>, field_name: &str) -> Option<Mat4> {
    let vals: Vec<f32> = view.read_f32_array(field_name)?;
    if vals.len() < 16 {
        return None;
    }
    let mut sum_abs: f32 = 0.0;
    let mut arr: [f32; 16] = [0.0; 16];
    for idx in 0..16 {
        arr[idx] = vals[idx];
        sum_abs += vals[idx].abs();
    }
    if sum_abs < 1e-6 {
        return None;
    }
    Some(Mat4::from_cols_array(arr))
}

/// Extracts all packed `Image` (`IM`) blocks into `Texture2D3D` entries and maps `image_old_addr -> texture_index`.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
///
/// # Returns
///
/// - `(Vec<Texture2D3D>, HashMap<u64, u32>)` - Decoded textures and pointer-to-index map.
fn extract_blend_images(archive: &BlendArchiveView<'_>) -> (Vec<Texture2D3D>, HashMap<u64, u32>) {
    let mut textures: Vec<Texture2D3D> = Vec::new();
    let mut addr_to_tex: HashMap<u64, u32> = HashMap::new();
    for block in archive.get_blocks().iter() {
        if block.get_kind() != BlendBlockKind::Image {
            continue;
        }
        let Some(img_view) = archive.block_struct_view(block, None, 0) else {
            continue;
        };
        let tex_name: String = img_view
            .id_name()
            .unwrap_or_else(|| format!("blend_image_{}", textures.len()));
        let mut packed_view: Option<BlendStructView<'_>> =
            img_view.follow_ptr(FLD_PACKEDFILE, Some(TYPE_PACKED_FILE));
        if packed_view.is_none() {
            let packed_items: Vec<BlendStructView<'_>> =
                img_view.follow_list_base(FLD_PACKEDFILES, Some(TYPE_IMAGE_PACKED_FILE));
            if let Some(first_ipf) = packed_items.first() {
                packed_view = first_ipf.follow_ptr(FLD_PACKEDFILE, Some(TYPE_PACKED_FILE));
            }
        }
        let Some(pf_view) = packed_view else {
            continue;
        };
        let declared_size: usize = pf_view.read_i32(FLD_SIZE).unwrap_or(0).max(0) as usize;
        let data_ptr: u64 = pf_view.read_ptr(FLD_DATA).unwrap_or(0);
        let Some(data_block) = archive.block_by_address(data_ptr) else {
            continue;
        };
        let raw_payload: &[u8] = archive.block_payload(data_block);
        let img_bytes: &[u8] = if declared_size > 0 && declared_size <= raw_payload.len() {
            &raw_payload[..declared_size]
        } else {
            raw_payload
        };
        let decoded: Option<Texture2D3D> =
            Texture2D3D::from_encoded_bytes(&tex_name, img_bytes, TextureColorSpace::Srgb, true)
                .ok()
                .or_else(|| {
                    decode_tga_rgba(img_bytes).ok().and_then(
                        |(w, h, pixels): (u32, u32, Vec<u8>)| {
                            Texture2D3D::from_rgba8(
                                &tex_name,
                                w,
                                h,
                                pixels,
                                TextureColorSpace::Srgb,
                                true,
                            )
                            .ok()
                        },
                    )
                });
        if let Some(tex) = decoded {
            let tex_idx: u32 = textures.len() as u32;
            textures.push(tex);
            let _: Option<u32> = addr_to_tex.insert(block.get_old_address(), tex_idx);
        }
    }
    (textures, addr_to_tex)
}

/// Reads a scalar float default value from a `bNodeSocket`'s `default_value` pointer (`bNodeSocketValueFloat`).
///
/// # Arguments
///
/// - `&BlendStructView<'_>` - Socket struct view (`bNodeSocket`).
///
/// # Returns
///
/// - `Option<f32>` - Decoded scalar float default value.
#[must_use]
fn read_socket_float(sock: &BlendStructView<'_>) -> Option<f32> {
    let val_view: BlendStructView<'_> =
        sock.follow_ptr(FLD_DEFAULT_VALUE, Some(TYPE_SOCK_VAL_FLOAT))?;
    val_view.read_f32(FLD_VALUE)
}

/// Reads an RGBA float4 default value from a `bNodeSocket`'s `default_value` pointer (`bNodeSocketValueRGBA`).
///
/// # Arguments
///
/// - `&BlendStructView<'_>` - Socket struct view (`bNodeSocket`).
///
/// # Returns
///
/// - `Option<[f32; 4]>` - Decoded RGBA color tuple.
#[must_use]
fn read_socket_rgba(sock: &BlendStructView<'_>) -> Option<[f32; 4]> {
    let val_view: BlendStructView<'_> =
        sock.follow_ptr(FLD_DEFAULT_VALUE, Some(TYPE_SOCK_VAL_RGBA))?;
    let arr: Vec<f32> = val_view.read_f32_array(FLD_VALUE)?;
    if arr.len() >= 4 {
        Some([arr[0], arr[1], arr[2], arr[3]])
    } else if arr.len() == 3 {
        Some([arr[0], arr[1], arr[2], 1.0])
    } else {
        None
    }
}

/// Resolves an image texture index linked to a `ShaderNodeTexImage` node view.
///
/// # Arguments
///
/// - `&BlendStructView<'_>` - Source `bNode` view.
/// - `&HashMap<u64, u32>` - Map from `Image` `old_address` to texture index.
///
/// # Returns
///
/// - `Option<u32>` - Texture index if the node is an Image Texture with a resolved packed image.
#[must_use]
fn resolve_tex_image_node(
    node: &BlendStructView<'_>,
    image_to_tex: &HashMap<u64, u32>,
) -> Option<u32> {
    let idname: String = node.read_cstr(FLD_IDNAME).unwrap_or_default();
    let ntype: i32 = node.read_i32(FLD_TYPE).unwrap_or(-1);
    if idname != BLEND_NODE_ID_TEX_IMAGE && ntype != BLEND_NODE_TYPE_TEX_IMAGE {
        return None;
    }
    let img_ptr: u64 = node.read_ptr(SDNA_FIELD_ID)?;
    image_to_tex.get(&img_ptr).copied()
}

/// Resolves the `old_address` of the block owning a `BlendStructView` by locating its payload start inside the archive.
///
/// # Arguments
///
/// - `&BlendStructView<'_>` - Struct view referencing a block payload.
/// - `&HashMap<usize, u64>` - Precomputed map from payload start offset to `old_address`.
///
/// # Returns
///
/// - `u64` - Matching `old_address` or `0` if not a block root.
#[must_use]
fn resolve_view_address(view: &BlendStructView<'_>, offset_to_addr: &HashMap<usize, u64>) -> u64 {
    let base_ptr: usize = RawAddr::from_ptr(view.get_archive().get_data().as_ptr()).as_usize();
    let slice_ptr: usize = RawAddr::from_ptr(view.get_bytes().as_ptr()).as_usize();
    let rel_off: usize = slice_ptr.saturating_sub(base_ptr);
    offset_to_addr.get(&rel_off).copied().unwrap_or(0)
}

/// Extracts `Material` (`MA`) blocks and their `bNodeTree` Principled BSDF shader graphs into `PrincipledMaterial3D`s.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
/// - `&HashMap<usize, u64>` - Payload offset to `old_address` lookup map.
/// - `&HashMap<u64, u32>` - Image `old_address` to texture index map.
/// - `&mut [Texture2D3D]` - Mutable texture table to update color space tags (`Linear`/`NormalTangent`).
///
/// # Returns
///
/// - `(Vec<PrincipledMaterial3D>, HashMap<u64, u32>)` - Extracted materials and pointer-to-index map.
fn extract_blend_materials(
    archive: &BlendArchiveView<'_>,
    offset_to_addr: &HashMap<usize, u64>,
    image_to_tex: &HashMap<u64, u32>,
    textures: &mut [Texture2D3D],
) -> (Vec<PrincipledMaterial3D>, HashMap<u64, u32>) {
    let mut materials: Vec<PrincipledMaterial3D> = Vec::new();
    let mut addr_to_mat: HashMap<u64, u32> = HashMap::new();
    for block in archive.get_blocks().iter() {
        if block.get_kind() != BlendBlockKind::Material {
            continue;
        }
        let Some(mat_view) = archive.block_struct_view(block, None, 0) else {
            continue;
        };
        let mat_name: String = mat_view
            .id_name()
            .unwrap_or_else(|| format!("Material_{}", materials.len()));
        let mut mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
        mat.set_name(mat_name);
        let legacy_r: f32 = mat_view.read_f32("r").unwrap_or(0.8);
        let legacy_g: f32 = mat_view.read_f32("g").unwrap_or(0.8);
        let legacy_b: f32 = mat_view.read_f32("b").unwrap_or(0.8);
        let legacy_a: f32 = mat_view.read_f32("a").unwrap_or(1.0);
        mat.set_base_color_factor([legacy_r, legacy_g, legacy_b, legacy_a]);
        if let Some(metal) = mat_view.read_f32(FLD_METALLIC) {
            mat.set_metallic_factor(metal.clamp(0.0, 1.0));
        }
        if let Some(rough) = mat_view.read_f32(FLD_ROUGHNESS) {
            mat.set_roughness_factor(rough.clamp(0.04, 1.0));
        }
        if legacy_a < 0.999 {
            mat.set_alpha_mode(AlphaMode3D::Blend);
        }
        let ntree_opt: Option<BlendStructView<'_>> = mat_view
            .follow_ptr(FLD_NODETREE, Some(TYPE_BNODE_TREE))
            .or_else(|| mat_view.read_embedded(FLD_NODETREE));
        if let Some(ntree) = ntree_opt {
            let nodes: Vec<BlendStructView<'_>> =
                ntree.follow_list_base(FLD_NODES, Some(TYPE_BNODE));
            let links: Vec<BlendStructView<'_>> =
                ntree.follow_list_base(FLD_LINKS, Some(TYPE_BNODE_LINK));
            let mut to_sock_to_from_node: HashMap<u64, u64> = HashMap::new();
            for link in links.iter() {
                let to_sock: u64 = link.read_ptr(FLD_TOSOCK).unwrap_or(0);
                let from_node: u64 = link.read_ptr(FLD_FROMNODE).unwrap_or(0);
                if to_sock != 0 && from_node != 0 {
                    let _: Option<u64> = to_sock_to_from_node.insert(to_sock, from_node);
                }
            }
            let mut addr_to_node: HashMap<u64, BlendStructView<'_>> = HashMap::new();
            let mut principled_node: Option<BlendStructView<'_>> = None;
            for node in nodes.iter() {
                let node_addr: u64 = resolve_view_address(node, offset_to_addr);
                if node_addr != 0 {
                    let _: Option<BlendStructView<'_>> = addr_to_node.insert(node_addr, *node);
                }
                let idname: String = node.read_cstr(FLD_IDNAME).unwrap_or_default();
                let ntype: i32 = node.read_i32(FLD_TYPE).unwrap_or(-1);
                if idname == BLEND_NODE_ID_PRINCIPLED || ntype == BLEND_NODE_TYPE_PRINCIPLED {
                    principled_node = Some(*node);
                }
            }
            if let Some(bsdf) = principled_node {
                let sockets: Vec<BlendStructView<'_>> =
                    bsdf.follow_list_base(FLD_INPUTS, Some(TYPE_BNODE_SOCKET));
                for sock in sockets.iter() {
                    let sock_name: String = sock.read_cstr(SDNA_FIELD_NAME).unwrap_or_default();
                    let sock_addr: u64 = resolve_view_address(sock, offset_to_addr);
                    let linked_node: Option<BlendStructView<'_>> = to_sock_to_from_node
                        .get(&sock_addr)
                        .and_then(|from_addr: &u64| addr_to_node.get(from_addr).copied());
                    let linked_tex: Option<u32> =
                        linked_node.as_ref().and_then(|node: &BlendStructView<'_>| {
                            resolve_tex_image_node(node, image_to_tex)
                        });
                    match sock_name.as_str() {
                        SOCK_BASE_COLOR => {
                            if let Some(rgba) = read_socket_rgba(sock) {
                                mat.set_base_color_factor(rgba);
                            }
                            if let Some(t_idx) = linked_tex {
                                mat.set_base_color_texture(Some(TextureSlot3D::from_index(
                                    t_idx, 0,
                                )));
                            }
                        }
                        SOCK_METALLIC => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_metallic_factor(val.clamp(0.0, 1.0));
                            }
                            if let Some(t_idx) = linked_tex {
                                if let Some(tex) = textures.get_mut(t_idx as usize) {
                                    tex.set_color_space(TextureColorSpace::Linear);
                                }
                                mat.set_metallic_roughness_texture(Some(
                                    TextureSlot3D::from_index(t_idx, 0),
                                ));
                            }
                        }
                        SOCK_ROUGHNESS => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_roughness_factor(val.clamp(0.04, 1.0));
                            }
                            if let Some(t_idx) = linked_tex {
                                if let Some(tex) = textures.get_mut(t_idx as usize) {
                                    tex.set_color_space(TextureColorSpace::Linear);
                                }
                                mat.set_metallic_roughness_texture(Some(
                                    TextureSlot3D::from_index(t_idx, 0),
                                ));
                            }
                        }
                        "IOR" => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_ior(val.max(1.0));
                            }
                        }
                        SOCK_ALPHA => {
                            if let Some(val) = read_socket_float(sock) {
                                let mut bc: [f32; 4] = mat.get_base_color_factor();
                                bc[3] = val.clamp(0.0, 1.0);
                                mat.set_base_color_factor(bc);
                                if bc[3] < 0.999 {
                                    mat.set_alpha_mode(AlphaMode3D::Blend);
                                }
                            }
                        }
                        SOCK_EMISSION_3X | SOCK_EMISSION_COLOR => {
                            if let Some(rgba) = read_socket_rgba(sock) {
                                mat.set_emissive_factor([rgba[0], rgba[1], rgba[2]]);
                            }
                            if let Some(t_idx) = linked_tex {
                                mat.set_emissive_texture(Some(TextureSlot3D::from_index(t_idx, 0)));
                            }
                        }
                        SOCK_EMISSION_STRENGTH => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_emissive_strength(val.max(0.0));
                            }
                        }
                        SOCK_CLEARCOAT_3X | SOCK_COAT_WEIGHT => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_clearcoat_factor(val.clamp(0.0, 1.0));
                            }
                            if let Some(t_idx) = linked_tex {
                                if let Some(tex) = textures.get_mut(t_idx as usize) {
                                    tex.set_color_space(TextureColorSpace::Linear);
                                }
                                mat.set_clearcoat_texture(Some(TextureSlot3D::from_index(
                                    t_idx, 0,
                                )));
                            }
                        }
                        SOCK_CLEARCOAT_ROUGH_3X | SOCK_COAT_ROUGHNESS => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_clearcoat_roughness_factor(val.clamp(0.0, 1.0));
                            }
                            if let Some(t_idx) = linked_tex {
                                if let Some(tex) = textures.get_mut(t_idx as usize) {
                                    tex.set_color_space(TextureColorSpace::Linear);
                                }
                                mat.set_clearcoat_roughness_texture(Some(
                                    TextureSlot3D::from_index(t_idx, 0),
                                ));
                            }
                        }
                        SOCK_SHEEN_3X | SOCK_SHEEN_WEIGHT => {
                            if let Some(val) = read_socket_float(sock) {
                                let clamped: f32 = val.clamp(0.0, 1.0);
                                if clamped > 0.0 {
                                    mat.set_sheen_color_factor([clamped, clamped, clamped]);
                                }
                            }
                        }
                        SOCK_SHEEN_TINT => {
                            if let Some(rgba) = read_socket_rgba(sock) {
                                mat.set_sheen_color_factor([rgba[0], rgba[1], rgba[2]]);
                            }
                        }
                        SOCK_SHEEN_ROUGHNESS => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_sheen_roughness_factor(val.clamp(0.0, 1.0));
                            }
                        }
                        SOCK_SPECULAR_3X | SOCK_SPECULAR_IOR_LEVEL => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_specular_factor((val * 2.0).clamp(0.0, 2.0));
                            }
                        }
                        SOCK_TRANSMISSION_3X | SOCK_TRANSMISSION_WEIGHT => {
                            if let Some(val) = read_socket_float(sock) {
                                mat.set_transmission_factor(val.clamp(0.0, 1.0));
                            }
                            if let Some(t_idx) = linked_tex {
                                if let Some(tex) = textures.get_mut(t_idx as usize) {
                                    tex.set_color_space(TextureColorSpace::Linear);
                                }
                                mat.set_transmission_texture(Some(TextureSlot3D::from_index(
                                    t_idx, 0,
                                )));
                            }
                        }
                        SOCK_NORMAL => {
                            if let Some(src_node) = linked_node {
                                let src_id: String =
                                    src_node.read_cstr(FLD_IDNAME).unwrap_or_default();
                                let src_ty: i32 = src_node.read_i32(FLD_TYPE).unwrap_or(-1);
                                if src_id == BLEND_NODE_ID_NORMAL_MAP
                                    || src_ty == BLEND_NODE_TYPE_NORMAL_MAP
                                {
                                    let nm_socks: Vec<BlendStructView<'_>> = src_node
                                        .follow_list_base(FLD_INPUTS, Some(TYPE_BNODE_SOCKET));
                                    for nm_sock in nm_socks.iter() {
                                        let nm_name: String =
                                            nm_sock.read_cstr(SDNA_FIELD_NAME).unwrap_or_default();
                                        if nm_name == SOCK_STRENGTH
                                            && let Some(str_val) = read_socket_float(nm_sock)
                                        {
                                            mat.set_normal_scale(str_val.max(0.0));
                                        }
                                        if nm_name == SOCK_COLOR {
                                            let nm_addr: u64 =
                                                resolve_view_address(nm_sock, offset_to_addr);
                                            if let Some(tex_node) = to_sock_to_from_node
                                                .get(&nm_addr)
                                                .and_then(|a: &u64| addr_to_node.get(a))
                                                && let Some(t_idx) =
                                                    resolve_tex_image_node(tex_node, image_to_tex)
                                            {
                                                if let Some(tex) = textures.get_mut(t_idx as usize)
                                                {
                                                    tex.set_color_space(
                                                        TextureColorSpace::NormalTangent,
                                                    );
                                                }
                                                mat.set_normal_texture(Some(
                                                    TextureSlot3D::from_index(t_idx, 0),
                                                ));
                                            }
                                        }
                                    }
                                } else if let Some(t_idx) = linked_tex {
                                    if let Some(tex) = textures.get_mut(t_idx as usize) {
                                        tex.set_color_space(TextureColorSpace::NormalTangent);
                                    }
                                    mat.set_normal_texture(Some(TextureSlot3D::from_index(
                                        t_idx, 0,
                                    )));
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        let mat_idx: u32 = materials.len() as u32;
        materials.push(mat);
        let _: Option<u32> = addr_to_mat.insert(block.get_old_address(), mat_idx);
    }
    (materials, addr_to_mat)
}

/// Extracts `Camera` (`CA`) blocks into `ImportedCamera3D` entries and maps `camera_old_addr -> camera_index`.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
///
/// # Returns
///
/// - `(Vec<ImportedCamera3D>, HashMap<u64, u32>)` - Extracted cameras and pointer-to-index map.
fn extract_blend_cameras(
    archive: &BlendArchiveView<'_>,
) -> (Vec<ImportedCamera3D>, HashMap<u64, u32>) {
    let mut cameras: Vec<ImportedCamera3D> = Vec::new();
    let mut addr_to_cam: HashMap<u64, u32> = HashMap::new();
    for block in archive.get_blocks().iter() {
        if block.get_kind() != BlendBlockKind::Camera {
            continue;
        }
        let Some(cam_view) = archive.block_struct_view(block, None, 0) else {
            continue;
        };
        let name: String = cam_view
            .id_name()
            .unwrap_or_else(|| format!("Camera_{}", cameras.len()));
        let cam_type: i32 = cam_view.read_i32(FLD_TYPE).unwrap_or(0);
        let znear: f32 = cam_view
            .read_f32(FLD_CLIP_START)
            .or_else(|| cam_view.read_f32(FLD_CLIPSTA))
            .unwrap_or(BLEND_DEFAULT_CLIP_START)
            .max(1e-4);
        let zfar: f32 = cam_view
            .read_f32(FLD_CLIP_END)
            .or_else(|| cam_view.read_f32(FLD_CLIPEND))
            .unwrap_or(BLEND_DEFAULT_CLIP_END)
            .max(znear + 0.1);
        let projection: GltfCameraProjection = if cam_type == 1 {
            let ortho_scale: f32 = cam_view
                .read_f32(FLD_ORTHO_SCALE)
                .unwrap_or(BLEND_DEFAULT_ORTHO_SCALE)
                .max(1e-3);
            GltfCameraProjection::Orthographic {
                xmag: ortho_scale * 0.5,
                ymag: ortho_scale * 0.5,
                znear,
                zfar,
            }
        } else {
            let lens: f32 = cam_view
                .read_f32(FLD_LENS)
                .unwrap_or(BLEND_DEFAULT_CAMERA_LENS_MM)
                .max(1.0);
            let sensor_x: f32 = cam_view
                .read_f32(FLD_SENSOR_X)
                .unwrap_or(BLEND_DEFAULT_SENSOR_X_MM)
                .max(1.0);
            let sensor_y: f32 = cam_view
                .read_f32(FLD_SENSOR_Y)
                .unwrap_or(BLEND_DEFAULT_SENSOR_Y_MM)
                .max(1.0);
            let yfov_rad: f32 = 2.0 * ((sensor_y * 0.5) / lens).atan();
            GltfCameraProjection::Perspective {
                yfov_rad: yfov_rad.clamp(0.05, PI - 0.05),
                aspect_ratio: Some((sensor_x / sensor_y).max(0.1)),
                znear,
                zfar: Some(zfar),
            }
        };
        let cam_idx: u32 = cameras.len() as u32;
        cameras.push(ImportedCamera3D { name, projection });
        let _: Option<u32> = addr_to_cam.insert(block.get_old_address(), cam_idx);
    }
    (cameras, addr_to_cam)
}

/// Extracts `Light`/`Lamp` (`LA`) blocks into `ImportedLight3D` entries and maps `light_old_addr -> light_index`.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
///
/// # Returns
///
/// - `(Vec<ImportedLight3D>, HashMap<u64, u32>)` - Extracted lights and pointer-to-index map.
fn extract_blend_lights(
    archive: &BlendArchiveView<'_>,
) -> (Vec<ImportedLight3D>, HashMap<u64, u32>) {
    let mut lights: Vec<ImportedLight3D> = Vec::new();
    let mut addr_to_light: HashMap<u64, u32> = HashMap::new();
    for block in archive.get_blocks().iter() {
        if block.get_kind() != BlendBlockKind::Light {
            continue;
        }
        let Some(light_view) = archive.block_struct_view(block, None, 0) else {
            continue;
        };
        let name: String = light_view
            .id_name()
            .unwrap_or_else(|| format!("Light_{}", lights.len()));
        let ltype: i32 = light_view.read_i32(FLD_TYPE).unwrap_or(BLEND_LIGHT_POINT);
        let color: Vec3 = Vec3::new(
            light_view.read_f32("r").unwrap_or(1.0).max(0.0),
            light_view.read_f32("g").unwrap_or(1.0).max(0.0),
            light_view.read_f32("b").unwrap_or(1.0).max(0.0),
        );
        let intensity: f32 = light_view.read_f32(FLD_ENERGY).unwrap_or(10.0).max(0.0);
        let range: Option<f32> = light_view
            .read_f32(FLD_CUTOFF_DISTANCE)
            .or_else(|| light_view.read_f32(FLD_DIST))
            .filter(|v: &f32| *v > 0.0 && v.is_finite());
        let kind: GltfLightKind = match ltype {
            BLEND_LIGHT_SUN => GltfLightKind::Directional,
            BLEND_LIGHT_SPOT => {
                let outer_cone: f32 = (light_view.read_f32(FLD_SPOTSIZE).unwrap_or(FRAC_PI_3)
                    * 0.5)
                    .clamp(0.01, FRAC_PI_2);
                let blend: f32 = light_view
                    .read_f32(FLD_SPOTBLEND)
                    .unwrap_or(0.15)
                    .clamp(0.0, 1.0);
                let inner_cone: f32 = (outer_cone * (1.0 - blend)).max(0.0);
                GltfLightKind::Spot {
                    range,
                    inner_cone_angle: inner_cone,
                    outer_cone_angle: outer_cone,
                }
            }
            BLEND_LIGHT_AREA => {
                let width: f32 = light_view.read_f32(FLD_AREA_SIZE).unwrap_or(1.0).max(0.01);
                let height: f32 = light_view
                    .read_f32(FLD_AREA_SIZEY)
                    .filter(|v: &f32| *v > 0.0)
                    .unwrap_or(width);
                GltfLightKind::Area { width, height }
            }
            _ => GltfLightKind::Point { range },
        };
        let light_idx: u32 = lights.len() as u32;
        lights.push(ImportedLight3D {
            name,
            color,
            intensity,
            kind,
        });
        let _: Option<u32> = addr_to_light.insert(block.get_old_address(), light_idx);
    }
    (lights, addr_to_light)
}

/// Reads the `CustomDataLayer` array descriptors from an embedded Blender `CustomData` struct (`vdata`, `ldata`, `pdata`).
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
/// - `&BlendStructView<'_>` - Owning `Mesh` struct view.
/// - `&str` - Embedded `CustomData` field name (`vdata`, `ldata`, or `pdata`).
///
/// # Returns
///
/// - `Vec<(i32, String, u64)>` - Tuples `(layer_type, layer_name, data_old_address)`.
fn read_custom_data_layers(
    archive: &BlendArchiveView<'_>,
    mesh_view: &BlendStructView<'_>,
    cdata_field: &str,
) -> Vec<(i32, String, u64)> {
    let Some(cd_view) = mesh_view.read_embedded(cdata_field) else {
        return Vec::new();
    };
    let totlayer: usize = cd_view.read_i32(FLD_TOTLAYER).unwrap_or(0).max(0) as usize;
    let layers_ptr: u64 = cd_view.read_ptr(FLD_LAYERS).unwrap_or(0);
    let Some(layers_block) = archive.block_by_address(layers_ptr) else {
        return Vec::new();
    };
    let count: usize = if totlayer > 0 {
        totlayer.min(layers_block.get_count().max(totlayer))
    } else {
        layers_block.get_count()
    };
    let mut out: Vec<(i32, String, u64)> = Vec::with_capacity(count);
    for idx in 0..count {
        let Some(layer) =
            archive.block_struct_view(layers_block, Some(TYPE_CUSTOM_DATA_LAYER), idx)
        else {
            break;
        };
        let layer_type: i32 = layer.read_i32(FLD_TYPE).unwrap_or(-1);
        let layer_name: String = layer.read_cstr(SDNA_FIELD_NAME).unwrap_or_default();
        let data_ptr: u64 = layer.read_ptr(FLD_DATA).unwrap_or(0);
        if data_ptr != 0 {
            out.push((layer_type, layer_name, data_ptr));
        }
    }
    out
}

/// Extracts `MDeformVert` / `MDeformWeight` per-vertex bone influence lists from a `DATA` block at `dvert_ptr`.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
/// - `u64` - Serialized pointer to the `MDeformVert` array block.
/// - `usize` - Number of vertices.
///
/// # Returns
///
/// - `Vec<Vec<(u32, f32)>>` - Per-vertex `(def_nr, weight)` influence pairs.
fn read_deform_weights(
    archive: &BlendArchiveView<'_>,
    dvert_ptr: u64,
    vert_count: usize,
) -> Vec<Vec<(u32, f32)>> {
    let Some(dv_block) = archive.block_by_address(dvert_ptr) else {
        return Vec::new();
    };
    let count: usize = vert_count.min(dv_block.get_count().max(vert_count));
    let mut out: Vec<Vec<(u32, f32)>> = Vec::with_capacity(count);
    for v_idx in 0..count {
        let Some(dv_view) = archive.block_struct_view(dv_block, Some(TYPE_MDEFORMVERT), v_idx)
        else {
            out.push(Vec::new());
            continue;
        };
        let totweight: usize = dv_view.read_i32(FLD_TOTWEIGHT).unwrap_or(0).max(0) as usize;
        let dw_ptr: u64 = dv_view.read_ptr("dw").unwrap_or(0);
        let mut pairs: Vec<(u32, f32)> = Vec::with_capacity(totweight);
        if totweight > 0
            && let Some(dw_block) = archive.block_by_address(dw_ptr)
        {
            for w_idx in 0..totweight {
                if let Some(dw_view) =
                    archive.block_struct_view(dw_block, Some(TYPE_MDEFORMWEIGHT), w_idx)
                {
                    let def_nr: u32 = dw_view.read_i32(FLD_DEF_NR).unwrap_or(0).max(0) as u32;
                    let weight: f32 = dw_view.read_f32(FLD_WEIGHT).unwrap_or(0.0).max(0.0);
                    if weight > 0.0 {
                        pairs.push((def_nr, weight));
                    }
                }
            }
        }
        out.push(pairs);
    }
    out
}

/// Extracts `Mesh` (`ME`) blocks supporting both Blender 3.x (`MVert`/`MPoly`/`MLoop`) and 4.x/5.x (`CustomData` + `face_offset_indices`) plus Shape Keys.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
/// - `&[PrincipledMaterial3D]` - Extracted scene materials.
/// - `&HashMap<u64, u32>` - Material `old_address` to material index map.
///
/// # Returns
///
/// - `(Vec<BlendExtractedMesh>, HashMap<u64, u32>)` - Extracted meshes and pointer-to-index map.
fn extract_blend_meshes(
    archive: &BlendArchiveView<'_>,
    materials: &[PrincipledMaterial3D],
    mat_addr_map: &HashMap<u64, u32>,
) -> (Vec<BlendExtractedMesh>, HashMap<u64, u32>) {
    let mut extracted: Vec<BlendExtractedMesh> = Vec::new();
    let mut addr_to_mesh: HashMap<u64, u32> = HashMap::new();
    let is_le: bool = archive.get_header().get_is_little_endian();
    for block in archive.get_blocks().iter() {
        if block.get_kind() != BlendBlockKind::Mesh {
            continue;
        }
        let Some(mesh_view) = archive.block_struct_view(block, None, 0) else {
            continue;
        };
        let mesh_name: String = mesh_view
            .id_name()
            .unwrap_or_else(|| format!("Mesh_{}", extracted.len()));
        let vdata_layers: Vec<(i32, String, u64)> =
            read_custom_data_layers(archive, &mesh_view, FLD_VDATA);
        let ldata_layers: Vec<(i32, String, u64)> =
            read_custom_data_layers(archive, &mesh_view, FLD_LDATA);
        let pdata_layers: Vec<(i32, String, u64)> =
            read_custom_data_layers(archive, &mesh_view, FLD_PDATA);
        let declared_verts: usize = mesh_view
            .read_i32(FLD_TOTVERT)
            .or_else(|| mesh_view.read_i32(FLD_VERTS_NUM))
            .unwrap_or(0)
            .max(0) as usize;
        let declared_faces: usize = mesh_view
            .read_i32(FLD_TOTPOLY)
            .or_else(|| mesh_view.read_i32(FLD_FACES_NUM))
            .unwrap_or(0)
            .max(0) as usize;
        let declared_loops: usize = mesh_view
            .read_i32(FLD_TOTLOOP)
            .or_else(|| mesh_view.read_i32(FLD_CORNERS_NUM))
            .unwrap_or(0)
            .max(0) as usize;
        let mut src_positions: Vec<Vec3> = Vec::new();
        let mut src_normals: Vec<Vec3> = Vec::new();
        let pos_layer_ptr: Option<u64> = vdata_layers
            .iter()
            .find(|(ty, nm, _): &&(i32, String, u64)| {
                *ty == BLEND_CD_PROP_FLOAT3 && nm == BLEND_LAYER_POSITION
            })
            .map(|(_, _, ptr): &(i32, String, u64)| *ptr);
        if let Some(pos_ptr) = pos_layer_ptr {
            let floats: Vec<f32> = archive.read_f32_array_at(
                pos_ptr,
                if declared_verts > 0 {
                    declared_verts.saturating_mul(3)
                } else {
                    usize::MAX
                },
            );
            let v_cnt: usize = floats.len() / 3;
            src_positions.reserve(v_cnt);
            for v_idx in 0..v_cnt {
                let base: usize = v_idx * 3;
                src_positions.push(
                    Vec3::new(floats[base], floats[base + 1], floats[base + 2])
                        .blender_z_up_to_y_up(),
                );
            }
        } else {
            let mvert_ptr: u64 = mesh_view
                .read_ptr(FLD_MVERT)
                .filter(|p: &u64| *p != 0)
                .or_else(|| {
                    vdata_layers
                        .iter()
                        .find(|(ty, _, _): &&(i32, String, u64)| *ty == BLEND_CD_MVERT)
                        .map(|(_, _, ptr): &(i32, String, u64)| *ptr)
                })
                .unwrap_or(0);
            if let Some(mv_block) = archive.block_by_address(mvert_ptr) {
                let st_idx: Option<usize> = archive
                    .get_sdna()
                    .struct_index_by_name(TYPE_MVERT)
                    .or(Some(mv_block.get_sdna_index() as usize));
                if let Some(mv_st) =
                    st_idx.and_then(|i: usize| archive.get_sdna().struct_by_index(i))
                {
                    let stride: usize = mv_st.get_byte_size();
                    let co_off: usize = mv_st
                        .field("co")
                        .map(BlendSdnaField::get_offset)
                        .unwrap_or(0);
                    let no_off_opt: Option<usize> =
                        mv_st.field("no").map(BlendSdnaField::get_offset);
                    let payload: &[u8] = archive.block_payload(mv_block);
                    let v_cnt: usize =
                        payload.len().checked_div(stride).map_or(0, |avail: usize| {
                            if declared_verts > 0 {
                                declared_verts.min(avail)
                            } else {
                                avail
                            }
                        });
                    src_positions.reserve(v_cnt);
                    let mut any_nonzero_normal: bool = false;
                    let mut tmp_normals: Vec<Vec3> = Vec::with_capacity(v_cnt);
                    for v_idx in 0..v_cnt {
                        let base: usize = v_idx * stride + co_off;
                        let x: f32 = sdna_read_f32(payload, base, is_le).unwrap_or(0.0);
                        let y: f32 = sdna_read_f32(payload, base + 4, is_le).unwrap_or(0.0);
                        let z: f32 = sdna_read_f32(payload, base + 8, is_le).unwrap_or(0.0);
                        src_positions.push(Vec3::new(x, y, z).blender_z_up_to_y_up());
                        if let Some(no_off) = no_off_opt {
                            let nb: usize = v_idx * stride + no_off;
                            let nx: i16 = sdna_read_i16(payload, nb, is_le).unwrap_or(0);
                            let ny: i16 = sdna_read_i16(payload, nb + 2, is_le).unwrap_or(0);
                            let nz: i16 = sdna_read_i16(payload, nb + 4, is_le).unwrap_or(0);
                            if nx != 0 || ny != 0 || nz != 0 {
                                any_nonzero_normal = true;
                            }
                            tmp_normals.push(
                                Vec3::new(
                                    f32::from(nx) / 32_767.0,
                                    f32::from(ny) / 32_767.0,
                                    f32::from(nz) / 32_767.0,
                                )
                                .blender_z_up_to_y_up()
                                .normalize(),
                            );
                        }
                    }
                    if any_nonzero_normal && tmp_normals.len() == src_positions.len() {
                        src_normals = tmp_normals;
                    }
                }
            }
        }
        if src_positions.is_empty() {
            continue;
        }
        let mut corner_verts: Vec<u32> = Vec::new();
        let corner_layer_ptr: Option<u64> = ldata_layers
            .iter()
            .find(|(ty, nm, _): &&(i32, String, u64)| {
                *ty == BLEND_CD_PROP_INT32 && nm == BLEND_LAYER_CORNER_VERT
            })
            .map(|(_, _, ptr): &(i32, String, u64)| *ptr);
        if let Some(cv_ptr) = corner_layer_ptr {
            let ints: Vec<i32> = archive.read_i32_array_at(
                cv_ptr,
                if declared_loops > 0 {
                    declared_loops
                } else {
                    usize::MAX
                },
            );
            corner_verts = ints.into_iter().map(|v: i32| v.max(0) as u32).collect();
        } else {
            let mloop_ptr: u64 = mesh_view
                .read_ptr(FLD_MLOOP)
                .filter(|p: &u64| *p != 0)
                .or_else(|| {
                    ldata_layers
                        .iter()
                        .find(|(ty, _, _): &&(i32, String, u64)| *ty == BLEND_CD_MLOOP)
                        .map(|(_, _, ptr): &(i32, String, u64)| *ptr)
                })
                .unwrap_or(0);
            if let Some(ml_block) = archive.block_by_address(mloop_ptr)
                && let Some(ml_st) = archive
                    .get_sdna()
                    .struct_index_by_name(TYPE_MLOOP)
                    .or(Some(ml_block.get_sdna_index() as usize))
                    .and_then(|i: usize| archive.get_sdna().struct_by_index(i))
            {
                let stride: usize = ml_st.get_byte_size();
                let v_off: usize = ml_st
                    .field("v")
                    .map(BlendSdnaField::get_offset)
                    .unwrap_or(0);
                let payload: &[u8] = archive.block_payload(ml_block);
                let l_cnt: usize = payload.len().checked_div(stride).map_or(0, |avail: usize| {
                    if declared_loops > 0 {
                        declared_loops.min(avail)
                    } else {
                        avail
                    }
                });
                corner_verts.reserve(l_cnt);
                for l_idx in 0..l_cnt {
                    let v_id: u32 =
                        read_endian_u32(payload, l_idx * stride + v_off, is_le).unwrap_or(0);
                    corner_verts.push(v_id);
                }
            }
        }
        let mut face_ranges: Vec<(usize, usize, u16)> = Vec::new();
        let face_offsets_ptr: u64 = mesh_view.read_ptr(FLD_FACE_OFFSETS).unwrap_or(0);
        if face_offsets_ptr != 0 {
            let offsets: Vec<i32> = archive.read_i32_array_at(
                face_offsets_ptr,
                if declared_faces > 0 {
                    declared_faces + 1
                } else {
                    usize::MAX
                },
            );
            let mat_idx_layer: Vec<i32> = pdata_layers
                .iter()
                .find(|(ty, nm, _): &&(i32, String, u64)| {
                    *ty == BLEND_CD_PROP_INT32 && nm == BLEND_LAYER_MATERIAL_INDEX
                })
                .map(|(_, _, ptr): &(i32, String, u64)| {
                    archive.read_i32_array_at(*ptr, offsets.len())
                })
                .unwrap_or_default();
            if offsets.len() >= 2 {
                face_ranges.reserve(offsets.len() - 1);
                for f_idx in 0..(offsets.len() - 1) {
                    let start: usize = offsets[f_idx].max(0) as usize;
                    let end: usize = offsets[f_idx + 1].max(0) as usize;
                    let mat_nr: u16 = mat_idx_layer
                        .get(f_idx)
                        .copied()
                        .unwrap_or(0)
                        .clamp(0, i32::from(u16::MAX)) as u16;
                    if end > start {
                        face_ranges.push((start, end - start, mat_nr));
                    }
                }
            }
        } else {
            let mpoly_ptr: u64 = mesh_view
                .read_ptr(FLD_MPOLY)
                .filter(|p: &u64| *p != 0)
                .or_else(|| {
                    pdata_layers
                        .iter()
                        .find(|(ty, _, _): &&(i32, String, u64)| *ty == BLEND_CD_MPOLY)
                        .map(|(_, _, ptr): &(i32, String, u64)| *ptr)
                })
                .unwrap_or(0);
            if let Some(mp_block) = archive.block_by_address(mpoly_ptr)
                && let Some(mp_st) = archive
                    .get_sdna()
                    .struct_index_by_name(TYPE_MPOLY)
                    .or(Some(mp_block.get_sdna_index() as usize))
                    .and_then(|i: usize| archive.get_sdna().struct_by_index(i))
            {
                let stride: usize = mp_st.get_byte_size();
                let ls_off: usize = mp_st
                    .field(FLD_LOOPSTART)
                    .map(BlendSdnaField::get_offset)
                    .unwrap_or(0);
                let tl_off: usize = mp_st
                    .field(FLD_TOTLOOP)
                    .map(BlendSdnaField::get_offset)
                    .unwrap_or(4);
                let mn_off_opt: Option<usize> =
                    mp_st.field(FLD_MAT_NR).map(BlendSdnaField::get_offset);
                let payload: &[u8] = archive.block_payload(mp_block);
                let f_cnt: usize = payload.len().checked_div(stride).map_or(0, |avail: usize| {
                    if declared_faces > 0 {
                        declared_faces.min(avail)
                    } else {
                        avail
                    }
                });
                face_ranges.reserve(f_cnt);
                for f_idx in 0..f_cnt {
                    let base: usize = f_idx * stride;
                    let loopstart: usize = sdna_read_i32(payload, base + ls_off, is_le)
                        .unwrap_or(0)
                        .max(0) as usize;
                    let totloop: usize = sdna_read_i32(payload, base + tl_off, is_le)
                        .unwrap_or(0)
                        .max(0) as usize;
                    let mat_nr: u16 = mn_off_opt
                        .and_then(|off: usize| sdna_read_i16(payload, base + off, is_le))
                        .unwrap_or(0)
                        .max(0) as u16;
                    if totloop >= 3 {
                        face_ranges.push((loopstart, totloop, mat_nr));
                    }
                }
            }
        }
        if face_ranges.is_empty() || corner_verts.is_empty() {
            continue;
        }
        let mut uv_layers: Vec<Vec<[f32; 2]>> = Vec::new();
        for (ty, _, ptr) in ldata_layers.iter() {
            if uv_layers.len() >= 2 {
                break;
            }
            if *ty == BLEND_CD_PROP_FLOAT2 {
                let floats: Vec<f32> = archive.read_f32_array_at(*ptr, corner_verts.len() * 2);
                if floats.len() >= corner_verts.len() * 2 {
                    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(corner_verts.len());
                    for idx in 0..corner_verts.len() {
                        uvs.push([floats[idx * 2], 1.0 - floats[idx * 2 + 1]]);
                    }
                    uv_layers.push(uvs);
                }
            } else if *ty == BLEND_CD_MLOOPUV
                && let Some(uv_block) = archive.block_by_address(*ptr)
                && let Some(uv_st) = archive
                    .get_sdna()
                    .struct_index_by_name(TYPE_MLOOPUV)
                    .or(Some(uv_block.get_sdna_index() as usize))
                    .and_then(|i: usize| archive.get_sdna().struct_by_index(i))
            {
                let stride: usize = uv_st.get_byte_size();
                let uv_off: usize = uv_st
                    .field("uv")
                    .map(BlendSdnaField::get_offset)
                    .unwrap_or(0);
                let payload: &[u8] = archive.block_payload(uv_block);
                if stride > 0 && payload.len() >= corner_verts.len() * stride {
                    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(corner_verts.len());
                    for idx in 0..corner_verts.len() {
                        let b: usize = idx * stride + uv_off;
                        let u: f32 = sdna_read_f32(payload, b, is_le).unwrap_or(0.0);
                        let v: f32 = sdna_read_f32(payload, b + 4, is_le).unwrap_or(0.0);
                        uvs.push([u, 1.0 - v]);
                    }
                    uv_layers.push(uvs);
                }
            }
        }
        if uv_layers.is_empty()
            && let Some(uv_ptr) = mesh_view.read_ptr(FLD_MLOOPUV).filter(|p: &u64| *p != 0)
            && let Some(uv_block) = archive.block_by_address(uv_ptr)
            && let Some(uv_st) = archive
                .get_sdna()
                .struct_index_by_name(TYPE_MLOOPUV)
                .or(Some(uv_block.get_sdna_index() as usize))
                .and_then(|i: usize| archive.get_sdna().struct_by_index(i))
        {
            let stride: usize = uv_st.get_byte_size();
            let uv_off: usize = uv_st
                .field("uv")
                .map(BlendSdnaField::get_offset)
                .unwrap_or(0);
            let payload: &[u8] = archive.block_payload(uv_block);
            if stride > 0 && payload.len() >= corner_verts.len() * stride {
                let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(corner_verts.len());
                for idx in 0..corner_verts.len() {
                    let b: usize = idx * stride + uv_off;
                    let u: f32 = sdna_read_f32(payload, b, is_le).unwrap_or(0.0);
                    let v: f32 = sdna_read_f32(payload, b + 4, is_le).unwrap_or(0.0);
                    uvs.push([u, 1.0 - v]);
                }
                uv_layers.push(uvs);
            }
        }
        let mut corner_colors: Vec<[u8; 4]> = Vec::new();
        for (ty, _, ptr) in ldata_layers.iter() {
            if *ty == BLEND_CD_PROP_BYTE_COLOR || *ty == BLEND_CD_MLOOPCOL {
                if let Some(col_block) = archive.block_by_address(*ptr) {
                    let payload: &[u8] = archive.block_payload(col_block);
                    if payload.len() >= corner_verts.len() * 4 {
                        corner_colors.reserve(corner_verts.len());
                        for idx in 0..corner_verts.len() {
                            let b: usize = idx * 4;
                            corner_colors.push([
                                payload[b],
                                payload[b + 1],
                                payload[b + 2],
                                payload[b + 3],
                            ]);
                        }
                        break;
                    }
                }
            } else if *ty == BLEND_CD_PROP_COLOR {
                let floats: Vec<f32> = archive.read_f32_array_at(*ptr, corner_verts.len() * 4);
                if floats.len() >= corner_verts.len() * 4 {
                    corner_colors.reserve(corner_verts.len());
                    for idx in 0..corner_verts.len() {
                        let b: usize = idx * 4;
                        corner_colors.push([
                            (floats[b].clamp(0.0, 1.0) * 255.0).round() as u8,
                            (floats[b + 1].clamp(0.0, 1.0) * 255.0).round() as u8,
                            (floats[b + 2].clamp(0.0, 1.0) * 255.0).round() as u8,
                            (floats[b + 3].clamp(0.0, 1.0) * 255.0).round() as u8,
                        ]);
                    }
                    break;
                }
            }
        }
        if corner_colors.is_empty()
            && let Some(col_ptr) = mesh_view.read_ptr(FLD_MLOOPCOL).filter(|p: &u64| *p != 0)
            && let Some(col_block) = archive.block_by_address(col_ptr)
        {
            let payload: &[u8] = archive.block_payload(col_block);
            if payload.len() >= corner_verts.len() * 4 {
                corner_colors.reserve(corner_verts.len());
                for idx in 0..corner_verts.len() {
                    let b: usize = idx * 4;
                    corner_colors.push([
                        payload[b],
                        payload[b + 1],
                        payload[b + 2],
                        payload[b + 3],
                    ]);
                }
            }
        }
        let has_uv0: bool = !uv_layers.is_empty();
        let has_uv1: bool = uv_layers.len() >= 2;
        let has_col: bool = !corner_colors.is_empty();
        let has_src_normals: bool = src_normals.len() == src_positions.len();
        let mut vertices: Vec<Vertex3D> = Vec::new();
        let mut corner_to_src_vert: Vec<u32> = Vec::new();
        let mut indices: Vec<[u32; 3]> = Vec::with_capacity(face_ranges.len().saturating_mul(2));
        let mut tri_materials: Vec<u16> = Vec::new();
        let mut any_nonzero_mat_nr: bool = false;
        if !has_uv0 && !has_col {
            vertices.reserve(src_positions.len());
            corner_to_src_vert.reserve(src_positions.len());
            for (v_idx, &pos) in src_positions.iter().enumerate() {
                let norm: Vec3 = if has_src_normals {
                    src_normals[v_idx]
                } else {
                    Vec3::new(0.0, 1.0, 0.0)
                };
                vertices.push(Vertex3D::new(pos, norm));
                corner_to_src_vert.push(v_idx as u32);
            }
            for &(loopstart, totloop, mat_nr) in face_ranges.iter() {
                if totloop < 3 || loopstart + totloop > corner_verts.len() {
                    continue;
                }
                let v0: u32 = corner_verts[loopstart];
                if (v0 as usize) >= src_positions.len() {
                    continue;
                }
                for step in 1..(totloop - 1) {
                    let v1: u32 = corner_verts[loopstart + step];
                    let v2: u32 = corner_verts[loopstart + step + 1];
                    if (v1 as usize) < src_positions.len() && (v2 as usize) < src_positions.len() {
                        indices.push([v0, v1, v2]);
                        tri_materials.push(mat_nr);
                        if mat_nr != 0 {
                            any_nonzero_mat_nr = true;
                        }
                    }
                }
            }
        } else {
            let mut first_emit_for_vert: Vec<u32> = vec![u32::MAX; src_positions.len()];
            vertices.reserve(src_positions.len());
            corner_to_src_vert.reserve(src_positions.len());
            let mut corner_remap: Vec<u32> = vec![u32::MAX; corner_verts.len()];
            for (c_idx, &v_id) in corner_verts.iter().enumerate() {
                let v_usize: usize = v_id as usize;
                if v_usize >= src_positions.len() {
                    continue;
                }
                let uv0: [f32; 2] = if has_uv0 {
                    uv_layers[0][c_idx]
                } else {
                    [0.0, 0.0]
                };
                let uv1: [f32; 2] = if has_uv1 {
                    uv_layers[1][c_idx]
                } else {
                    [0.0, 0.0]
                };
                let col: [u8; 4] = if has_col {
                    corner_colors[c_idx]
                } else {
                    [255, 255, 255, 255]
                };
                let existing: u32 = first_emit_for_vert[v_usize];
                let can_reuse: bool = if existing != u32::MAX {
                    let prev: &Vertex3D = &vertices[existing as usize];
                    let prev_uv0: [f32; 2] = prev.get_uv0();
                    let prev_uv1: [f32; 2] = prev.get_uv1();
                    (prev_uv0[0] - uv0[0]).abs() < 1e-5
                        && (prev_uv0[1] - uv0[1]).abs() < 1e-5
                        && (prev_uv1[0] - uv1[0]).abs() < 1e-5
                        && (prev_uv1[1] - uv1[1]).abs() < 1e-5
                        && prev.get_color0() == col
                } else {
                    false
                };
                if can_reuse {
                    corner_remap[c_idx] = existing;
                } else {
                    let norm: Vec3 = if has_src_normals {
                        src_normals[v_usize]
                    } else {
                        Vec3::new(0.0, 1.0, 0.0)
                    };
                    let mut vert: Vertex3D = Vertex3D::new(src_positions[v_usize], norm);
                    let mut flags: u32 = 0;
                    if has_uv0 {
                        vert.set_uv0(uv0);
                        flags |= 1;
                    }
                    if has_uv1 {
                        vert.set_uv1(uv1);
                        flags |= 2;
                    }
                    if has_col {
                        vert.set_color0(col);
                        flags |= 8;
                    }
                    vert.set_flags(flags);
                    let new_idx: u32 = vertices.len() as u32;
                    vertices.push(vert);
                    corner_to_src_vert.push(v_id);
                    if existing == u32::MAX {
                        first_emit_for_vert[v_usize] = new_idx;
                    }
                    corner_remap[c_idx] = new_idx;
                }
            }
            for &(loopstart, totloop, mat_nr) in face_ranges.iter() {
                if totloop < 3 || loopstart + totloop > corner_remap.len() {
                    continue;
                }
                let i0: u32 = corner_remap[loopstart];
                if i0 == u32::MAX {
                    continue;
                }
                for step in 1..(totloop - 1) {
                    let i1: u32 = corner_remap[loopstart + step];
                    let i2: u32 = corner_remap[loopstart + step + 1];
                    if i1 != u32::MAX && i2 != u32::MAX {
                        indices.push([i0, i1, i2]);
                        tri_materials.push(mat_nr);
                        if mat_nr != 0 {
                            any_nonzero_mat_nr = true;
                        }
                    }
                }
            }
        }
        if indices.is_empty() {
            continue;
        }
        let totcol: usize = mesh_view.read_i32(FLD_TOTCOL).unwrap_or(0).max(0) as usize;
        let mat_ptrs: Vec<u64> = if totcol > 0
            && let Some(mat_arr_ptr) = mesh_view.read_ptr("mat").filter(|p: &u64| *p != 0)
        {
            archive.read_ptr_array_at(mat_arr_ptr, totcol)
        } else {
            Vec::new()
        };
        let slot_mat_indices: Vec<Option<u32>> = mat_ptrs
            .iter()
            .map(|ptr: &u64| mat_addr_map.get(ptr).copied())
            .collect();
        let primary_mat_idx: Option<u32> = slot_mat_indices.first().copied().flatten();
        let primary_pbr: PbrMaterial = primary_mat_idx
            .and_then(|idx: u32| materials.get(idx as usize))
            .map(PrincipledMaterial3D::to_legacy_pbr)
            .unwrap_or_default();
        let mut built: Mesh3D = Mesh3D::from_parts(mesh_name, vertices, indices, primary_pbr);
        if !has_src_normals {
            built.compute_smooth_normals();
        }
        built.compute_lengyel_tangents();
        built.set_material_index(primary_mat_idx);
        if any_nonzero_mat_nr && slot_mat_indices.len() > 1 {
            let sub_mats: Vec<PbrMaterial> = slot_mat_indices
                .iter()
                .skip(1)
                .map(|idx_opt: &Option<u32>| {
                    idx_opt
                        .and_then(|idx: u32| materials.get(idx as usize))
                        .map(PrincipledMaterial3D::to_legacy_pbr)
                        .unwrap_or(primary_pbr)
                })
                .collect();
            built.set_sub_materials(sub_mats);
            built.set_tri_materials(tri_materials);
        }
        let mut shape_key_names: Vec<String> = Vec::new();
        let mut shape_key_weights: Vec<f32> = Vec::new();
        if let Some(key_view) = mesh_view.follow_ptr("key", None) {
            let key_blocks: Vec<BlendStructView<'_>> =
                key_view.follow_list_base(FLD_BLOCK, Some(TYPE_KEYBLOCK));
            if key_blocks.len() >= 2 {
                let basis_ptr: u64 = key_blocks[0].read_ptr(FLD_DATA).unwrap_or(0);
                let basis_floats: Vec<f32> =
                    archive.read_f32_array_at(basis_ptr, src_positions.len() * 3);
                let mut morph_targets: Vec<MorphTarget3D> =
                    Vec::with_capacity(key_blocks.len() - 1);
                for kb in key_blocks.iter().skip(1) {
                    let kb_name: String = kb
                        .read_cstr(SDNA_FIELD_NAME)
                        .filter(|s: &String| !s.is_empty())
                        .unwrap_or_else(|| format!("ShapeKey_{}", morph_targets.len()));
                    let kb_curval: f32 = kb.read_f32(FLD_CURVAL).unwrap_or(0.0);
                    let kb_elems: usize = kb
                        .read_i32(FLD_TOTELEM)
                        .unwrap_or(src_positions.len() as i32)
                        .max(0) as usize;
                    let kb_ptr: u64 = kb.read_ptr(FLD_DATA).unwrap_or(0);
                    let kb_floats: Vec<f32> = archive.read_f32_array_at(kb_ptr, kb_elems * 3);
                    if kb_floats.len() >= 3 {
                        let mut delta_positions: Vec<[f32; 3]> =
                            Vec::with_capacity(corner_to_src_vert.len());
                        for &src_v in corner_to_src_vert.iter() {
                            let idx: usize = (src_v as usize) * 3;
                            if idx + 2 < kb_floats.len() {
                                let target_pos: Vec3 = Vec3::new(
                                    kb_floats[idx],
                                    kb_floats[idx + 1],
                                    kb_floats[idx + 2],
                                )
                                .blender_z_up_to_y_up();
                                let base_pos: Vec3 = if idx + 2 < basis_floats.len() {
                                    Vec3::new(
                                        basis_floats[idx],
                                        basis_floats[idx + 1],
                                        basis_floats[idx + 2],
                                    )
                                    .blender_z_up_to_y_up()
                                } else {
                                    src_positions[src_v as usize]
                                };
                                delta_positions.push(target_pos.sub(base_pos).to_array());
                            } else {
                                delta_positions.push([0.0, 0.0, 0.0]);
                            }
                        }
                        shape_key_names.push(kb_name.clone());
                        shape_key_weights.push(kb_curval);
                        morph_targets.push(MorphTarget3D {
                            name: kb_name,
                            delta_positions,
                            delta_normals: Vec::new(),
                            delta_tangents: Vec::new(),
                        });
                    }
                }
                built.set_morph_targets(morph_targets);
            }
        }
        let dvert_ptr: u64 = mesh_view
            .read_ptr(FLD_DVERT)
            .filter(|p: &u64| *p != 0)
            .or_else(|| {
                vdata_layers
                    .iter()
                    .find(|(ty, _, _): &&(i32, String, u64)| *ty == BLEND_CD_MDEFORMVERT)
                    .map(|(_, _, ptr): &(i32, String, u64)| *ptr)
            })
            .unwrap_or(0);
        let raw_deform_weights: Vec<Vec<(u32, f32)>> = if dvert_ptr != 0 {
            read_deform_weights(archive, dvert_ptr, src_positions.len())
        } else {
            Vec::new()
        };
        let mesh_idx: u32 = extracted.len() as u32;
        extracted.push(BlendExtractedMesh {
            mesh: built,
            corner_to_src_vert,
            raw_deform_weights,
            shape_key_names,
            shape_key_weights,
        });
        let _: Option<u32> = addr_to_mesh.insert(block.get_old_address(), mesh_idx);
    }
    (extracted, addr_to_mesh)
}

/// Recursively registers a Blender `Bone` and its `childbase` descendants as joint nodes in `scene_graph`.
///
/// # Arguments
///
/// - `&BlendStructView<'_>` - Current Blender `Bone` view.
/// - `Option<u32>` - Parent joint node index in `scene_graph`.
/// - `Mat4` - Parent bone world matrix in Engine Y-up space.
/// - `&mut SceneGraph3D` - Target scene graph receiving bone nodes.
/// - `&mut BlendArmatureAccumulator` - Mutable accumulator for joints, IBMs, and name maps.
fn walk_blend_bone(
    bone_view: &BlendStructView<'_>,
    parent_node: Option<u32>,
    parent_mat_euv: Mat4,
    scene_graph: &mut SceneGraph3D,
    acc: &mut BlendArmatureAccumulator,
) {
    let bone_name: String = bone_view
        .read_cstr(SDNA_FIELD_NAME)
        .filter(|s: &String| !s.is_empty())
        .unwrap_or_else(|| format!("Bone_{}", acc.joints.len()));
    let arm_mat_blend: Mat4 = read_blend_mat4(bone_view, FLD_ARM_MAT).unwrap_or_else(|| {
        let head: Vec<f32> = bone_view
            .read_f32_array(FLD_ARM_HEAD)
            .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
        let h_vec: Vec3 = if head.len() >= 3 {
            Vec3::new(head[0], head[1], head[2])
        } else {
            Vec3::zero()
        };
        Mat4::from_trs_quat(h_vec, Quat::identity(), Vec3::splat(1.0))
    });
    let bone_mat_euv: Mat4 = blend_mat4_to_y_up(arm_mat_blend);
    let local_mat: Mat4 = parent_mat_euv
        .inverse()
        .map(|inv_p: Mat4| inv_p.mul(bone_mat_euv))
        .unwrap_or(bone_mat_euv);
    let (local_t, local_r, local_s): (Vec3, Quat, Vec3) = local_mat.decompose_trs();
    let mut node: SceneNode3D = SceneNode3D::from_name(&bone_name, parent_node);
    node.set_local_translation(local_t);
    node.set_local_rotation(local_r);
    node.set_local_scale(local_s);
    let node_id: u32 = scene_graph.add_node(node);
    let joint_idx: u16 = acc.joints.len() as u16;
    acc.joints.push(node_id);
    let ibm: Mat4 = bone_mat_euv.inverse().unwrap_or_else(Mat4::identity);
    acc.inverse_bind_matrices.push(ibm);
    let _: Option<u16> = acc.bone_name_to_joint.insert(bone_name.clone(), joint_idx);
    let _: Option<u32> = acc.bone_name_to_node.insert(bone_name, node_id);
    let children: Vec<BlendStructView<'_>> =
        bone_view.follow_list_base(FLD_CHILDBASE, Some(TYPE_BONE));
    for child in children.iter() {
        walk_blend_bone(child, Some(node_id), bone_mat_euv, scene_graph, acc);
    }
}

/// Recursively walks Blender `Collection` children and objects to populate `CollectionRegistry3D` and object visibility masks.
///
/// # Arguments
///
/// - `&BlendStructView<'_>` - Current Blender `Collection` view.
/// - `u64` - Inherited collection bitmask.
/// - `&mut HashSet<u64>` - Cycle guard over visited collection addresses.
/// - `&HashMap<usize, u64>` - Payload offset to `old_address` map.
/// - `&mut CollectionRegistry3D` - Destination collection registry.
/// - `&mut HashMap<u64, u64>` - Map from `Object` `old_address` to combined collection bitmask.
fn walk_blend_collection(
    col_view: &BlendStructView<'_>,
    inherited_mask: u64,
    visited: &mut HashSet<u64>,
    offset_to_addr: &HashMap<usize, u64>,
    registry: &mut CollectionRegistry3D,
    obj_masks: &mut HashMap<u64, u64>,
) {
    let col_addr: u64 = resolve_view_address(col_view, offset_to_addr);
    if col_addr != 0 && !visited.insert(col_addr) {
        return;
    }
    let col_name: String = col_view
        .id_name()
        .unwrap_or_else(|| DEFAULT_BLEND_SCENE_NAME.to_string());
    let bit_mask: u64 = registry.register_collection(&col_name);
    let combined_mask: u64 = inherited_mask | bit_mask;
    let gobjs: Vec<BlendStructView<'_>> =
        col_view.follow_list_base(FLD_GOBJECT, Some(TYPE_COLLECTION_OBJECT));
    for gobj in gobjs.iter() {
        let ob_ptr: u64 = gobj.read_ptr("ob").unwrap_or(0);
        if ob_ptr != 0 {
            let entry: &mut u64 = obj_masks.entry(ob_ptr).or_insert(1u64);
            *entry |= combined_mask;
        }
    }
    let children: Vec<BlendStructView<'_>> =
        col_view.follow_list_base(FLD_CHILDREN, Some(TYPE_COLLECTION_CHILD));
    for child in children.iter() {
        if let Some(child_col) = child.follow_ptr(FLD_COLLECTION, Some(TYPE_COLLECTION)) {
            walk_blend_collection(
                &child_col,
                combined_mask,
                visited,
                offset_to_addr,
                registry,
                obj_masks,
            );
        }
    }
}

/// Remaps raw Blender `(def_nr, weight)` lists onto normalized 8-influence `MeshSkinInfluence3D` records.
///
/// # Arguments
///
/// - `&BlendExtractedMesh` - Extracted mesh with corner-to-source-vertex mapping and raw weights.
/// - `&[String]` - Ordered Blender vertex group names (`Object.defbase`).
/// - `&HashMap<String, u16>` - Armature bone name to joint index lookup.
///
/// # Returns
///
/// - `Vec<MeshSkinInfluence3D>` - Normalized per-vertex skin influences aligned with `mesh.vertices`.
fn build_skin_influences(
    extracted: &BlendExtractedMesh,
    vertex_groups: &[String],
    bone_name_to_joint: &HashMap<String, u16>,
) -> Vec<MeshSkinInfluence3D> {
    let raw_weights: &[Vec<(u32, f32)>] = extracted.get_raw_deform_weights();
    if raw_weights.is_empty() {
        return Vec::new();
    }
    let corners: &[u32] = extracted.get_corner_to_src_vert();
    let mut out: Vec<MeshSkinInfluence3D> = Vec::with_capacity(corners.len());
    for &src_v in corners.iter() {
        let mut mapped: Vec<(u16, f32)> = Vec::new();
        if let Some(pairs) = raw_weights.get(src_v as usize) {
            for &(def_nr, weight) in pairs.iter() {
                let fallback_joint: Option<u16> =
                    if vertex_groups.is_empty() && (def_nr as usize) < bone_name_to_joint.len() {
                        Some(def_nr as u16)
                    } else {
                        None
                    };
                let joint_opt: Option<u16> = vertex_groups
                    .get(def_nr as usize)
                    .and_then(|vg: &String| bone_name_to_joint.get(vg).copied())
                    .or(fallback_joint);
                if let Some(j_idx) = joint_opt
                    && weight > 0.0
                {
                    mapped.push((j_idx, weight));
                }
            }
        }
        mapped.sort_by(|a: &(u16, f32), b: &(u16, f32)| b.1.total_cmp(&a.1));
        mapped.truncate(8);
        let mut joints_0: [u16; 4] = [0; 4];
        let mut weights_0: [f32; 4] = [0.0; 4];
        let mut joints_1: [u16; 4] = [0; 4];
        let mut weights_1: [f32; 4] = [0.0; 4];
        let mut sum_w: f32 = 0.0;
        for (slot, &(j_idx, w_val)) in mapped.iter().enumerate() {
            sum_w += w_val;
            if slot < 4 {
                joints_0[slot] = j_idx;
                weights_0[slot] = w_val;
            } else {
                joints_1[slot - 4] = j_idx;
                weights_1[slot - 4] = w_val;
            }
        }
        if sum_w > 1e-6 {
            let inv_w: f32 = 1.0 / sum_w;
            for lane in 0..4 {
                weights_0[lane] *= inv_w;
                weights_1[lane] *= inv_w;
            }
        } else {
            weights_0[0] = 1.0;
        }
        out.push(MeshSkinInfluence3D::new(
            joints_0, weights_0, joints_1, weights_1,
        ));
    }
    out
}

/// Parses one Blender `FCurve` view into a `BlendParsedFCurve` converting frame numbers to seconds.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
/// - `&BlendStructView<'_>` - `FCurve` struct view.
/// - `f32` - Scene frames-per-second rate.
///
/// # Returns
///
/// - `Option<BlendParsedFCurve>` - Parsed FCurve if non-empty with valid RNA path.
fn parse_single_fcurve(
    archive: &BlendArchiveView<'_>,
    fc_view: &BlendStructView<'_>,
    fps: f32,
) -> Option<BlendParsedFCurve> {
    let rna_path: String = fc_view.read_cstr(FLD_RNA_PATH)?;
    if rna_path.is_empty() {
        return None;
    }
    let array_index: usize = fc_view.read_i32(FLD_ARRAY_INDEX).unwrap_or(0).max(0) as usize;
    let totvert: usize = fc_view.read_i32(FLD_TOTVERT).unwrap_or(0).max(0) as usize;
    let bezt_ptr: u64 = fc_view.read_ptr(FLD_BEZT).unwrap_or(0);
    let bezt_block: &BlendFileBlock = archive.block_by_address(bezt_ptr)?;
    let count: usize = if totvert > 0 {
        totvert.min(bezt_block.get_count().max(totvert))
    } else {
        bezt_block.get_count()
    };
    let mut keyframes: Vec<(f32, f32)> = Vec::with_capacity(count);
    let inv_fps: f32 = 1.0 / fps.max(1.0);
    for idx in 0..count {
        let Some(bt_view) = archive.block_struct_view(bezt_block, Some(TYPE_BEZ_TRIPLE), idx)
        else {
            break;
        };
        if let Some(vec_vals) = bt_view.read_f32_array("vec")
            && vec_vals.len() >= 6
        {
            let frame: f32 = vec_vals[3];
            let value: f32 = vec_vals[4];
            keyframes.push((frame * inv_fps, value));
        }
    }
    if keyframes.is_empty() {
        return None;
    }
    keyframes.sort_by(|a: &(f32, f32), b: &(f32, f32)| a.0.total_cmp(&b.0));
    Some(BlendParsedFCurve {
        rna_path,
        array_index,
        keyframes,
    })
}

/// Samples a sorted keyframe slice `(time, value)` linearly at `time_sec`.
///
/// # Arguments
///
/// - `&[(f32, f32)]` - Sorted `(time_sec, value)` keyframes.
/// - `f32` - Query timestamp in seconds.
/// - `f32` - Default fallback value when slice is empty.
///
/// # Returns
///
/// - `f32` - Sampled scalar value.
#[must_use]
fn sample_fcurve_linear(kfs: &[(f32, f32)], time_sec: f32, default_val: f32) -> f32 {
    if kfs.is_empty() {
        return default_val;
    }
    if time_sec <= kfs[0].0 || kfs.len() == 1 {
        return kfs[0].1;
    }
    let last_idx: usize = kfs.len() - 1;
    if time_sec >= kfs[last_idx].0 {
        return kfs[last_idx].1;
    }
    for idx in 0..last_idx {
        let (t0, v0): (f32, f32) = kfs[idx];
        let (t1, v1): (f32, f32) = kfs[idx + 1];
        if time_sec >= t0 && time_sec <= t1 {
            let span: f32 = (t1 - t0).max(1e-6);
            let alpha: f32 = ((time_sec - t0) / span).clamp(0.0, 1.0);
            return v0 + (v1 - v0) * alpha;
        }
    }
    kfs[last_idx].1
}

/// Looks up `lane_idx` in a grouped list of `BlendLaneTrack` items and samples it linearly at `time_sec`.
///
/// # Arguments
///
/// - `&[BlendLaneTrack]` - Grouped FCurve channel tracks.
/// - `usize` - Target array lane index (`0..=3`).
/// - `f32` - Query timestamp in seconds.
/// - `f32` - Fallback value when the lane is absent.
///
/// # Returns
///
/// - `f32` - Sampled scalar lane value.
#[must_use]
fn sample_fcurve_lane(
    lanes: &[BlendLaneTrack],
    lane_idx: usize,
    time_sec: f32,
    default_val: f32,
) -> f32 {
    lanes
        .iter()
        .find(|track: &&BlendLaneTrack| track.lane == lane_idx)
        .map(|track: &BlendLaneTrack| sample_fcurve_linear(&track.keyframes, time_sec, default_val))
        .unwrap_or(default_val)
}

/// Collects all `FCurve`s from both legacy `bAction.curves` and Blender 4.4+/5.x Layered Action channelbags.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
/// - `&BlendStructView<'_>` - `bAction` struct view.
/// - `f32` - Scene frames-per-second rate.
///
/// # Returns
///
/// - `Vec<BlendParsedFCurve>` - All extracted FCurves belonging to this action.
fn collect_action_fcurves(
    archive: &BlendArchiveView<'_>,
    action_view: &BlendStructView<'_>,
    fps: f32,
) -> Vec<BlendParsedFCurve> {
    let mut parsed: Vec<BlendParsedFCurve> = Vec::new();
    let legacy_curves: Vec<BlendStructView<'_>> =
        action_view.follow_list_base(FLD_CURVES, Some(TYPE_FCURVE));
    for fc in legacy_curves.iter() {
        if let Some(curve) = parse_single_fcurve(archive, fc, fps) {
            parsed.push(curve);
        }
    }
    let layer_num: usize = action_view
        .read_i32(FLD_LAYER_ARRAY_NUM)
        .unwrap_or(0)
        .max(0) as usize;
    let layers_ptr: u64 = action_view.read_ptr(FLD_LAYERS).unwrap_or(0);
    if layer_num > 0 && layers_ptr != 0 {
        let layer_ptrs: Vec<u64> = archive.read_ptr_array_at(layers_ptr, layer_num);
        for l_ptr in layer_ptrs {
            let Some(layer_view) = archive.resolve_struct_at(l_ptr, Some(TYPE_ACTION_LAYER)) else {
                continue;
            };
            let strip_num: usize =
                layer_view.read_i32(FLD_STRIP_ARRAY_NUM).unwrap_or(0).max(0) as usize;
            let strips_ptr: u64 = layer_view.read_ptr(FLD_STRIPS).unwrap_or(0);
            let strip_ptrs: Vec<u64> = archive.read_ptr_array_at(strips_ptr, strip_num);
            for s_ptr in strip_ptrs {
                let Some(strip_view) = archive.resolve_struct_at(s_ptr, Some(TYPE_ACTION_STRIP))
                else {
                    continue;
                };
                let cb_num: usize = strip_view
                    .read_i32(FLD_CHANNELBAG_ARRAY_NUM)
                    .unwrap_or(0)
                    .max(0) as usize;
                let cbs_ptr: u64 = strip_view.read_ptr(FLD_CHANNELBAGS).unwrap_or(0);
                let cb_ptrs: Vec<u64> = archive.read_ptr_array_at(cbs_ptr, cb_num);
                for cb_ptr in cb_ptrs {
                    let Some(cb_view) =
                        archive.resolve_struct_at(cb_ptr, Some(TYPE_ACTION_CHANNELBAG))
                    else {
                        continue;
                    };
                    let fc_num: usize =
                        cb_view.read_i32(FLD_FCURVE_ARRAY_NUM).unwrap_or(0).max(0) as usize;
                    let fcs_ptr: u64 = cb_view.read_ptr(FLD_FCURVES).unwrap_or(0);
                    let fc_ptrs: Vec<u64> = archive.read_ptr_array_at(fcs_ptr, fc_num);
                    for fc_ptr in fc_ptrs {
                        if let Some(fc_view) = archive.resolve_struct_at(fc_ptr, Some(TYPE_FCURVE))
                            && let Some(curve) = parse_single_fcurve(archive, &fc_view, fps)
                        {
                            parsed.push(curve);
                        }
                    }
                }
            }
        }
    }
    parsed
}

/// Extracts `bAction` (`AC`) animation clips (legacy FCurves and 4.4+/5.x Layered Actions) bound to scene objects, bones, and shape keys.
///
/// # Arguments
///
/// - `&BlendArchiveView<'_>` - Indexed `.blend` archive view.
/// - `f32` - Scene FPS.
/// - `&HashMap<u64, u32>` - Map from `Action` `old_address` to owning object node index.
/// - `&HashMap<String, u32>` - Global map from bone name to joint node index.
/// - `&HashMap<String, (u32, usize, usize)>` - Map from shape key name to `(node_id, morph_index, total_morphs)`.
/// - `u32` - Fallback target node index when an action is unlinked.
///
/// # Returns
///
/// - `Vec<ImportedAnimationClip3D>` - Converted animation clips in Engine Y-up space.
fn extract_blend_animations(
    archive: &BlendArchiveView<'_>,
    fps: f32,
    action_to_node: &HashMap<u64, u32>,
    all_bones_to_node: &HashMap<String, u32>,
    shape_key_to_target: &HashMap<String, (u32, usize, usize)>,
    fallback_node: u32,
) -> Vec<ImportedAnimationClip3D> {
    let mut clips: Vec<ImportedAnimationClip3D> = Vec::new();
    for block in archive.get_blocks().iter() {
        if block.get_kind() != BlendBlockKind::Action {
            continue;
        }
        let Some(action_view) = archive.block_struct_view(block, None, 0) else {
            continue;
        };
        let clip_name: String = action_view
            .id_name()
            .unwrap_or_else(|| format!("Action_{}", clips.len()));
        let fcurves: Vec<BlendParsedFCurve> = collect_action_fcurves(archive, &action_view, fps);
        if fcurves.is_empty() {
            continue;
        }
        let owner_node: u32 = action_to_node
            .get(&block.get_old_address())
            .copied()
            .unwrap_or(fallback_node);
        let mut grouped: HashMap<(u32, u8), Vec<BlendLaneTrack>> = HashMap::new();
        let mut morph_grouped: HashMap<(u32, usize), Vec<BlendLaneTrack>> = HashMap::new();
        for fc in fcurves {
            let path: &str = fc.get_rna_path();
            if let Some(after_bone) = path.strip_prefix(RNA_POSE_BONES_PREFIX)
                && let Some(split_pos) = after_bone.find(RNA_BRACKET_DOT)
            {
                let bone_name: &str = &after_bone[..split_pos];
                let prop: &str = &after_bone[(split_pos + RNA_BRACKET_DOT.len())..];
                if let Some(&bone_node) = all_bones_to_node.get(bone_name) {
                    let kind_tag: Option<u8> = match prop {
                        RNA_LOCATION => Some(0),
                        RNA_ROTATION_QUAT => Some(1),
                        RNA_ROTATION_EULER => Some(2),
                        RNA_SCALE => Some(3),
                        _ => None,
                    };
                    if let Some(tag) = kind_tag {
                        grouped
                            .entry((bone_node, tag))
                            .or_default()
                            .push(BlendLaneTrack {
                                lane: fc.get_array_index(),
                                keyframes: fc.get_keyframes().clone(),
                            });
                    }
                }
            } else if let Some(after_kb) = path.strip_prefix(RNA_KEY_BLOCKS_PREFIX)
                && let Some(split_pos) = after_kb.find(RNA_BRACKET_DOT)
            {
                let kb_name: &str = &after_kb[..split_pos];
                if let Some(&(target_node, morph_idx, total_morphs)) =
                    shape_key_to_target.get(kb_name)
                {
                    morph_grouped
                        .entry((target_node, total_morphs))
                        .or_default()
                        .push(BlendLaneTrack {
                            lane: morph_idx,
                            keyframes: fc.get_keyframes().clone(),
                        });
                }
            } else {
                let kind_tag: Option<u8> = match path {
                    RNA_LOCATION => Some(0),
                    RNA_ROTATION_QUAT => Some(1),
                    RNA_ROTATION_EULER => Some(2),
                    RNA_SCALE => Some(3),
                    _ => None,
                };
                if let Some(tag) = kind_tag {
                    grouped
                        .entry((owner_node, tag))
                        .or_default()
                        .push(BlendLaneTrack {
                            lane: fc.get_array_index(),
                            keyframes: fc.get_keyframes().clone(),
                        });
                }
            }
        }
        let mut samplers: Vec<ImportedAnimationSampler3D> = Vec::new();
        let mut channels: Vec<ImportedAnimationChannel3D> = Vec::new();
        let mut duration_secs: f32 = 0.0;
        let mut sorted_keys: Vec<(u32, u8)> = grouped.keys().copied().collect();
        sorted_keys.sort();
        for key in sorted_keys {
            let (target_node, tag): (u32, u8) = key;
            let Some(lanes) = grouped.get(&key) else {
                continue;
            };
            let mut times: Vec<f32> = Vec::new();
            for track in lanes.iter() {
                for &(t, _) in track.keyframes.iter() {
                    times.push(t);
                    if t > duration_secs {
                        duration_secs = t;
                    }
                }
            }
            times.sort_by(|a: &f32, b: &f32| a.total_cmp(b));
            times.dedup_by(|a: &mut f32, b: &mut f32| (*a - *b).abs() < 1e-5);
            if times.is_empty() {
                continue;
            }
            let (anim_path, stride, values): (GltfAnimationPath, usize, Vec<f32>) = match tag {
                0 => {
                    let mut vals: Vec<f32> = Vec::with_capacity(times.len() * 3);
                    for &t in times.iter() {
                        let v: Vec3 = Vec3::new(
                            sample_fcurve_lane(lanes, 0, t, 0.0),
                            sample_fcurve_lane(lanes, 1, t, 0.0),
                            sample_fcurve_lane(lanes, 2, t, 0.0),
                        )
                        .blender_z_up_to_y_up();
                        vals.extend_from_slice(&v.to_array());
                    }
                    (GltfAnimationPath::Translation, 3, vals)
                }
                1 => {
                    let mut vals: Vec<f32> = Vec::with_capacity(times.len() * 4);
                    for &t in times.iter() {
                        let qw: f32 = sample_fcurve_lane(lanes, 0, t, 1.0);
                        let qx: f32 = sample_fcurve_lane(lanes, 1, t, 0.0);
                        let qy: f32 = sample_fcurve_lane(lanes, 2, t, 0.0);
                        let qz: f32 = sample_fcurve_lane(lanes, 3, t, 0.0);
                        let q_euv: Quat = Quat::from_xyzw(qx, qy, qz, qw)
                            .normalize()
                            .blender_z_up_to_y_up();
                        vals.extend_from_slice(&q_euv.to_array());
                    }
                    (GltfAnimationPath::Rotation, 4, vals)
                }
                2 => {
                    let mut vals: Vec<f32> = Vec::with_capacity(times.len() * 4);
                    for &t in times.iter() {
                        let q_blend: Quat = blend_euler_xyz_to_quat([
                            sample_fcurve_lane(lanes, 0, t, 0.0),
                            sample_fcurve_lane(lanes, 1, t, 0.0),
                            sample_fcurve_lane(lanes, 2, t, 0.0),
                        ]);
                        let q_euv: Quat = q_blend.blender_z_up_to_y_up();
                        vals.extend_from_slice(&q_euv.to_array());
                    }
                    (GltfAnimationPath::Rotation, 4, vals)
                }
                _ => {
                    let mut vals: Vec<f32> = Vec::with_capacity(times.len() * 3);
                    for &t in times.iter() {
                        let sx: f32 = sample_fcurve_lane(lanes, 0, t, 1.0);
                        let sy: f32 = sample_fcurve_lane(lanes, 1, t, 1.0);
                        let sz: f32 = sample_fcurve_lane(lanes, 2, t, 1.0);
                        vals.extend_from_slice(&[sx, sz, sy]);
                    }
                    (GltfAnimationPath::Scale, 3, vals)
                }
            };
            let sampler_index: usize = samplers.len();
            samplers.push(ImportedAnimationSampler3D {
                timestamps: times,
                values,
                value_stride: stride,
                interpolation: GltfInterpolationMode::Linear,
            });
            channels.push(ImportedAnimationChannel3D::new(
                target_node,
                anim_path,
                sampler_index,
            ));
        }
        let mut sorted_morph_keys: Vec<(u32, usize)> = morph_grouped.keys().copied().collect();
        sorted_morph_keys.sort();
        for key in sorted_morph_keys {
            let (target_node, total_morphs): (u32, usize) = key;
            let Some(lanes) = morph_grouped.get(&key) else {
                continue;
            };
            let mut times: Vec<f32> = Vec::new();
            for track in lanes.iter() {
                for &(t, _) in track.keyframes.iter() {
                    times.push(t);
                    if t > duration_secs {
                        duration_secs = t;
                    }
                }
            }
            times.sort_by(|a: &f32, b: &f32| a.total_cmp(b));
            times.dedup_by(|a: &mut f32, b: &mut f32| (*a - *b).abs() < 1e-5);
            if times.is_empty() || total_morphs == 0 {
                continue;
            }
            let mut vals: Vec<f32> = Vec::with_capacity(times.len() * total_morphs);
            for &t in times.iter() {
                for m_idx in 0..total_morphs {
                    let w: f32 = sample_fcurve_lane(lanes, m_idx, t, 0.0);
                    vals.push(w);
                }
            }
            let sampler_index: usize = samplers.len();
            samplers.push(ImportedAnimationSampler3D {
                timestamps: times,
                values: vals,
                value_stride: total_morphs,
                interpolation: GltfInterpolationMode::Linear,
            });
            channels.push(ImportedAnimationChannel3D::new(
                target_node,
                GltfAnimationPath::MorphWeights,
                sampler_index,
            ));
        }
        if !channels.is_empty() {
            clips.push(ImportedAnimationClip3D {
                name: clip_name,
                duration_secs,
                samplers,
                channels,
            });
        }
    }
    clips
}

/// Parses a pure-Rust Blender 3.x/4.x/5.x `.blend` buffer directly into an `ImportedScene3D` without invoking an external Blender binary.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.blend` binary buffer (uncompressed, gzip, or Zstd single/multi-frame archive).
///
/// # Returns
///
/// - `Result<ImportedScene3D, String>` - Imported 3D scene bundle or structured `.blend` parse error.
pub(crate) fn parse_blend_bytes(bytes: &[u8]) -> Result<ImportedScene3D, String> {
    if bytes.is_empty() {
        return Err(ERR_BLEND_SCENE_EMPTY.to_string());
    }
    let compression: BlendCompression = detect_blend_compression(bytes);
    let owned_decompressed: Vec<u8>;
    let data: &[u8] = match compression {
        BlendCompression::None => bytes,
        BlendCompression::Gzip => {
            owned_decompressed = inflate_gzip(bytes)?;
            &owned_decompressed
        }
        BlendCompression::Zstd => {
            owned_decompressed = decompress_zstd_frame(bytes)?;
            &owned_decompressed
        }
    };
    let archive: BlendArchiveView<'_> = BlendArchiveView::parse(data)?;
    let hdr: BlendHeader = archive.get_header();
    let generator: String = format!(
        "Blender {}.{}",
        hdr.get_version_major(),
        hdr.get_version_minor()
    );
    let mut offset_to_addr: HashMap<usize, u64> =
        HashMap::with_capacity(archive.get_blocks().len());
    for block in archive.get_blocks().iter() {
        if block.get_old_address() != 0 {
            let _: Option<u64> =
                offset_to_addr.insert(block.get_payload_start(), block.get_old_address());
        }
    }
    let (mut textures, image_to_tex): (Vec<Texture2D3D>, HashMap<u64, u32>) =
        extract_blend_images(&archive);
    let (materials, mat_addr_map): (Vec<PrincipledMaterial3D>, HashMap<u64, u32>) =
        extract_blend_materials(&archive, &offset_to_addr, &image_to_tex, &mut textures);
    let (cameras, cam_addr_map): (Vec<ImportedCamera3D>, HashMap<u64, u32>) =
        extract_blend_cameras(&archive);
    let (lights, light_addr_map): (Vec<ImportedLight3D>, HashMap<u64, u32>) =
        extract_blend_lights(&archive);
    let (mut extracted_meshes, mesh_addr_map): (Vec<BlendExtractedMesh>, HashMap<u64, u32>) =
        extract_blend_meshes(&archive, &materials, &mat_addr_map);
    let mut scene_name: String = DEFAULT_BLEND_SCENE_NAME.to_string();
    let mut fps: f32 = BLEND_DEFAULT_FPS;
    let mut scene_graph: SceneGraph3D = SceneGraph3D::default();
    let mut obj_collection_masks: HashMap<u64, u64> = HashMap::new();
    let mut visited_cols: HashSet<u64> = HashSet::new();
    for block in archive.get_blocks().iter() {
        if block.get_kind() == BlendBlockKind::Scene
            && let Some(sc_view) = archive.block_struct_view(block, None, 0)
        {
            if let Some(name) = sc_view.id_name() {
                scene_name = name;
            }
            if let Some(render_data) = sc_view.read_embedded("r") {
                let frs: i32 = render_data
                    .read_i32("frs")
                    .or_else(|| render_data.read_i32(FLD_FRS_SEC))
                    .unwrap_or(24);
                if frs > 0 {
                    fps = frs as f32;
                }
            }
            if let Some(master_col) =
                sc_view.follow_ptr(FLD_MASTER_COLLECTION, Some(TYPE_COLLECTION))
            {
                walk_blend_collection(
                    &master_col,
                    1u64,
                    &mut visited_cols,
                    &offset_to_addr,
                    scene_graph.get_mut_collections(),
                    &mut obj_collection_masks,
                );
            }
        }
    }
    for block in archive.get_blocks().iter() {
        if block.get_kind() == BlendBlockKind::Collection
            && !visited_cols.contains(&block.get_old_address())
            && let Some(col_view) = archive.block_struct_view(block, None, 0)
        {
            walk_blend_collection(
                &col_view,
                1u64,
                &mut visited_cols,
                &offset_to_addr,
                scene_graph.get_mut_collections(),
                &mut obj_collection_masks,
            );
        }
    }
    let mut objects: Vec<BlendObjectStage> = Vec::new();
    let mut ob_addr_to_stage: HashMap<u64, usize> = HashMap::new();
    for block in archive.get_blocks().iter() {
        if block.get_kind() != BlendBlockKind::Object {
            continue;
        }
        let Some(ob_view) = archive.block_struct_view(block, None, 0) else {
            continue;
        };
        let ob_name: String = ob_view
            .id_name()
            .unwrap_or_else(|| format!("Object_{}", objects.len()));
        let ob_type: i32 = ob_view.read_i32(FLD_TYPE).unwrap_or(0);
        let parent_addr: u64 = ob_view.read_ptr(FLD_PARENT).unwrap_or(0);
        let data_addr: u64 = ob_view.read_ptr(FLD_DATA).unwrap_or(0);
        let world_mat_blend: Mat4 = read_blend_mat4(&ob_view, FLD_OBMAT).unwrap_or_else(|| {
            let loc: Vec<f32> = ob_view
                .read_f32_array("loc")
                .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
            let rot: Vec<f32> = ob_view
                .read_f32_array("rot")
                .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
            let scale: Vec<f32> = ob_view
                .read_f32_array(FLD_SCALE)
                .or_else(|| ob_view.read_f32_array(FLD_SIZE))
                .unwrap_or_else(|| vec![1.0, 1.0, 1.0]);
            let quat_arr: Option<Vec<f32>> = ob_view.read_f32_array(FLD_QUAT);
            let t_vec: Vec3 = if loc.len() >= 3 {
                Vec3::new(loc[0], loc[1], loc[2])
            } else {
                Vec3::zero()
            };
            let s_vec: Vec3 = if scale.len() >= 3 {
                let sx: f32 = if scale[0].abs() < 1e-6 { 1.0 } else { scale[0] };
                let sy: f32 = if scale[1].abs() < 1e-6 { 1.0 } else { scale[1] };
                let sz: f32 = if scale[2].abs() < 1e-6 { 1.0 } else { scale[2] };
                Vec3::new(sx, sy, sz)
            } else {
                Vec3::splat(1.0)
            };
            let q_rot: Quat = if let Some(qa) = quat_arr
                && qa.len() >= 4
                && (qa[0] * qa[0] + qa[1] * qa[1] + qa[2] * qa[2] + qa[3] * qa[3]) > 0.01
                && (rot.len() < 3 || (rot[0].abs() + rot[1].abs() + rot[2].abs()) < 1e-6)
            {
                Quat::from_xyzw(qa[1], qa[2], qa[3], qa[0]).normalize()
            } else if rot.len() >= 3 {
                blend_euler_xyz_to_quat([rot[0], rot[1], rot[2]])
            } else {
                Quat::identity()
            };
            Mat4::from_trs_quat(t_vec, q_rot, s_vec)
        });
        let restrict_flag: i32 = ob_view.read_i32(FLD_RESTRICTFLAG).unwrap_or(0);
        let vis_flag: i32 = ob_view.read_i32(FLD_VISIBILITY_FLAG).unwrap_or(0);
        let visible: bool = (restrict_flag & 1) == 0 && (vis_flag & 1) == 0;
        let mut vertex_groups: Vec<String> = ob_view
            .follow_list_base(FLD_DEFBASE, Some(TYPE_DEFORM_GROUP))
            .iter()
            .filter_map(|dg: &BlendStructView<'_>| dg.read_cstr(SDNA_FIELD_NAME))
            .collect();
        if vertex_groups.is_empty()
            && data_addr != 0
            && let Some(data_view) = archive.resolve_struct_at(data_addr, None)
        {
            vertex_groups = data_view
                .follow_list_base(FLD_VGROUP_NAMES, Some(TYPE_DEFORM_GROUP))
                .iter()
                .filter_map(|dg: &BlendStructView<'_>| dg.read_cstr(SDNA_FIELD_NAME))
                .collect();
        }
        let action_addr: u64 = ob_view
            .follow_ptr("adt", Some(TYPE_ANIM_DATA))
            .and_then(|adt: BlendStructView<'_>| adt.read_ptr(FLD_ACTION))
            .unwrap_or(0);
        let stage_idx: usize = objects.len();
        let _: Option<usize> = ob_addr_to_stage.insert(block.get_old_address(), stage_idx);
        objects.push(BlendObjectStage {
            old_address: block.get_old_address(),
            name: ob_name,
            ob_type,
            parent_addr,
            data_addr,
            world_mat_blend,
            visible,
            vertex_groups,
            action_addr,
        });
    }
    let mut ob_addr_to_node: HashMap<u64, u32> = HashMap::with_capacity(objects.len());
    for stage in objects.iter() {
        let mut node: SceneNode3D = SceneNode3D::from_name(stage.get_name(), None);
        node.set_visible(stage.get_visible());
        let col_mask: u64 = obj_collection_masks
            .get(&stage.get_old_address())
            .copied()
            .unwrap_or(1u64);
        node.set_collection_mask(col_mask);
        let node_id: u32 = scene_graph.add_node(node);
        let _: Option<u32> = ob_addr_to_node.insert(stage.get_old_address(), node_id);
    }
    let mut skins: Vec<ImportedSkin3D> = Vec::new();
    let mut armature_addr_to_extracted: HashMap<u64, BlendExtractedArmature> = HashMap::new();
    let mut all_bones_to_node: HashMap<String, u32> = HashMap::new();
    for block in archive.get_blocks().iter() {
        if block.get_kind() != BlendBlockKind::Armature {
            continue;
        }
        let Some(arm_view) = archive.block_struct_view(block, None, 0) else {
            continue;
        };
        let arm_name: String = arm_view
            .id_name()
            .unwrap_or_else(|| format!("Armature_{}", skins.len()));
        let owner_node: Option<u32> = objects
            .iter()
            .find(|st: &&BlendObjectStage| st.get_data_addr() == block.get_old_address())
            .and_then(|st: &BlendObjectStage| ob_addr_to_node.get(&st.get_old_address()).copied());
        let mut acc: BlendArmatureAccumulator = BlendArmatureAccumulator::default();
        let root_bones: Vec<BlendStructView<'_>> =
            arm_view.follow_list_base(FLD_BONEBASE, Some(TYPE_BONE));
        for root_bone in root_bones.iter() {
            walk_blend_bone(
                root_bone,
                owner_node,
                Mat4::identity(),
                &mut scene_graph,
                &mut acc,
            );
        }
        if !acc.joints.is_empty() {
            for (b_name, &b_node) in acc.bone_name_to_node.iter() {
                let _: Option<u32> = all_bones_to_node.insert(b_name.clone(), b_node);
            }
            let skin_index: u32 = skins.len() as u32;
            let skeleton_root: Option<u32> = owner_node.or_else(|| acc.joints.first().copied());
            skins.push(ImportedSkin3D {
                name: arm_name,
                joints: acc.joints,
                skeleton_root,
                inverse_bind_matrices: acc.inverse_bind_matrices,
            });
            let _: Option<BlendExtractedArmature> = armature_addr_to_extracted.insert(
                block.get_old_address(),
                BlendExtractedArmature {
                    skin_index,
                    bone_name_to_joint: acc.bone_name_to_joint,
                },
            );
        }
    }
    let mut action_to_node: HashMap<u64, u32> = HashMap::new();
    let mut shape_key_to_target: HashMap<String, (u32, usize, usize)> = HashMap::new();
    let c_to_y: Mat4 = Mat4::blender_z_up_to_y_up();
    for stage in objects.iter() {
        let Some(&node_id) = ob_addr_to_node.get(&stage.get_old_address()) else {
            continue;
        };
        if stage.get_action_addr() != 0 {
            let _: Option<u32> = action_to_node.insert(stage.get_action_addr(), node_id);
        }
        let parent_node: Option<u32> = ob_addr_to_node.get(&stage.get_parent_addr()).copied();
        let is_cam_or_light: bool = stage.get_ob_type() == BLEND_OB_TYPE_CAMERA
            || stage.get_ob_type() == BLEND_OB_TYPE_LAMP
            || cam_addr_map.contains_key(&stage.get_data_addr())
            || light_addr_map.contains_key(&stage.get_data_addr());
        let world_euv: Mat4 = if is_cam_or_light {
            c_to_y.mul(stage.get_world_mat_blend())
        } else {
            blend_mat4_to_y_up(stage.get_world_mat_blend())
        };
        let local_euv: Mat4 = if let Some(&p_stage_idx) =
            ob_addr_to_stage.get(&stage.get_parent_addr())
        {
            let p_world_euv: Mat4 = blend_mat4_to_y_up(objects[p_stage_idx].get_world_mat_blend());
            p_world_euv
                .inverse()
                .map(|inv_p: Mat4| inv_p.mul(world_euv))
                .unwrap_or(world_euv)
        } else {
            world_euv
        };
        let (local_t, local_r, local_s): (Vec3, Quat, Vec3) = local_euv.decompose_trs();
        let mesh_id: Option<u32> = mesh_addr_map.get(&stage.get_data_addr()).copied();
        let camera_id: Option<u32> = cam_addr_map.get(&stage.get_data_addr()).copied();
        let light_id: Option<u32> = light_addr_map.get(&stage.get_data_addr()).copied();
        let mut skin_id: Option<u32> = None;
        if let Some(m_idx) = mesh_id {
            let parent_arm: Option<&BlendExtractedArmature> = ob_addr_to_stage
                .get(&stage.get_parent_addr())
                .and_then(|&p_idx: &usize| {
                    armature_addr_to_extracted.get(&objects[p_idx].get_data_addr())
                })
                .or_else(|| {
                    if armature_addr_to_extracted.len() == 1
                        && !extracted_meshes[m_idx as usize]
                            .get_raw_deform_weights()
                            .is_empty()
                    {
                        armature_addr_to_extracted.values().next()
                    } else {
                        None
                    }
                });
            if let Some(arm_info) = parent_arm {
                let influences: Vec<MeshSkinInfluence3D> = build_skin_influences(
                    &extracted_meshes[m_idx as usize],
                    stage.get_vertex_groups(),
                    arm_info.get_bone_name_to_joint(),
                );
                if !influences.is_empty() {
                    let mut updated_mesh: Mesh3D =
                        extracted_meshes[m_idx as usize].get_mesh().clone();
                    updated_mesh.set_skin_influences(influences);
                    let _: &mut BlendExtractedMesh =
                        extracted_meshes[m_idx as usize].set_mesh(updated_mesh);
                    skin_id = Some(arm_info.get_skin_index());
                }
            }
            let sk_names: Vec<String> = extracted_meshes[m_idx as usize]
                .get_shape_key_names()
                .clone();
            let sk_weights: Vec<f32> = extracted_meshes[m_idx as usize]
                .get_shape_key_weights()
                .clone();
            let total_morphs: usize = sk_names.len();
            for (k_i, k_name) in sk_names.into_iter().enumerate() {
                let _: Option<(u32, usize, usize)> =
                    shape_key_to_target.insert(k_name, (node_id, k_i, total_morphs));
            }
            if !sk_weights.is_empty() {
                scene_graph.attach_morph_weights(node_id, &sk_weights);
            }
        }
        if let Some(node) = scene_graph.get_mut_nodes().get_mut(node_id as usize) {
            node.set_parent(parent_node);
            node.set_local_translation(local_t);
            node.set_local_rotation(local_r);
            node.set_local_scale(local_s);
            node.set_mesh_id(mesh_id);
            node.set_skin_id(skin_id);
            node.set_camera_id(camera_id);
            node.set_light_id(light_id);
        }
        scene_graph.set_topology_dirty(true);
    }
    if objects.is_empty() && !extracted_meshes.is_empty() {
        for (m_idx, ext_mesh) in extracted_meshes.iter().enumerate() {
            let mut node: SceneNode3D =
                SceneNode3D::from_name(ext_mesh.get_mesh().get_name(), None);
            node.set_mesh_id(Some(m_idx as u32));
            let _: u32 = scene_graph.add_node(node);
        }
    }
    let _: usize = scene_graph.propagate_world_matrices();
    let fallback_node: u32 = 0;
    let animations: Vec<ImportedAnimationClip3D> = extract_blend_animations(
        &archive,
        fps,
        &action_to_node,
        &all_bones_to_node,
        &shape_key_to_target,
        fallback_node,
    );
    let meshes: Vec<Mesh3D> = extracted_meshes
        .into_iter()
        .map(|ext: BlendExtractedMesh| ext.mesh)
        .collect();
    Ok(ImportedScene3D {
        name: scene_name,
        generator,
        scene_graph,
        meshes,
        materials,
        textures,
        skins,
        animations,
        cameras,
        lights,
    })
}
