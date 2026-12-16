use super::*;

fn wrap_deflate_stored(raw: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut pos: usize = 0;
    loop {
        let rem: usize = raw.len().saturating_sub(pos);
        let chunk_len: usize = rem.min(65535);
        let is_final: u8 = if pos + chunk_len >= raw.len() { 1 } else { 0 };
        out.push(is_final);
        let len_u16: u16 = chunk_len as u16;
        let nlen_u16: u16 = !len_u16;
        out.extend_from_slice(&len_u16.to_le_bytes());
        out.extend_from_slice(&nlen_u16.to_le_bytes());
        out.extend_from_slice(&raw[pos..pos + chunk_len]);
        pos += chunk_len;
        if is_final == 1 {
            break;
        }
    }
    out
}

fn wrap_zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(raw.len() + 16);
    out.push(0x78);
    out.push(0x01);
    out.extend_from_slice(&wrap_deflate_stored(raw));
    out.extend_from_slice(&compute_adler32(raw).to_be_bytes());
    out
}

fn wrap_gzip_stored(raw: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(raw.len() + 24);
    out.extend_from_slice(&[0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xff]);
    out.extend_from_slice(&wrap_deflate_stored(raw));
    out.extend_from_slice(&compute_crc32(raw).to_le_bytes());
    out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    out
}

fn append_png_chunk(dst: &mut Vec<u8>, chunk_type: &[u8; 4], data: &[u8]) {
    dst.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let crc_start: usize = dst.len();
    dst.extend_from_slice(chunk_type);
    dst.extend_from_slice(data);
    let crc: u32 = compute_crc32(&dst[crc_start..]);
    dst.extend_from_slice(&crc.to_be_bytes());
}

fn build_synthetic_indexed_png() -> Vec<u8> {
    let mut png: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr: Vec<u8> = Vec::with_capacity(13);
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.push(8);
    ihdr.push(3);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    append_png_chunk(&mut png, b"IHDR", &ihdr);
    let plte: [u8; 6] = [255, 10, 20, 30, 220, 40];
    append_png_chunk(&mut png, b"PLTE", &plte);
    let trns: [u8; 2] = [128, 255];
    append_png_chunk(&mut png, b"tRNS", &trns);
    let raw_rows: [u8; 6] = [0, 0, 1, 0, 1, 0];
    let idat: Vec<u8> = wrap_zlib_stored(&raw_rows);
    append_png_chunk(&mut png, b"IDAT", &idat);
    append_png_chunk(&mut png, b"IEND", &[]);
    png
}

fn build_synthetic_16bit_rgba_png() -> Vec<u8> {
    let mut png: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr: Vec<u8> = Vec::with_capacity(13);
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&1u32.to_be_bytes());
    ihdr.push(16);
    ihdr.push(6);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
    append_png_chunk(&mut png, b"IHDR", &ihdr);
    let raw_rows: [u8; 17] = [
        0, 0xc8, 0x00, 0x64, 0x00, 0x32, 0x00, 0xff, 0xff, 0x10, 0x00, 0x90, 0x00, 0xf0, 0x00,
        0x80, 0x00,
    ];
    let idat: Vec<u8> = wrap_zlib_stored(&raw_rows);
    append_png_chunk(&mut png, b"IDAT", &idat);
    append_png_chunk(&mut png, b"IEND", &[]);
    png
}

fn build_synthetic_radiance_hdr() -> Vec<u8> {
    let mut hdr: Vec<u8> = Vec::new();
    hdr.extend_from_slice(b"#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y 2 +X 8\n");
    for row in 0..2u8 {
        hdr.extend_from_slice(&[2, 2, 0, 8]);
        let r_val: u8 = if row == 0 { 160 } else { 200 };
        let g_val: u8 = 128;
        let b_val: u8 = 96;
        let e_val: u8 = 129;
        for ch in [r_val, g_val, b_val, e_val] {
            hdr.push(128 + 8);
            hdr.push(ch);
        }
    }
    hdr
}

fn push_exr_attr(dst: &mut Vec<u8>, name: &[u8], kind: &[u8], payload: &[u8]) {
    dst.extend_from_slice(name);
    dst.push(0);
    dst.extend_from_slice(kind);
    dst.push(0);
    dst.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    dst.extend_from_slice(payload);
}

fn build_synthetic_openexr_half(use_zips: bool) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&[0x76, 0x2f, 0x31, 0x01]);
    out.extend_from_slice(&2u32.to_le_bytes());
    let mut chlist: Vec<u8> = Vec::new();
    for ch_name in [b"B\0", b"G\0", b"R\0"] {
        chlist.extend_from_slice(ch_name);
        chlist.extend_from_slice(&1i32.to_le_bytes());
        chlist.push(0);
        chlist.extend_from_slice(&[0, 0, 0]);
        chlist.extend_from_slice(&1i32.to_le_bytes());
        chlist.extend_from_slice(&1i32.to_le_bytes());
    }
    chlist.push(0);
    push_exr_attr(&mut out, b"channels", b"chlist", &chlist);
    let comp_byte: u8 = if use_zips { 2 } else { 0 };
    push_exr_attr(&mut out, b"compression", b"compression", &[comp_byte]);
    let mut box2i: Vec<u8> = Vec::with_capacity(16);
    box2i.extend_from_slice(&0i32.to_le_bytes());
    box2i.extend_from_slice(&0i32.to_le_bytes());
    box2i.extend_from_slice(&1i32.to_le_bytes());
    box2i.extend_from_slice(&0i32.to_le_bytes());
    push_exr_attr(&mut out, b"dataWindow", b"box2i", &box2i);
    push_exr_attr(&mut out, b"displayWindow", b"box2i", &box2i);
    out.push(0);
    let offset_pos: usize = out.len();
    out.extend_from_slice(&0u64.to_le_bytes());
    let chunk_start: u64 = out.len() as u64;
    out[offset_pos..offset_pos + 8].copy_from_slice(&chunk_start.to_le_bytes());
    let mut raw_scanline: Vec<u8> = Vec::with_capacity(12);
    let b_bits: u16 = DecodedRgbaImage::f32_to_f16_bits(0.5);
    let g_bits: u16 = DecodedRgbaImage::f32_to_f16_bits(1.25);
    let r_bits: u16 = DecodedRgbaImage::f32_to_f16_bits(2.5);
    for bits in [b_bits, b_bits, g_bits, g_bits, r_bits, r_bits] {
        raw_scanline.extend_from_slice(&bits.to_le_bytes());
    }
    let chunk_payload: Vec<u8> = if use_zips {
        let half: usize = raw_scanline.len().div_ceil(2);
        let mut interleaved: Vec<u8> = vec![0u8; raw_scanline.len()];
        for idx in 0..raw_scanline.len() {
            if idx % 2 == 0 {
                interleaved[idx / 2] = raw_scanline[idx];
            } else {
                interleaved[half + idx / 2] = raw_scanline[idx];
            }
        }
        let mut pred: Vec<u8> = interleaved.clone();
        for idx in 1..interleaved.len() {
            let diff: i32 = i32::from(interleaved[idx]) - i32::from(interleaved[idx - 1]) + 128;
            pred[idx] = (diff & 0xff) as u8;
        }
        wrap_zlib_stored(&pred)
    } else {
        raw_scanline
    };
    out.extend_from_slice(&0i32.to_le_bytes());
    out.extend_from_slice(&(chunk_payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&chunk_payload);
    out
}

fn push_aligned_bin(bin: &mut Vec<u8>, data: &[u8]) -> (usize, usize) {
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let offset: usize = bin.len();
    bin.extend_from_slice(data);
    (offset, data.len())
}

fn build_spec_glb_fixture() -> Vec<u8> {
    let mut bin: Vec<u8> = Vec::new();
    let quant_pos: [i16; 12] = [0, 0, 0, 16384, 0, 0, 16384, 16384, 0, 0, 16384, 0];
    let mut pos_bytes: Vec<u8> = Vec::with_capacity(24);
    for val in quant_pos {
        pos_bytes.extend_from_slice(&val.to_le_bytes());
    }
    let (pos_off, pos_len): (usize, usize) = push_aligned_bin(&mut bin, &pos_bytes);

    let sparse_idx_bytes: Vec<u8> = 0u16.to_le_bytes().to_vec();
    let (sp_idx_off, sp_idx_len): (usize, usize) = push_aligned_bin(&mut bin, &sparse_idx_bytes);
    let mut sp_val_bytes: Vec<u8> = Vec::with_capacity(6);
    for val in [3277i16, 0i16, 0i16] {
        sp_val_bytes.extend_from_slice(&val.to_le_bytes());
    }
    let (sp_val_off, sp_val_len): (usize, usize) = push_aligned_bin(&mut bin, &sp_val_bytes);

    let mut norm_bytes: Vec<u8> = Vec::with_capacity(24);
    for _ in 0..4usize {
        for val in [0i16, 0i16, 32767i16] {
            norm_bytes.extend_from_slice(&val.to_le_bytes());
        }
    }
    let (norm_off, norm_len): (usize, usize) = push_aligned_bin(&mut bin, &norm_bytes);

    let mut uv0_bytes: Vec<u8> = Vec::with_capacity(16);
    for pair in [[0u16, 0], [65535, 0], [65535, 65535], [0, 65535]] {
        uv0_bytes.extend_from_slice(&pair[0].to_le_bytes());
        uv0_bytes.extend_from_slice(&pair[1].to_le_bytes());
    }
    let (uv0_off, uv0_len): (usize, usize) = push_aligned_bin(&mut bin, &uv0_bytes);

    let mut uv1_bytes: Vec<u8> = Vec::with_capacity(32);
    for pair in [[0.0f32, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]] {
        uv1_bytes.extend_from_slice(&pair[0].to_le_bytes());
        uv1_bytes.extend_from_slice(&pair[1].to_le_bytes());
    }
    let (uv1_off, uv1_len): (usize, usize) = push_aligned_bin(&mut bin, &uv1_bytes);

    let col_bytes: [u8; 16] = [
        255, 128, 64, 255, 64, 255, 128, 255, 128, 64, 255, 255, 255, 255, 255, 255,
    ];
    let (col_off, col_len): (usize, usize) = push_aligned_bin(&mut bin, &col_bytes);

    let joints_bytes: [u8; 16] = [0, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0];
    let (jnt_off, jnt_len): (usize, usize) = push_aligned_bin(&mut bin, &joints_bytes);

    let mut weights_bytes: Vec<u8> = Vec::with_capacity(64);
    for w in [
        [0.75f32, 0.25, 0.0, 0.0],
        [0.5, 0.5, 0.0, 0.0],
        [0.25, 0.75, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
    ] {
        for lane in w {
            weights_bytes.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let (wgt_off, wgt_len): (usize, usize) = push_aligned_bin(&mut bin, &weights_bytes);

    let mut idx_bytes: Vec<u8> = Vec::with_capacity(12);
    for idx in [0u16, 1, 2, 0, 2, 3] {
        idx_bytes.extend_from_slice(&idx.to_le_bytes());
    }
    let (idx_off, idx_len): (usize, usize) = push_aligned_bin(&mut bin, &idx_bytes);

    let mut morph_pos_bytes: Vec<u8> = Vec::with_capacity(48);
    for delta in [
        [0.0f32, 0.1, 0.0],
        [0.0, 0.2, 0.0],
        [0.0, 0.3, 0.0],
        [0.0, 0.4, 0.0],
    ] {
        for lane in delta {
            morph_pos_bytes.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let (morph_off, morph_len): (usize, usize) = push_aligned_bin(&mut bin, &morph_pos_bytes);

    let mut ibm_bytes: Vec<u8> = Vec::with_capacity(128);
    let ibm0: Mat4 = Mat4::from_trs_quat(
        Vec3::new(0.0, -0.5, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    let ibm1: Mat4 = Mat4::from_trs_quat(
        Vec3::new(0.0, -1.5, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    for mat in [ibm0, ibm1] {
        for val in mat.get_elements() {
            ibm_bytes.extend_from_slice(&val.to_le_bytes());
        }
    }
    let (ibm_off, ibm_len): (usize, usize) = push_aligned_bin(&mut bin, &ibm_bytes);

    let mut time_bytes: Vec<u8> = Vec::with_capacity(8);
    for t in [0.0f32, 1.5f32] {
        time_bytes.extend_from_slice(&t.to_le_bytes());
    }
    let (time_off, time_len): (usize, usize) = push_aligned_bin(&mut bin, &time_bytes);

    let mut anim_trans_bytes: Vec<u8> = Vec::with_capacity(24);
    for v in [[0.0f32, 0.0, 0.0], [1.0, 2.0, 3.0]] {
        for lane in v {
            anim_trans_bytes.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let (at_off, at_len): (usize, usize) = push_aligned_bin(&mut bin, &anim_trans_bytes);

    let mut anim_cubic_bytes: Vec<u8> = Vec::with_capacity(24);
    for val in [0.0f32, 0.0, 0.5, 0.5, 1.0, 0.0] {
        anim_cubic_bytes.extend_from_slice(&val.to_le_bytes());
    }
    let (ac_off, ac_len): (usize, usize) = push_aligned_bin(&mut bin, &anim_cubic_bytes);

    let mut png_rgba: Vec<u8> = Vec::with_capacity(8 * 8 * 4);
    for py in 0..8u8 {
        for px in 0..8u8 {
            png_rgba.extend_from_slice(&[px * 32, py * 32, 200, 255]);
        }
    }
    let png_bytes: Vec<u8> =
        DecodedRgbaImage::encode_png_rgba(8, 8, &png_rgba).expect("encode png fixture");
    let (png_off, png_len): (usize, usize) = push_aligned_bin(&mut bin, &png_bytes);

    let mut jpg_rgba: Vec<u8> = Vec::with_capacity(8 * 8 * 4);
    for py in 0..8u8 {
        for px in 0..8u8 {
            jpg_rgba.extend_from_slice(&[128, 128 + px * 8, 220 - py * 8, 255]);
        }
    }
    let jpg_bytes: Vec<u8> =
        DecodedRgbaImage::encode_jpeg_rgba(8, 8, &jpg_rgba, 90).expect("encode jpg fixture");
    let (jpg_off, jpg_len): (usize, usize) = push_aligned_bin(&mut bin, &jpg_bytes);

    let doc: Value = json!({
        "asset": { "version": "2.0", "generator": "Khronos glTF Blender I/O 4.3" },
        "extensionsUsed": [
            "KHR_mesh_quantization",
            "KHR_texture_transform",
            "KHR_materials_emissive_strength",
            "KHR_materials_ior",
            "KHR_materials_specular",
            "KHR_materials_clearcoat",
            "KHR_materials_transmission",
            "KHR_materials_volume",
            "KHR_materials_sheen",
            "KHR_lights_punctual"
        ],
        "extensions": {
            "KHR_lights_punctual": {
                "lights": [
                    { "name": "KeySun", "type": "directional", "color": [1.0, 0.95, 0.85], "intensity": 3.5 },
                    { "name": "FillPoint", "type": "point", "color": [0.4, 0.7, 1.0], "intensity": 25.0, "range": 12.0 },
                    { "name": "RimSpot", "type": "spot", "color": [1.0, 0.5, 0.2], "intensity": 40.0, "range": 18.0, "spot": { "innerConeAngle": 0.25, "outerConeAngle": 0.65 } }
                ]
            }
        },
        "scene": 0,
        "scenes": [{ "name": "BlenderShowcase", "nodes": [0, 3, 4] }],
        "buffers": [{ "byteLength": bin.len() }],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_off, "byteLength": pos_len },
            { "buffer": 0, "byteOffset": sp_idx_off, "byteLength": sp_idx_len },
            { "buffer": 0, "byteOffset": sp_val_off, "byteLength": sp_val_len },
            { "buffer": 0, "byteOffset": norm_off, "byteLength": norm_len },
            { "buffer": 0, "byteOffset": uv0_off, "byteLength": uv0_len },
            { "buffer": 0, "byteOffset": uv1_off, "byteLength": uv1_len },
            { "buffer": 0, "byteOffset": col_off, "byteLength": col_len },
            { "buffer": 0, "byteOffset": jnt_off, "byteLength": jnt_len },
            { "buffer": 0, "byteOffset": wgt_off, "byteLength": wgt_len },
            { "buffer": 0, "byteOffset": idx_off, "byteLength": idx_len },
            { "buffer": 0, "byteOffset": morph_off, "byteLength": morph_len },
            { "buffer": 0, "byteOffset": ibm_off, "byteLength": ibm_len },
            { "buffer": 0, "byteOffset": time_off, "byteLength": time_len },
            { "buffer": 0, "byteOffset": at_off, "byteLength": at_len },
            { "buffer": 0, "byteOffset": ac_off, "byteLength": ac_len },
            { "buffer": 0, "byteOffset": png_off, "byteLength": png_len },
            { "buffer": 0, "byteOffset": jpg_off, "byteLength": jpg_len }
        ],
        "accessors": [
            {
                "bufferView": 0, "componentType": 5122, "normalized": true, "count": 4, "type": "VEC3",
                "sparse": {
                    "count": 1,
                    "indices": { "bufferView": 1, "componentType": 5123 },
                    "values": { "bufferView": 2 }
                }
            },
            { "bufferView": 3, "componentType": 5122, "normalized": true, "count": 4, "type": "VEC3" },
            { "bufferView": 4, "componentType": 5123, "normalized": true, "count": 4, "type": "VEC2" },
            { "bufferView": 5, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 6, "componentType": 5121, "normalized": true, "count": 4, "type": "VEC4" },
            { "bufferView": 7, "componentType": 5121, "count": 4, "type": "VEC4" },
            { "bufferView": 8, "componentType": 5126, "count": 4, "type": "VEC4" },
            { "bufferView": 9, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 10, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 11, "componentType": 5126, "count": 2, "type": "MAT4" },
            { "bufferView": 12, "componentType": 5126, "count": 2, "type": "SCALAR" },
            { "bufferView": 13, "componentType": 5126, "count": 2, "type": "VEC3" },
            { "bufferView": 14, "componentType": 5126, "count": 6, "type": "SCALAR" }
        ],
        "samplers": [
            { "magFilter": 9729, "minFilter": 9987, "wrapS": 10497, "wrapT": 33071 }
        ],
        "images": [
            { "name": "AlbedoPng", "bufferView": 15, "mimeType": "image/png" },
            { "name": "MetalRoughJpg", "bufferView": 16, "mimeType": "image/jpeg" }
        ],
        "textures": [
            { "sampler": 0, "source": 0 },
            { "sampler": 0, "source": 1 }
        ],
        "materials": [
            {
                "name": "CarPaintPrincipled",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [0.9, 0.2, 0.1, 1.0],
                    "baseColorTexture": {
                        "index": 0,
                        "texCoord": 0,
                        "extensions": {
                            "KHR_texture_transform": { "offset": [0.25, 0.5], "rotation": 0.0, "scale": [2.0, 2.0] }
                        }
                    },
                    "metallicFactor": 0.85,
                    "roughnessFactor": 0.22,
                    "metallicRoughnessTexture": { "index": 1, "texCoord": 1 }
                },
                "normalTexture": { "index": 1, "scale": 1.25 },
                "emissiveFactor": [0.2, 0.4, 0.8],
                "alphaMode": "MASK",
                "alphaCutoff": 0.35,
                "doubleSided": true,
                "extensions": {
                    "KHR_materials_emissive_strength": { "emissiveStrength": 4.5 },
                    "KHR_materials_ior": { "ior": 1.65 },
                    "KHR_materials_specular": { "specularFactor": 0.8, "specularColorFactor": [0.9, 0.95, 1.0] },
                    "KHR_materials_clearcoat": { "clearcoatFactor": 0.9, "clearcoatRoughnessFactor": 0.08 },
                    "KHR_materials_transmission": { "transmissionFactor": 0.15 },
                    "KHR_materials_volume": { "thicknessFactor": 0.3, "attenuationDistance": 2.5, "attenuationColor": [0.8, 0.95, 1.0] },
                    "KHR_materials_sheen": { "sheenColorFactor": [0.7, 0.6, 0.9], "sheenRoughnessFactor": 0.45 }
                }
            }
        ],
        "meshes": [
            {
                "name": "RiggedPanel",
                "weights": [0.35],
                "extras": { "targetNames": ["LiftTop"] },
                "primitives": [
                    {
                        "attributes": {
                            "POSITION": 0,
                            "NORMAL": 1,
                            "TEXCOORD_0": 2,
                            "TEXCOORD_1": 3,
                            "COLOR_0": 4,
                            "JOINTS_0": 5,
                            "WEIGHTS_0": 6
                        },
                        "indices": 7,
                        "material": 0,
                        "targets": [{ "POSITION": 8 }]
                    }
                ]
            }
        ],
        "skins": [
            { "name": "PanelArmature", "joints": [1, 2], "skeleton": 1, "inverseBindMatrices": 9 }
        ],
        "cameras": [
            { "name": "MainPersp", "type": "perspective", "perspective": { "yfov": 0.75, "aspectRatio": 1.7777778, "znear": 0.1, "zfar": 200.0 } },
            { "name": "TopOrtho", "type": "orthographic", "orthographic": { "xmag": 5.0, "ymag": 5.0, "znear": 0.1, "zfar": 100.0 } }
        ],
        "nodes": [
            {
                "name": "RootRig",
                "translation": [1.0, 2.0, 3.0],
                "children": [1],
                "mesh": 0,
                "skin": 0,
                "weights": [0.6],
                "extras": {
                    "collections": ["HeroVehicles"],
                    "euv": { "collider": "convex_hull", "buoyancy_density": 0.45, "cast_shadows": true }
                }
            },
            { "name": "BoneRoot", "translation": [0.0, 0.5, 0.0], "children": [2] },
            { "name": "BoneTip", "translation": [0.0, 1.0, 0.0] },
            { "name": "CameraNode", "camera": 0, "translation": [0.0, 3.0, 8.0] },
            {
                "name": "SunNode",
                "camera": 1,
                "extensions": { "KHR_lights_punctual": { "light": 0 } }
            }
        ],
        "animations": [
            {
                "name": "IdleBounce",
                "samplers": [
                    { "input": 10, "output": 11, "interpolation": "LINEAR" },
                    { "input": 10, "output": 12, "interpolation": "CUBICSPLINE" }
                ],
                "channels": [
                    { "sampler": 0, "target": { "node": 0, "path": "translation" } },
                    { "sampler": 1, "target": { "node": 0, "path": "weights" } }
                ]
            }
        ]
    });

    let mut json_bytes: Vec<u8> = doc.to_string().into_bytes();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
    }
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let total_len: u32 = (12 + 8 + json_bytes.len() + 8 + bin.len()) as u32;
    let mut glb: Vec<u8> = Vec::with_capacity(total_len as usize);
    glb.extend_from_slice(&0x4654_6c67u32.to_le_bytes());
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&total_len.to_le_bytes());
    glb.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x4e4f_534au32.to_le_bytes());
    glb.extend_from_slice(&json_bytes);
    glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x004e_4942u32.to_le_bytes());
    glb.extend_from_slice(&bin);
    glb
}

fn build_synthetic_sdna(name_array_decl: &str) -> Vec<u8> {
    let mut dna: Vec<u8> = Vec::new();
    dna.extend_from_slice(b"SDNA");
    dna.extend_from_slice(b"NAME");
    dna.extend_from_slice(&3u32.to_le_bytes());
    dna.extend_from_slice(b"*next\0*prev\0");
    dna.extend_from_slice(name_array_decl.as_bytes());
    dna.push(0);
    while !dna.len().is_multiple_of(4) {
        dna.push(0);
    }
    dna.extend_from_slice(b"TYPE");
    dna.extend_from_slice(&3u32.to_le_bytes());
    dna.extend_from_slice(b"void\0char\0ID\0");
    while !dna.len().is_multiple_of(4) {
        dna.push(0);
    }
    dna.extend_from_slice(b"TLEN");
    dna.extend_from_slice(&0u16.to_le_bytes());
    dna.extend_from_slice(&1u16.to_le_bytes());
    dna.extend_from_slice(&88u16.to_le_bytes());
    while !dna.len().is_multiple_of(4) {
        dna.push(0);
    }
    dna.extend_from_slice(b"STRC");
    dna.extend_from_slice(&1u32.to_le_bytes());
    dna.extend_from_slice(&2u16.to_le_bytes());
    dna.extend_from_slice(&3u16.to_le_bytes());
    dna.extend_from_slice(&0u16.to_le_bytes());
    dna.extend_from_slice(&0u16.to_le_bytes());
    dna.extend_from_slice(&0u16.to_le_bytes());
    dna.extend_from_slice(&1u16.to_le_bytes());
    dna.extend_from_slice(&1u16.to_le_bytes());
    dna.extend_from_slice(&2u16.to_le_bytes());
    dna
}

fn push_blend_block(out: &mut Vec<u8>, is_v5: bool, code: [u8; 4], payload: &[u8]) {
    if is_v5 {
        out.extend_from_slice(&code);
        out.extend_from_slice(&0i32.to_le_bytes());
        out.extend_from_slice(&0x1000u64.to_le_bytes());
        out.extend_from_slice(&(payload.len() as i64).to_le_bytes());
        out.extend_from_slice(&1i64.to_le_bytes());
    } else {
        out.extend_from_slice(&code);
        out.extend_from_slice(&(payload.len() as i32).to_le_bytes());
        out.extend_from_slice(&0x1000u64.to_le_bytes());
        out.extend_from_slice(&0i32.to_le_bytes());
        out.extend_from_slice(&1i32.to_le_bytes());
    }
    out.extend_from_slice(payload);
}

fn build_id_payload(prefix_and_name: &str) -> Vec<u8> {
    let mut payload: Vec<u8> = vec![0u8; 96];
    let bytes: &[u8] = prefix_and_name.as_bytes();
    let copy_len: usize = bytes.len().min(64);
    payload[16..16 + copy_len].copy_from_slice(&bytes[..copy_len]);
    payload
}

fn build_synthetic_blend(is_v5: bool) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    if is_v5 {
        out.extend_from_slice(b"BLENDER17-01v0501");
    } else {
        out.extend_from_slice(b"BLENDER-v402");
    }
    let blocks: [([u8; 4], &str); 10] = [
        (*b"SC\0\0", "SCMainScene"),
        (*b"GR\0\0", "GRHeroProps"),
        (*b"OB\0\0", "OBSuzanneObj"),
        (*b"ME\0\0", "MESuzanneMesh"),
        (*b"MA\0\0", "MAPrincipledGold"),
        (*b"CA\0\0", "CAMainCam"),
        (*b"LA\0\0", "LASunLight"),
        (*b"AR\0\0", "ARHeroRig"),
        (*b"AC\0\0", "ACWalkCycle"),
        (*b"IM\0\0", "IMAlbedoTex"),
    ];
    for (code, id_name) in blocks {
        let payload: Vec<u8> = build_id_payload(id_name);
        push_blend_block(&mut out, is_v5, code, &payload);
    }
    let dna: Vec<u8> = build_synthetic_sdna(if is_v5 { "name[258]" } else { "name[66]" });
    push_blend_block(&mut out, is_v5, *b"DNA1", &dna);
    push_blend_block(&mut out, is_v5, *b"ENDB", &[]);
    out
}

fn build_curved_dome_mesh(grid: usize) -> Mesh3D {
    let verts_per_side: usize = grid + 1;
    let mut vertices: Vec<Vertex3D> = Vec::with_capacity(verts_per_side * verts_per_side);
    let mut skins: Vec<MeshSkinInfluence3D> = Vec::with_capacity(verts_per_side * verts_per_side);
    for gz in 0..verts_per_side {
        for gx in 0..verts_per_side {
            let u: f32 = (gx as f32) / (grid as f32);
            let v: f32 = (gz as f32) / (grid as f32);
            let x: f32 = (u - 0.5) * 8.0;
            let z: f32 = (v - 0.5) * 8.0;
            let r2: f32 = x * x + z * z;
            let y: f32 = (16.0 - r2 * 0.45).max(0.0).sqrt() * 0.5;
            let mut vert: Vertex3D = Vertex3D::new(Vec3::new(x, y, z), Vec3::new(0.0, 1.0, 0.0));
            vert.set_uv0([u, v]);
            vert.set_flags(1);
            vertices.push(vert);
            skins.push(MeshSkinInfluence3D::new(
                [0, 1, 0, 0],
                [1.0 - u, u, 0.0, 0.0],
                [0; 4],
                [0.0; 4],
            ));
        }
    }
    let mut indices: Vec<[u32; 3]> = Vec::with_capacity(grid * grid * 2);
    for gz in 0..grid {
        for gx in 0..grid {
            let i00: u32 = (gz * verts_per_side + gx) as u32;
            let i10: u32 = i00 + 1;
            let i01: u32 = ((gz + 1) * verts_per_side + gx) as u32;
            let i11: u32 = i01 + 1;
            indices.push([i00, i01, i11]);
            indices.push([i00, i11, i10]);
        }
    }
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        "CurvedDome".to_string(),
        vertices,
        indices,
        PbrMaterial::default(),
    );
    mesh.compute_smooth_normals();
    mesh.compute_lengyel_tangents();
    mesh.set_skin_influences(skins);
    let delta_positions: Vec<[f32; 3]> = vec![[0.0, 0.25, 0.0]; mesh.get_vertices().len()];
    mesh.set_morph_targets(vec![MorphTarget3D {
        name: "Inflate".to_string(),
        delta_positions,
        delta_normals: Vec::new(),
        delta_tangents: Vec::new(),
    }]);
    mesh
}

#[test]
fn test_deflate_zlib_gzip_and_base64_roundtrip() {
    let decoded_b64: Vec<u8> =
        DecodedRgbaImage::decode_base64("SGVsbG8gQmxlaWRlciAzRCE=").expect("valid base64");
    assert_eq!(decoded_b64, b"Hello Bleider 3D!");

    let sample: Vec<u8> = b"Blender-EUV-DEFLATE-Payload-0123456789-".repeat(16);
    let raw_deflate: Vec<u8> = wrap_deflate_stored(&sample);
    assert_eq!(
        DecodedRgbaImage::inflate_deflate_raw(&raw_deflate).expect("raw deflate"),
        sample
    );

    let zlib_bytes: Vec<u8> = wrap_zlib_stored(&sample);
    assert_eq!(inflate_zlib(&zlib_bytes).expect("zlib inflate"), sample);

    let gzip_bytes: Vec<u8> = wrap_gzip_stored(&sample);
    assert_eq!(inflate_gzip(&gzip_bytes).expect("gzip inflate"), sample);

    let fixed_huff_hello: [u8; 7] = [0xf3, 0x48, 0xcd, 0xc9, 0xc9, 0x07, 0x00];
    let inflated_fixed: Vec<u8> =
        DecodedRgbaImage::inflate_deflate_raw(&fixed_huff_hello).expect("fixed huffman");
    assert_eq!(inflated_fixed, b"Hello");
}

#[test]
fn test_png_and_jpeg_real_codecs_and_registry_wiring() {
    let width: u32 = 16;
    let height: u32 = 16;
    let mut rgba: Vec<u8> = Vec::with_capacity((width * height * 4) as usize);
    for py in 0..height {
        for px in 0..width {
            let r: u8 = (px * 16) as u8;
            let g: u8 = (py * 16) as u8;
            let b: u8 = ((px + py) * 8) as u8;
            let a: u8 = if (px + py).is_multiple_of(2) {
                255
            } else {
                180
            };
            rgba.extend_from_slice(&[r, g, b, a]);
        }
    }
    let png_bytes: Vec<u8> =
        DecodedRgbaImage::encode_png_rgba(width, height, &rgba).expect("encode png");
    let png_decoded: DecodedRgbaImage = decode_png_rgba(&png_bytes).expect("decode png");
    assert_eq!(png_decoded.get_width(), width);
    assert_eq!(png_decoded.get_height(), height);
    assert_eq!(png_decoded.get_pixels().as_slice(), rgba.as_slice());

    let auto_png: DecodedRgbaImage = decode_raster_image_rgba(&png_bytes).expect("auto png");
    assert_eq!(auto_png.get_format(), DecodedImageFormat::Png);
    assert_eq!(auto_png.get_pixels().as_slice(), rgba.as_slice());

    let reg_png: ImageAsset =
        MediaCodecRegistry::decode_png(&png_bytes, "test-png").expect("registry png");
    assert_eq!(reg_png.get_buffer().get_width(), width);
    assert_eq!(reg_png.get_buffer().get_height(), height);
    assert_eq!(reg_png.get_buffer().get_pixels(), rgba.as_slice());

    let indexed_png: Vec<u8> = build_synthetic_indexed_png();
    let indexed_decoded: DecodedRgbaImage = decode_png_rgba(&indexed_png).expect("indexed png");
    assert_eq!(indexed_decoded.get_width(), 2);
    assert_eq!(indexed_decoded.get_height(), 2);
    assert_eq!(&indexed_decoded.get_pixels()[0..4], &[255, 10, 20, 128]);
    assert_eq!(&indexed_decoded.get_pixels()[4..8], &[30, 220, 40, 255]);

    let png16: Vec<u8> = build_synthetic_16bit_rgba_png();
    let decoded16: DecodedRgbaImage = decode_png_rgba(&png16).expect("16-bit png");
    assert_eq!(&decoded16.get_pixels()[0..4], &[0xc8, 0x64, 0x32, 0xff]);
    assert_eq!(&decoded16.get_pixels()[4..8], &[0x10, 0x90, 0xf0, 0x80]);

    let mut opaque_rgba: Vec<u8> = Vec::with_capacity((width * height * 4) as usize);
    for py in 0..height {
        for px in 0..width {
            opaque_rgba.extend_from_slice(&[
                (40 + px * 12) as u8,
                (60 + py * 10) as u8,
                (180 - px * 4) as u8,
                255,
            ]);
        }
    }
    let jpg_bytes: Vec<u8> =
        DecodedRgbaImage::encode_jpeg_rgba(width, height, &opaque_rgba, 95).expect("encode jpeg");
    let jpg_decoded: DecodedRgbaImage =
        DecodedRgbaImage::decode_jpeg_rgba(&jpg_bytes).expect("decode jpeg");
    assert_eq!(jpg_decoded.get_width(), width);
    assert_eq!(jpg_decoded.get_height(), height);
    let mut abs_err_sum: u64 = 0;
    for idx in 0..(width * height) as usize {
        for ch in 0..3usize {
            let expected: i32 = i32::from(opaque_rgba[idx * 4 + ch]);
            let actual: i32 = i32::from(jpg_decoded.get_pixels()[idx * 4 + ch]);
            abs_err_sum += (expected - actual).unsigned_abs() as u64;
        }
        assert_eq!(jpg_decoded.get_pixels()[idx * 4 + 3], 255);
    }
    let mean_err: f64 = (abs_err_sum as f64) / f64::from(width * height * 3);
    assert!(mean_err < 8.0);

    let reg_jpg: ImageAsset =
        MediaCodecRegistry::decode_jpeg(&jpg_bytes, "test-jpg").expect("registry jpeg");
    assert_eq!(reg_jpg.get_buffer().get_width(), width);
    assert_eq!(reg_jpg.get_buffer().get_height(), height);
    assert_eq!(reg_jpg.get_buffer().get_pixels(), jpg_decoded.get_pixels());
}

#[test]
fn test_radiance_hdr_and_openexr_hdri_decoders() {
    for sample in [0.0f32, 0.5, 1.0, 1.25, 2.5, -3.75, 42.0] {
        let bits: u16 = DecodedRgbaImage::f32_to_f16_bits(sample);
        let restored: f32 = f16_bits_to_f32(bits);
        assert!((restored - sample).abs() < 1e-3);
    }

    let hdr_bytes: Vec<u8> = build_synthetic_radiance_hdr();
    let hdr_img: DecodedHdrImage = decode_radiance_hdr(&hdr_bytes).expect("decode hdr");
    assert_eq!(hdr_img.get_width(), 8);
    assert_eq!(hdr_img.get_height(), 2);
    let first_r: f32 = hdr_img.get_pixels()[0];
    let first_g: f32 = hdr_img.get_pixels()[1];
    let first_b: f32 = hdr_img.get_pixels()[2];
    assert!(first_r > first_g && first_g > first_b && first_b > 0.0);

    let exr_raw: Vec<u8> = build_synthetic_openexr_half(false);
    let exr_decoded: DecodedHdrImage = decode_openexr_hdr(&exr_raw).expect("decode raw exr");
    assert_eq!(exr_decoded.get_width(), 2);
    assert_eq!(exr_decoded.get_height(), 1);
    assert!((exr_decoded.get_pixels()[0] - 2.5).abs() < 1e-2);
    assert!((exr_decoded.get_pixels()[1] - 1.25).abs() < 1e-2);
    assert!((exr_decoded.get_pixels()[2] - 0.5).abs() < 1e-2);

    let exr_zips: Vec<u8> = build_synthetic_openexr_half(true);
    let exr_zips_decoded: DecodedHdrImage = decode_openexr_hdr(&exr_zips).expect("decode zips exr");
    assert_eq!(exr_zips_decoded.get_pixels(), exr_decoded.get_pixels());
}

#[test]
fn test_quaternion_dualquat_mat4_and_blender_z_up_math() {
    let q_rot: Quat = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), FRAC_PI_2);
    let rotated: Vec3 = q_rot.rotate_vec3(Vec3::new(1.0, 0.0, 0.0));
    assert!(rotated.get_x().abs() < 1e-4);
    assert!((rotated.get_z() + 1.0).abs() < 1e-4);

    let q_mid: Quat = Quat::identity().slerp(q_rot, 0.5);
    let mid_v: Vec3 = q_mid.rotate_vec3(Vec3::new(1.0, 0.0, 0.0));
    assert!((mid_v.get_x() - FRAC_1_SQRT_2).abs() < 1e-4);
    assert!((mid_v.get_z() + FRAC_1_SQRT_2).abs() < 1e-4);

    let m_rot: Mat4 = q_rot.to_mat4();
    let e: [f32; 16] = m_rot.get_elements();
    let q_back: Quat = Quat::from_mat3(
        Vec3::new(e[0], e[1], e[2]),
        Vec3::new(e[4], e[5], e[6]),
        Vec3::new(e[8], e[9], e[10]),
    );
    assert!(q_rot.dot(q_back).abs() > 0.9999);

    let dq0: DualQuat =
        DualQuat::from_rotation_translation(Quat::identity(), Vec3::new(0.0, 0.0, 0.0));
    let dq1: DualQuat = DualQuat::from_rotation_translation(
        Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), PI * 0.99),
        Vec3::new(0.0, 0.0, 2.0),
    );
    let dq_mid: DualQuat = DualQuat::blend_weighted(&[dq0, dq1], &[0.5, 0.5]);
    let pt: Vec3 = dq_mid.transform_point(Vec3::new(1.0, 0.0, 0.0));
    let radial_len: f32 = (pt.get_x() * pt.get_x() + pt.get_y() * pt.get_y()).sqrt();
    assert!((radial_len - 1.0).abs() < 1e-3);
    assert!((pt.get_z() - 1.0).abs() < 1e-3);

    let trs: Mat4 = Mat4::from_trs_quat(
        Vec3::new(3.0, -2.0, 5.0),
        Quat::from_euler_yxz(0.4, 0.25, -0.15),
        Vec3::new(2.0, 0.5, 3.0),
    );
    let inv: Mat4 = trs.inverse().expect("invertible TRS");
    let prod: Mat4 = trs.mul(inv);
    let id: Mat4 = Mat4::identity();
    for idx in 0..16usize {
        assert!((prod.get_elements()[idx] - id.get_elements()[idx]).abs() < 1e-4);
    }
    let (dt, dr, ds): (Vec3, Quat, Vec3) = trs.decompose_trs();
    assert!(dt.sub(Vec3::new(3.0, -2.0, 5.0)).length() < 1e-4);
    assert!(ds.sub(Vec3::new(2.0, 0.5, 3.0)).length() < 1e-4);
    assert!(dr.dot(Quat::from_euler_yxz(0.4, 0.25, -0.15)).abs() > 0.9999);

    let ortho: Mat4 = Mat4::orthographic(-4.0, 4.0, -2.0, 2.0, 0.1, 50.0);
    assert!(ortho.get_elements()[0].abs() > 0.0 && ortho.get_elements()[15] == 1.0);
    let nmat: [Vec3; 3] = trs.normal_matrix_3x3();
    assert!(
        nmat[0].get_x().is_finite() && nmat[1].get_y().is_finite() && nmat[2].get_z().is_finite()
    );

    let p_blender: Vec3 = Vec3::new(1.5, 2.5, 4.0);
    let p_yup: Vec3 = p_blender.blender_z_up_to_y_up();
    assert!((p_yup.get_y() - 4.0).abs() < 1e-5);
    assert!(p_yup.y_up_to_blender_z_up().sub(p_blender).length() < 1e-5);

    let q_yup: Quat = q_rot.blender_z_up_to_y_up();
    assert!(q_yup.y_up_to_blender_z_up().dot(q_rot).abs() > 0.9999);
}

#[test]
fn test_scene_graph_dirty_propagation_and_collections() {
    let mut graph: SceneGraph3D = SceneGraph3D::default();
    let props_mask: u64 = graph.get_mut_collections().register_collection("Props");
    let mut root: SceneNode3D = SceneNode3D::from_name("Root", None);
    root.set_local_translation(Vec3::new(10.0, 0.0, 0.0));
    let root_id: u32 = graph.add_node(root);

    let mut arm: SceneNode3D = SceneNode3D::from_name("Arm", Some(root_id));
    arm.set_local_translation(Vec3::new(0.0, 5.0, 0.0));
    arm.set_collection_mask(props_mask);
    let arm_id: u32 = graph.add_node(arm);

    let mut hand: SceneNode3D = SceneNode3D::from_name("Hand", Some(arm_id));
    hand.set_local_translation(Vec3::new(0.0, 0.0, 2.0));
    hand.set_collection_mask(props_mask);
    let hand_id: u32 = graph.add_node(hand);
    graph.attach_morph_weights(hand_id, &[0.2, 0.8]);

    assert_eq!(graph.propagate_world_matrices(), 3);
    assert_eq!(graph.propagate_world_matrices(), 0);

    let hand_pos: Vec3 = graph.get_nodes()[hand_id as usize]
        .get_world_matrix()
        .mul_point3(Vec3::zero());
    assert!(hand_pos.sub(Vec3::new(10.0, 5.0, 2.0)).length() < 1e-4);

    graph.set_local_trs(
        arm_id,
        Vec3::new(0.0, 8.0, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    assert_eq!(graph.propagate_world_matrices(), 2);
    let new_hand_pos: Vec3 = graph.get_nodes()[hand_id as usize]
        .get_world_matrix()
        .mul_point3(Vec3::zero());
    let prev_hand_pos: Vec3 = graph.get_nodes()[hand_id as usize]
        .get_prev_world_matrix()
        .mul_point3(Vec3::zero());
    assert!(new_hand_pos.sub(Vec3::new(10.0, 8.0, 2.0)).length() < 1e-4);
    assert!(prev_hand_pos.sub(Vec3::new(10.0, 5.0, 2.0)).length() < 1e-4);

    assert!(graph.is_node_effectively_visible(hand_id));
    assert!(
        graph
            .get_mut_collections()
            .set_collection_visible("Props", false)
    );
    assert!(!graph.is_node_effectively_visible(hand_id));
    assert_eq!(graph.morph_weights_for_node(hand_id), &[0.2, 0.8]);
}

#[test]
fn test_principled_material_gpu_layout_and_ibl_environment() {
    assert_eq!(size_of::<Vertex3D>(), 64);
    assert_eq!(size_of::<GpuMaterialData3D>(), 160);
    assert!((dielectric_f0_from_ior(1.5) - 0.04).abs() < 1e-4);

    let xf: TextureTransform3D =
        TextureTransform3D::from_trs(Vec2::new(0.5, 0.25), 0.0, Vec2::new(2.0, 4.0));
    let uv: Vec2 = xf.apply_uv(Vec2::new(0.25, 0.125));
    assert!((uv.get_x() - 1.0).abs() < 1e-4);
    assert!((uv.get_y() - 0.75).abs() < 1e-4);

    let mut mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    mat.set_clearcoat_factor(0.8);
    mat.set_transmission_factor(0.4);
    mat.set_emissive_factor([1.0, 0.5, 0.25]);
    mat.set_emissive_strength(3.0);
    mat.set_sheen_color_factor([0.5, 0.6, 0.7]);
    let gpu: GpuMaterialData3D = mat.to_gpu_data();
    assert!((gpu.get_emissive_alpha_cutoff()[0] - 3.0).abs() < 1e-4);
    assert!((gpu.get_specular_color_clearcoat()[3] - 0.8).abs() < 1e-4);
    assert!((gpu.get_clearcoat_normal_occ_trans()[3] - 0.4).abs() < 1e-4);

    let dir: Vec3 = Vec3::new(0.3, 0.8, -0.5).normalize();
    let oct: [f32; 2] = octahedral_encode(dir);
    let back: Vec3 = octahedral_decode(oct);
    assert!(back.sub(dir).length() < 1e-4);

    let hdr_bytes: Vec<u8> = build_synthetic_radiance_hdr();
    let hdr_img: DecodedHdrImage = decode_radiance_hdr(&hdr_bytes).expect("hdr");
    let ibl_hdr: EnvironmentIbl3D = EnvironmentIbl3D::from_equirectangular_hdr(&hdr_img, 16, 16);
    let diff: Vec3 = ibl_hdr.evaluate_sh_diffuse(Vec3::new(0.0, 1.0, 0.0));
    assert!(diff.get_x() > 0.0 && diff.get_y() > 0.0 && diff.get_z() > 0.0);

    let sun: DirectionalLight3D = DirectionalLight3D::default();
    let ibl_sky: EnvironmentIbl3D = EnvironmentIbl3D::from_procedural_sky(&sun, 16, 16);
    let spec: Vec3 = ibl_sky.sample_specular_octahedral(Vec3::new(0.0, 1.0, 0.0), 0.35);
    assert!(spec.get_x().is_finite() && spec.get_y() > 0.0);
    let brdf: [f32; 2] = ibl_sky.sample_brdf_lut(0.7, 0.2);
    assert!(brdf[0] > 0.0 && brdf[0] <= 1.0 && brdf[1] >= 0.0);
    let kc: Vec3 = kulla_conty_multiscatter_factor(Vec3::splat(0.5), brdf[0] + brdf[1]);
    assert!(kc.get_x() >= 1.0 && kc.get_y() >= 1.0 && kc.get_z() >= 1.0);

    let agx_low: Vec3 = agx_tonemap(Vec3::splat(0.2));
    let agx_high: Vec3 = agx_tonemap(Vec3::splat(6.0));
    assert!(
        agx_low.get_x() >= 0.0 && agx_low.get_x() < agx_high.get_x() && agx_high.get_x() <= 1.0
    );
    let aces_high: Vec3 = aces_filmic_tonemap(Vec3::splat(4.0));
    assert!(aces_high.get_x() > 0.5 && aces_high.get_x() <= 1.0);
}

#[test]
fn test_full_spec_binary_glb_v2_importer_roundtrip() {
    let glb_bytes: Vec<u8> = build_spec_glb_fixture();
    let scene: ImportedScene3D = parse_glb_bytes(&glb_bytes).expect("parse glb v2");
    assert_eq!(scene.get_name(), "BlenderShowcase");
    assert_eq!(scene.get_meshes().len(), 1);
    assert_eq!(scene.get_materials().len(), 1);
    assert_eq!(scene.get_textures().len(), 2);
    assert_eq!(scene.get_skins().len(), 1);
    assert_eq!(scene.get_animations().len(), 1);
    assert_eq!(scene.get_cameras().len(), 2);
    assert_eq!(scene.get_lights().len(), 3);

    let mesh: &Mesh3D = &scene.get_meshes()[0];
    assert_eq!(mesh.get_vertices().len(), 4);
    assert_eq!(mesh.get_indices().len(), 2);
    assert!((mesh.get_vertices()[0].get_position().get_x() - 0.1).abs() < 1e-3);
    assert!((mesh.get_vertices()[1].get_uv0()[0] - 1.0).abs() < 1e-3);
    assert!((mesh.get_vertices()[1].get_uv1()[0] - 0.5).abs() < 1e-3);
    assert_eq!(mesh.get_vertices()[0].get_color0()[0], 255);
    let tan: [f32; 4] = mesh.get_vertices()[0].get_tangent();
    assert!((tan[3].abs() - 1.0).abs() < 1e-4);
    assert_eq!(mesh.get_skin_influences().len(), 4);
    assert_eq!(mesh.get_morph_targets().len(), 1);
    assert_eq!(mesh.get_morph_targets()[0].get_name(), "LiftTop");

    let mat: &PrincipledMaterial3D = &scene.get_materials()[0];
    assert_eq!(mat.get_name(), "CarPaintPrincipled");
    assert!((mat.get_emissive_strength() - 4.5).abs() < 1e-4);
    assert!((mat.get_ior() - 1.65).abs() < 1e-4);
    assert!((mat.get_clearcoat_factor() - 0.9).abs() < 1e-4);
    assert!((mat.get_transmission_factor() - 0.15).abs() < 1e-4);
    assert!((mat.get_thickness_factor() - 0.3).abs() < 1e-4);
    assert!((mat.get_sheen_roughness_factor() - 0.45).abs() < 1e-4);
    assert_eq!(mat.get_alpha_mode(), AlphaMode3D::Mask);
    assert!(mat.get_double_sided());
    let base_slot: TextureSlot3D = mat
        .try_get_base_color_texture()
        .expect("base color texture");
    assert!((base_slot.get_transform().get_offset().get_x() - 0.25).abs() < 1e-4);
    assert!((base_slot.get_transform().get_scale().get_x() - 2.0).abs() < 1e-4);

    assert_eq!(scene.get_textures()[0].get_width(), 8);
    assert_eq!(
        scene.get_textures()[0].get_color_space(),
        TextureColorSpace::Srgb
    );
    assert!(scene.get_textures()[0].get_mips().len() >= 4);
    assert_eq!(scene.get_textures()[1].get_width(), 8);

    let root_node: &SceneNode3D = &scene.get_scene_graph().get_nodes()[0];
    assert_eq!(
        root_node.get_extras().get_collider(),
        SceneColliderShape3D::ConvexHull
    );
    assert!((root_node.get_extras().get_buoyancy_density() - 0.45).abs() < 1e-4);
    assert_eq!(scene.get_scene_graph().morph_weights_for_node(0), &[0.6]);

    let clip: &ImportedAnimationClip3D = &scene.get_animations()[0];
    assert_eq!(clip.get_name(), "IdleBounce");
    assert!((clip.get_duration_secs() - 1.5).abs() < 1e-4);
    assert_eq!(clip.get_channels().len(), 2);
    assert_eq!(
        clip.get_samplers()[1].get_interpolation(),
        GltfInterpolationMode::CubicSpline
    );

    let model: ImportedModel3D =
        ModelImporter3D::import_bytes(ModelFormat::GlbBinary, &glb_bytes, PbrMaterial::default())
            .expect("model importer glb");
    assert_eq!(model.get_format(), ModelFormat::GlbBinary);
    assert_eq!(model.get_total_triangles(), 2);
}

#[test]
fn test_euv3d_qem_lod_meshlets_and_zero_rebuild_bvh4_roundtrip() {
    let glb_bytes: Vec<u8> = build_spec_glb_fixture();
    let mut scene: ImportedScene3D = parse_glb_bytes(&glb_bytes).expect("base scene");
    let dome: Mesh3D = build_curved_dome_mesh(12);
    let orig_tri_count: usize = dome.get_indices().len();
    assert_eq!(orig_tri_count, 288);
    scene.set_meshes(vec![dome]);

    let config: Euv3dBakeConfig = Euv3dBakeConfig::default();
    let euv3d_bytes: Vec<u8> = Euv3dPackage::bake_from_scene(&scene, &config).expect("bake euv3d");

    let view: Euv3dPackageView<'_> =
        Euv3dPackageView::from_bytes(&euv3d_bytes).expect("zero-copy view");
    assert!(view.get_sections().len() >= 6);
    for entry in view.get_sections().iter() {
        assert_eq!(entry.get_offset() % 64, 0);
    }

    let bundle: BakedAssetBundle3D =
        Euv3dPackage::decode_bytes(&euv3d_bytes).expect("decode euv3d");
    assert_eq!(bundle.get_lod_chains().len(), 1);
    let chain: &MeshLodChain = &bundle.get_lod_chains()[0];
    assert!(chain.get_levels().len() >= 3);
    let lod0: &Mesh3D = &chain.get_levels()[0];
    let lod1: &Mesh3D = &chain.get_levels()[1];
    let lod2: &Mesh3D = &chain.get_levels()[2];
    assert_eq!(lod0.get_indices().len(), orig_tri_count);
    assert!(lod1.get_indices().len() < lod0.get_indices().len());
    assert!(lod2.get_indices().len() < lod1.get_indices().len());
    assert!(!lod0.get_meshlets().is_empty());
    for mlet in lod0.get_meshlets().iter() {
        assert!(mlet.get_tri_count() as usize <= EUV3D_MESHLET_MAX_TRIS);
        assert!((mlet.get_cone_axis().length() - 1.0).abs() < 1e-3);
    }
    assert_eq!(lod0.get_skin_influences().len(), lod0.get_vertices().len());
    assert_eq!(lod0.get_morph_targets().len(), 1);
    assert_eq!(bundle.get_scene().get_materials().len(), 1);
    assert_eq!(bundle.get_scene().get_textures().len(), 2);
    assert_eq!(bundle.get_scene().get_animations().len(), 1);
    assert_eq!(bundle.get_scene().get_lights().len(), 3);

    assert_eq!(bundle.get_local_bvhs().len(), 1);
    let baked_bvh: &Bvh3D = &bundle.get_local_bvhs()[0];
    let fresh_bvh: Bvh3D = build_local_mesh_bvh(lod0);
    let mut hit_count: usize = 0;
    for iz in 0..5usize {
        for ix in 0..5usize {
            let rx: f32 = -3.0 + (ix as f32) * 1.5;
            let rz: f32 = -3.0 + (iz as f32) * 1.5;
            let ray: Ray3D = Ray3D::new(Vec3::new(rx, 8.0, rz), Vec3::new(0.0, -1.0, 0.0));
            let hit_baked: Option<RayHit3D> = baked_bvh.trace_closest(&ray, 0.001, 50.0);
            let hit_fresh: Option<RayHit3D> = fresh_bvh.trace_closest(&ray, 0.001, 50.0);
            assert_eq!(hit_baked.is_some(), hit_fresh.is_some());
            if let (Some(hb), Some(hf)) = (hit_baked, hit_fresh) {
                assert!((hb.get_distance() - hf.get_distance()).abs() < 1e-5);
                assert!(hb.get_normal().sub(hf.get_normal()).length() < 1e-5);
                hit_count += 1;
            }
            assert_eq!(
                baked_bvh.trace_any_shadow(&ray, 0.001, 50.0),
                fresh_bvh.trace_any_shadow(&ray, 0.001, 50.0)
            );
        }
    }
    assert_eq!(hit_count, 25);

    let imported_model: ImportedModel3D = ModelImporter3D::import_bytes(
        ModelFormat::Euv3dBinary,
        &euv3d_bytes,
        PbrMaterial::default(),
    )
    .expect("import euv3d via ModelImporter3D");
    assert_eq!(imported_model.get_format(), ModelFormat::Euv3dBinary);
    assert_eq!(imported_model.get_total_triangles(), orig_tri_count);

    let mut tampered: Vec<u8> = euv3d_bytes;
    let last_idx: usize = tampered.len() - 1;
    tampered[last_idx] ^= 0xff;
    assert!(Euv3dPackageView::from_bytes(&tampered).is_err());
}

#[test]
fn test_blend_4x_and_5x_uncompressed_and_gzip_inspector() {
    let blend4: Vec<u8> = build_synthetic_blend(false);
    let rep4: BlendInspectionReport =
        BlendInspector::inspect_bytes(&blend4).expect("inspect blend 4.2");
    assert_eq!(rep4.get_blender_version_major(), 4);
    assert_eq!(rep4.get_blender_version_minor(), 2);
    assert_eq!(rep4.get_version_string(), "4.2");
    assert!(!rep4.get_is_large_header_v5());
    assert_eq!(rep4.get_compression(), BlendCompression::None);
    assert_eq!(rep4.get_dna_struct_count(), 1);
    assert_eq!(rep4.get_scenes(), &vec!["MainScene".to_string()]);
    assert_eq!(rep4.get_collections(), &vec!["HeroProps".to_string()]);
    assert_eq!(rep4.get_objects(), &vec!["SuzanneObj".to_string()]);
    assert_eq!(rep4.get_meshes(), &vec!["SuzanneMesh".to_string()]);
    assert_eq!(rep4.get_materials(), &vec!["PrincipledGold".to_string()]);
    assert_eq!(rep4.get_cameras(), &vec!["MainCam".to_string()]);
    assert_eq!(rep4.get_lights(), &vec!["SunLight".to_string()]);
    assert_eq!(rep4.get_armatures(), &vec!["HeroRig".to_string()]);
    assert_eq!(rep4.get_actions(), &vec!["WalkCycle".to_string()]);
    assert_eq!(rep4.get_images(), &vec!["AlbedoTex".to_string()]);
    assert!(rep4.get_warnings().is_empty());

    let blend4_gz: Vec<u8> = wrap_gzip_stored(&blend4);
    let rep4_gz: BlendInspectionReport =
        BlendInspector::inspect_bytes(&blend4_gz).expect("inspect gzip blend 4.2");
    assert_eq!(rep4_gz.get_compression(), BlendCompression::Gzip);
    assert_eq!(rep4_gz.get_objects(), rep4.get_objects());
    assert_eq!(rep4_gz.get_meshes(), rep4.get_meshes());

    let blend5: Vec<u8> = build_synthetic_blend(true);
    let rep5: BlendInspectionReport =
        BlendInspector::inspect_bytes(&blend5).expect("inspect blend 5.1");
    assert_eq!(rep5.get_blender_version_major(), 5);
    assert_eq!(rep5.get_blender_version_minor(), 1);
    assert_eq!(rep5.get_version_string(), "5.1");
    assert!(rep5.get_is_large_header_v5());
    assert_eq!(rep5.get_objects(), &vec!["SuzanneObj".to_string()]);
    assert_eq!(rep5.get_materials(), &vec!["PrincipledGold".to_string()]);
    assert!(rep5.get_warnings().is_empty());

    let zstd_stub: [u8; 8] = [0x28, 0xb5, 0x2f, 0xfd, 0, 0, 0, 0];
    assert!(BlendInspector::inspect_bytes(&zstd_stub).is_err());
    assert!(BlendInspector::inspect_bytes(b"SHORT").is_err());
}

#[test]
fn test_upgraded_obj_with_mtl_negative_indices_and_tangents() {
    let mtl: &str = "\
newmtl GoldPaint
Kd 0.9 0.7 0.2
Pm 0.95
Pr 0.15
newmtl EmissiveGlass
Kd 0.1 0.4 0.9
Ke 0.5 1.0 2.0
Ns 500.0
";
    let obj: &str = "\
mtllib sample.mtl
o TexturedQuad
v 0.0 0.0 0.0
v 1.0 0.0 0.0
v 1.0 1.0 0.0
v 0.0 1.0 0.0
vt 0.0 0.0
vt 1.0 0.0
vt 1.0 1.0
vt 0.0 1.0
vn 0.0 0.0 1.0
usemtl GoldPaint
f -4/-4/-1 -3/-3/-1 -2/-2/-1
usemtl EmissiveGlass
f 1/1/1 3/3/1 4/4/1
";
    let model: ImportedModel3D =
        ModelImporter3D::parse_obj_with_mtl(obj, Some(mtl), PbrMaterial::default())
            .expect("parse obj with mtl");
    assert_eq!(model.get_name(), "TexturedQuad");
    assert_eq!(model.get_total_triangles(), 2);
    let mesh: &Mesh3D = &model.get_meshes()[0].get_levels()[0];
    assert_eq!(mesh.get_sub_materials().len(), 2);
    assert_eq!(mesh.get_tri_materials(), &vec![1u16, 2u16]);
    assert!((mesh.get_vertices()[1].get_uv0()[0] - 1.0).abs() < 1e-4);
    assert!((mesh.get_vertices()[0].get_tangent()[3].abs() - 1.0).abs() < 1e-4);
}
