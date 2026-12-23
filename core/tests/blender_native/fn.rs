use super::*;

fn push_fixed_cstr(dst: &mut Vec<u8>, text: &str, fixed_len: usize) {
    let bytes: &[u8] = text.as_bytes();
    let copy_len: usize = bytes.len().min(fixed_len.saturating_sub(1));
    dst.extend_from_slice(&bytes[..copy_len]);
    dst.resize(dst.len() + (fixed_len - copy_len), 0);
}

fn push_id_header(dst: &mut Vec<u8>, name_with_prefix: &str) {
    dst.extend_from_slice(&0u64.to_le_bytes());
    dst.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(dst, name_with_prefix, 66);
}

fn push_list_base(dst: &mut Vec<u8>, first: u64, last: u64) {
    dst.extend_from_slice(&first.to_le_bytes());
    dst.extend_from_slice(&last.to_le_bytes());
}

fn wrap_gzip_stored(payload: &[u8]) -> Vec<u8> {
    let mut gz: Vec<u8> = vec![0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xff];
    let mut offset: usize = 0;
    while offset < payload.len() || (payload.is_empty() && offset == 0) {
        let remain: usize = payload.len().saturating_sub(offset);
        let chunk_len: usize = remain.min(65_535);
        let is_final: u8 = u8::from(offset + chunk_len >= payload.len());
        gz.push(is_final);
        let len_u16: u16 = chunk_len as u16;
        gz.extend_from_slice(&len_u16.to_le_bytes());
        gz.extend_from_slice(&(!len_u16).to_le_bytes());
        gz.extend_from_slice(&payload[offset..(offset + chunk_len)]);
        offset += chunk_len;
        if payload.is_empty() {
            break;
        }
    }
    let crc: u32 = compute_crc32(payload);
    gz.extend_from_slice(&crc.to_le_bytes());
    gz.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    gz
}

fn wrap_zstd_seekable_multiframe(payload: &[u8], chunk_size: usize) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut frame_entries: Vec<(u32, u32)> = Vec::new();
    let step: usize = chunk_size.clamp(64, 65_536);
    let mut offset: usize = 0;
    while offset < payload.len() {
        let end: usize = (offset + step).min(payload.len());
        let slice: &[u8] = &payload[offset..end];
        let frame_start: usize = out.len();
        out.extend_from_slice(&0xfd2f_b528u32.to_le_bytes());
        out.push(0xa0);
        out.extend_from_slice(&(slice.len() as u32).to_le_bytes());
        let bh: u32 = 1u32 | ((slice.len() as u32) << 3);
        out.push((bh & 0xff) as u8);
        out.push(((bh >> 8) & 0xff) as u8);
        out.push(((bh >> 16) & 0xff) as u8);
        out.extend_from_slice(slice);
        let comp_len: u32 = (out.len() - frame_start) as u32;
        frame_entries.push((comp_len, slice.len() as u32));
        offset = end;
    }
    let mut seek_body: Vec<u8> = Vec::new();
    for (c_sz, d_sz) in frame_entries.iter() {
        seek_body.extend_from_slice(&c_sz.to_le_bytes());
        seek_body.extend_from_slice(&d_sz.to_le_bytes());
    }
    seek_body.extend_from_slice(&(frame_entries.len() as u32).to_le_bytes());
    seek_body.push(0);
    seek_body.extend_from_slice(&0x8f92_eab1u32.to_le_bytes());
    out.extend_from_slice(&0x184d_2a5eu32.to_le_bytes());
    out.extend_from_slice(&(seek_body.len() as u32).to_le_bytes());
    out.extend_from_slice(&seek_body);
    out
}

fn adler32_bytes(data: &[u8]) -> u32 {
    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &b in data.iter() {
        s1 = (s1 + u32::from(b)) % 65_521;
        s2 = (s2 + s1) % 65_521;
    }
    (s2 << 16) | s1
}

fn push_png_chunk(dst: &mut Vec<u8>, tag: [u8; 4], data: &[u8]) {
    dst.extend_from_slice(&(data.len() as u32).to_be_bytes());
    dst.extend_from_slice(&tag);
    dst.extend_from_slice(data);
    let mut crc_buf: Vec<u8> = Vec::with_capacity(4 + data.len());
    crc_buf.extend_from_slice(&tag);
    crc_buf.extend_from_slice(data);
    let crc: u32 = compute_crc32(&crc_buf);
    dst.extend_from_slice(&crc.to_be_bytes());
}

fn build_minimal_png_2x2(rgba: [[u8; 4]; 4]) -> Vec<u8> {
    let mut png: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr: Vec<u8> = Vec::new();
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&2u32.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    push_png_chunk(&mut png, *b"IHDR", &ihdr);
    let mut raw: Vec<u8> = Vec::new();
    raw.push(0);
    raw.extend_from_slice(&rgba[0]);
    raw.extend_from_slice(&rgba[1]);
    raw.push(0);
    raw.extend_from_slice(&rgba[2]);
    raw.extend_from_slice(&rgba[3]);
    let mut zlib: Vec<u8> = vec![0x78, 0x01, 0x01];
    let len_u16: u16 = raw.len() as u16;
    zlib.extend_from_slice(&len_u16.to_le_bytes());
    zlib.extend_from_slice(&(!len_u16).to_le_bytes());
    zlib.extend_from_slice(&raw);
    zlib.extend_from_slice(&adler32_bytes(&raw).to_be_bytes());
    push_png_chunk(&mut png, *b"IDAT", &zlib);
    push_png_chunk(&mut png, *b"IEND", &[]);
    png
}

fn build_minimal_tga_2x2(rgba: [[u8; 4]; 4]) -> Vec<u8> {
    let mut tga: Vec<u8> = vec![0u8; 18];
    tga[2] = 2;
    tga[12..14].copy_from_slice(&2u16.to_le_bytes());
    tga[14..16].copy_from_slice(&2u16.to_le_bytes());
    tga[16] = 32;
    tga[17] = 0x20;
    for px in rgba.iter() {
        tga.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
    }
    tga
}

fn field_spec(type_name: &'static str, raw_name: &'static str) -> SyntheticSdnaFieldSpec {
    SyntheticSdnaFieldSpec {
        type_name,
        raw_name,
    }
}

fn register_common_blend_sdna(b: &mut SyntheticBlendBuilder) {
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "ID",
        fields: vec![
            field_spec("void", "*next"),
            field_spec("void", "*prev"),
            field_spec("char", "name[66]"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "ListBase",
        fields: vec![field_spec("void", "*first"), field_spec("void", "*last")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "RenderData",
        fields: vec![field_spec("short", "frs_sec")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "CustomDataLayer",
        fields: vec![
            field_spec("int", "type"),
            field_spec("char", "name[64]"),
            field_spec("void", "*data"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "CustomData",
        fields: vec![
            field_spec("CustomDataLayer", "*layers"),
            field_spec("int", "totlayer"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "MVert",
        fields: vec![field_spec("float", "co[3]"), field_spec("short", "no[3]")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "MPoly",
        fields: vec![
            field_spec("int", "loopstart"),
            field_spec("int", "totloop"),
            field_spec("short", "mat_nr"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "MLoop",
        fields: vec![field_spec("int", "v")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "MLoopUV",
        fields: vec![field_spec("float", "uv[2]")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "MLoopCol",
        fields: vec![
            field_spec("uchar", "r"),
            field_spec("uchar", "g"),
            field_spec("uchar", "b"),
            field_spec("uchar", "a"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "MDeformWeight",
        fields: vec![field_spec("int", "def_nr"), field_spec("float", "weight")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "MDeformVert",
        fields: vec![
            field_spec("MDeformWeight", "*dw"),
            field_spec("int", "totweight"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "KeyBlock",
        fields: vec![
            field_spec("KeyBlock", "*next"),
            field_spec("KeyBlock", "*prev"),
            field_spec("char", "name[64]"),
            field_spec("float", "curval"),
            field_spec("int", "totelem"),
            field_spec("void", "*data"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Key",
        fields: vec![field_spec("ID", "id"), field_spec("ListBase", "block")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Mesh",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("int", "totvert"),
            field_spec("int", "totpoly"),
            field_spec("int", "totloop"),
            field_spec("int", "verts_num"),
            field_spec("int", "faces_num"),
            field_spec("int", "corners_num"),
            field_spec("short", "totcol"),
            field_spec("void", "**mat"),
            field_spec("MVert", "*mvert"),
            field_spec("MPoly", "*mpoly"),
            field_spec("MLoop", "*mloop"),
            field_spec("MLoopUV", "*mloopuv"),
            field_spec("MLoopCol", "*mloopcol"),
            field_spec("MDeformVert", "*dvert"),
            field_spec("int", "*face_offset_indices"),
            field_spec("CustomData", "vdata"),
            field_spec("CustomData", "ldata"),
            field_spec("CustomData", "pdata"),
            field_spec("Key", "*key"),
            field_spec("ListBase", "vertex_group_names"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "PackedFile",
        fields: vec![field_spec("int", "size"), field_spec("void", "*data")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Image",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("PackedFile", "*packedfile"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bNodeSocketValueFloat",
        fields: vec![field_spec("float", "value")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bNodeSocketValueRGBA",
        fields: vec![field_spec("float", "value[4]")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bNodeSocket",
        fields: vec![
            field_spec("bNodeSocket", "*next"),
            field_spec("bNodeSocket", "*prev"),
            field_spec("char", "name[64]"),
            field_spec("void", "*default_value"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bNodeLink",
        fields: vec![
            field_spec("bNodeLink", "*next"),
            field_spec("bNodeLink", "*prev"),
            field_spec("void", "*fromnode"),
            field_spec("void", "*tosock"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bNode",
        fields: vec![
            field_spec("bNode", "*next"),
            field_spec("bNode", "*prev"),
            field_spec("char", "idname[64]"),
            field_spec("short", "type"),
            field_spec("ID", "*id"),
            field_spec("ListBase", "inputs"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bNodeTree",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("ListBase", "nodes"),
            field_spec("ListBase", "links"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Material",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("float", "r"),
            field_spec("float", "g"),
            field_spec("float", "b"),
            field_spec("float", "a"),
            field_spec("float", "metallic"),
            field_spec("float", "roughness"),
            field_spec("bNodeTree", "*nodetree"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Bone",
        fields: vec![
            field_spec("Bone", "*next"),
            field_spec("Bone", "*prev"),
            field_spec("char", "name[64]"),
            field_spec("ListBase", "childbase"),
            field_spec("float", "arm_mat[4][4]"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bArmature",
        fields: vec![field_spec("ID", "id"), field_spec("ListBase", "bonebase")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bDeformGroup",
        fields: vec![
            field_spec("bDeformGroup", "*next"),
            field_spec("bDeformGroup", "*prev"),
            field_spec("char", "name[64]"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "BezTriple",
        fields: vec![field_spec("float", "vec[3][3]")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "FCurve",
        fields: vec![
            field_spec("FCurve", "*next"),
            field_spec("FCurve", "*prev"),
            field_spec("char", "*rna_path"),
            field_spec("int", "array_index"),
            field_spec("int", "totvert"),
            field_spec("BezTriple", "*bezt"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "ActionChannelbag",
        fields: vec![
            field_spec("int", "fcurve_array_num"),
            field_spec("FCurve", "**fcurves"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "ActionStrip",
        fields: vec![
            field_spec("int", "channelbag_array_num"),
            field_spec("ActionChannelbag", "**channelbags"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "ActionLayer",
        fields: vec![
            field_spec("int", "strip_array_num"),
            field_spec("ActionStrip", "**strips"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "bAction",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("ListBase", "curves"),
            field_spec("int", "layer_array_num"),
            field_spec("ActionLayer", "**layers"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "AnimData",
        fields: vec![field_spec("bAction", "*action")],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Camera",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("char", "type"),
            field_spec("float", "lens"),
            field_spec("float", "sensor_x"),
            field_spec("float", "sensor_y"),
            field_spec("float", "ortho_scale"),
            field_spec("float", "clip_start"),
            field_spec("float", "clip_end"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Light",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("short", "type"),
            field_spec("float", "r"),
            field_spec("float", "g"),
            field_spec("float", "b"),
            field_spec("float", "energy"),
            field_spec("float", "spotsize"),
            field_spec("float", "spotblend"),
            field_spec("float", "area_size"),
            field_spec("float", "area_sizey"),
            field_spec("float", "cutoff_distance"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Object",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("short", "type"),
            field_spec("Object", "*parent"),
            field_spec("void", "*data"),
            field_spec("float", "obmat[4][4]"),
            field_spec("short", "restrictflag"),
            field_spec("ListBase", "defbase"),
            field_spec("AnimData", "*adt"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "CollectionObject",
        fields: vec![
            field_spec("CollectionObject", "*next"),
            field_spec("CollectionObject", "*prev"),
            field_spec("Object", "*ob"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "CollectionChild",
        fields: vec![
            field_spec("CollectionChild", "*next"),
            field_spec("CollectionChild", "*prev"),
            field_spec("Collection", "*collection"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Collection",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("ListBase", "gobject"),
            field_spec("ListBase", "children"),
        ],
    });
    let _: u32 = b.register_struct(SyntheticSdnaStructSpec {
        name: "Scene",
        fields: vec![
            field_spec("ID", "id"),
            field_spec("RenderData", "r"),
            field_spec("Collection", "*master_collection"),
        ],
    });
}

fn push_socket_float(
    b: &mut SyntheticBlendBuilder,
    addr: u64,
    next: u64,
    name: &str,
    val: f32,
) -> u64 {
    let val_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        val_addr,
        b.sdna_of("bNodeSocketValueFloat"),
        1,
        val.to_le_bytes().to_vec(),
    );
    let mut sock: Vec<u8> = Vec::new();
    sock.extend_from_slice(&next.to_le_bytes());
    sock.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(&mut sock, name, 64);
    sock.extend_from_slice(&val_addr.to_le_bytes());
    b.push_block(*b"DATA", addr, b.sdna_of("bNodeSocket"), 1, sock)
}

fn push_socket_rgba(
    b: &mut SyntheticBlendBuilder,
    addr: u64,
    next: u64,
    name: &str,
    rgba: [f32; 4],
) -> u64 {
    let val_addr: u64 = b.alloc_addr();
    let mut val_bytes: Vec<u8> = Vec::with_capacity(16);
    for lane in rgba {
        val_bytes.extend_from_slice(&lane.to_le_bytes());
    }
    let _: u64 = b.push_block(
        *b"DATA",
        val_addr,
        b.sdna_of("bNodeSocketValueRGBA"),
        1,
        val_bytes,
    );
    let mut sock: Vec<u8> = Vec::new();
    sock.extend_from_slice(&next.to_le_bytes());
    sock.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(&mut sock, name, 64);
    sock.extend_from_slice(&val_addr.to_le_bytes());
    b.push_block(*b"DATA", addr, b.sdna_of("bNodeSocket"), 1, sock)
}

fn push_fcurve_block(
    b: &mut SyntheticBlendBuilder,
    addr: u64,
    next: u64,
    rna_path: &str,
    array_index: i32,
    keys: &[(f32, f32)],
) -> u64 {
    let path_addr: u64 = b.push_cstr_block(rna_path);
    let mut bezt_bytes: Vec<u8> = Vec::with_capacity(keys.len() * 36);
    for &(frame, val) in keys.iter() {
        for slot in [0.0f32, 0.0, 0.0, frame, val, 0.0, 0.0, 0.0, 0.0] {
            bezt_bytes.extend_from_slice(&slot.to_le_bytes());
        }
    }
    let bezt_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        bezt_addr,
        b.sdna_of("BezTriple"),
        keys.len(),
        bezt_bytes,
    );
    let mut fc: Vec<u8> = Vec::new();
    fc.extend_from_slice(&next.to_le_bytes());
    fc.extend_from_slice(&0u64.to_le_bytes());
    fc.extend_from_slice(&path_addr.to_le_bytes());
    fc.extend_from_slice(&array_index.to_le_bytes());
    fc.extend_from_slice(&(keys.len() as i32).to_le_bytes());
    fc.extend_from_slice(&bezt_addr.to_le_bytes());
    b.push_block(*b"DATA", addr, b.sdna_of("FCurve"), 1, fc)
}

fn push_translation_mat4(dst: &mut Vec<u8>, tx: f32, ty: f32, tz: f32) {
    let cols: [f32; 16] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, tx, ty, tz, 1.0,
    ];
    for val in cols {
        dst.extend_from_slice(&val.to_le_bytes());
    }
}

fn build_synthetic_blend_3x_complete() -> Vec<u8> {
    let mut b: SyntheticBlendBuilder = SyntheticBlendBuilder::new(false, *b"306");
    register_common_blend_sdna(&mut b);
    let png_bytes: Vec<u8> = build_minimal_png_2x2([
        [255, 64, 32, 255],
        [32, 255, 64, 255],
        [32, 64, 255, 255],
        [240, 240, 240, 255],
    ]);
    let png_data_addr: u64 = b.push_raw_bytes(png_bytes.clone());
    let pf_addr: u64 = b.alloc_addr();
    let mut pf: Vec<u8> = Vec::new();
    pf.extend_from_slice(&(png_bytes.len() as i32).to_le_bytes());
    pf.extend_from_slice(&png_data_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", pf_addr, b.sdna_of("PackedFile"), 1, pf);
    let img_addr: u64 = b.alloc_addr();
    let mut img: Vec<u8> = Vec::new();
    push_id_header(&mut img, "IMAlbedoTex");
    img.extend_from_slice(&pf_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"IM\0\0", img_addr, b.sdna_of("Image"), 1, img);
    let s_base: u64 = b.alloc_addr();
    let s_metal: u64 = b.alloc_addr();
    let s_rough: u64 = b.alloc_addr();
    let s_ior: u64 = b.alloc_addr();
    let s_alpha: u64 = b.alloc_addr();
    let s_emis: u64 = b.alloc_addr();
    let s_emis_str: u64 = b.alloc_addr();
    let s_coat: u64 = b.alloc_addr();
    let s_coat_r: u64 = b.alloc_addr();
    let s_sheen: u64 = b.alloc_addr();
    let s_spec: u64 = b.alloc_addr();
    let s_trans: u64 = b.alloc_addr();
    let s_norm: u64 = b.alloc_addr();
    let _: u64 = push_socket_rgba(
        &mut b,
        s_base,
        s_metal,
        "Base Color",
        [0.85, 0.25, 0.15, 1.0],
    );
    let _: u64 = push_socket_float(&mut b, s_metal, s_rough, "Metallic", 0.72);
    let _: u64 = push_socket_float(&mut b, s_rough, s_ior, "Roughness", 0.31);
    let _: u64 = push_socket_float(&mut b, s_ior, s_alpha, "IOR", 1.55);
    let _: u64 = push_socket_float(&mut b, s_alpha, s_emis, "Alpha", 1.0);
    let _: u64 = push_socket_rgba(&mut b, s_emis, s_emis_str, "Emission", [0.1, 0.4, 0.9, 1.0]);
    let _: u64 = push_socket_float(&mut b, s_emis_str, s_coat, "Emission Strength", 2.5);
    let _: u64 = push_socket_float(&mut b, s_coat, s_coat_r, "Clearcoat", 0.6);
    let _: u64 = push_socket_float(&mut b, s_coat_r, s_sheen, "Clearcoat Roughness", 0.12);
    let _: u64 = push_socket_float(&mut b, s_sheen, s_spec, "Sheen", 0.35);
    let _: u64 = push_socket_float(&mut b, s_spec, s_trans, "Specular", 0.65);
    let _: u64 = push_socket_float(&mut b, s_trans, s_norm, "Transmission", 0.2);
    let _: u64 = push_socket_float(&mut b, s_norm, 0, "Normal", 1.0);
    let nm_str: u64 = b.alloc_addr();
    let nm_col: u64 = b.alloc_addr();
    let _: u64 = push_socket_float(&mut b, nm_str, nm_col, "Strength", 1.75);
    let _: u64 = push_socket_rgba(&mut b, nm_col, 0, "Color", [0.5, 0.5, 1.0, 1.0]);
    let node_bsdf: u64 = b.alloc_addr();
    let node_tex: u64 = b.alloc_addr();
    let node_nm: u64 = b.alloc_addr();
    let mut n1: Vec<u8> = Vec::new();
    n1.extend_from_slice(&node_tex.to_le_bytes());
    n1.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(&mut n1, "ShaderNodeBsdfPrincipled", 64);
    n1.extend_from_slice(&193i16.to_le_bytes());
    n1.extend_from_slice(&0u64.to_le_bytes());
    push_list_base(&mut n1, s_base, s_norm);
    let _: u64 = b.push_block(*b"DATA", node_bsdf, b.sdna_of("bNode"), 1, n1);
    let mut n2: Vec<u8> = Vec::new();
    n2.extend_from_slice(&node_nm.to_le_bytes());
    n2.extend_from_slice(&node_bsdf.to_le_bytes());
    push_fixed_cstr(&mut n2, "ShaderNodeTexImage", 64);
    n2.extend_from_slice(&143i16.to_le_bytes());
    n2.extend_from_slice(&img_addr.to_le_bytes());
    push_list_base(&mut n2, 0, 0);
    let _: u64 = b.push_block(*b"DATA", node_tex, b.sdna_of("bNode"), 1, n2);
    let mut n3: Vec<u8> = Vec::new();
    n3.extend_from_slice(&0u64.to_le_bytes());
    n3.extend_from_slice(&node_tex.to_le_bytes());
    push_fixed_cstr(&mut n3, "ShaderNodeNormalMap", 64);
    n3.extend_from_slice(&192i16.to_le_bytes());
    n3.extend_from_slice(&0u64.to_le_bytes());
    push_list_base(&mut n3, nm_str, nm_col);
    let _: u64 = b.push_block(*b"DATA", node_nm, b.sdna_of("bNode"), 1, n3);
    let lnk1: u64 = b.alloc_addr();
    let lnk2: u64 = b.alloc_addr();
    let lnk3: u64 = b.alloc_addr();
    let mut l1: Vec<u8> = Vec::new();
    l1.extend_from_slice(&lnk2.to_le_bytes());
    l1.extend_from_slice(&0u64.to_le_bytes());
    l1.extend_from_slice(&node_tex.to_le_bytes());
    l1.extend_from_slice(&s_base.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", lnk1, b.sdna_of("bNodeLink"), 1, l1);
    let mut l2: Vec<u8> = Vec::new();
    l2.extend_from_slice(&lnk3.to_le_bytes());
    l2.extend_from_slice(&lnk1.to_le_bytes());
    l2.extend_from_slice(&node_nm.to_le_bytes());
    l2.extend_from_slice(&s_norm.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", lnk2, b.sdna_of("bNodeLink"), 1, l2);
    let mut l3: Vec<u8> = Vec::new();
    l3.extend_from_slice(&0u64.to_le_bytes());
    l3.extend_from_slice(&lnk2.to_le_bytes());
    l3.extend_from_slice(&node_tex.to_le_bytes());
    l3.extend_from_slice(&nm_col.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", lnk3, b.sdna_of("bNodeLink"), 1, l3);
    let ntree_addr: u64 = b.alloc_addr();
    let mut ntree: Vec<u8> = Vec::new();
    push_id_header(&mut ntree, "NTShaderTree");
    push_list_base(&mut ntree, node_bsdf, node_nm);
    push_list_base(&mut ntree, lnk1, lnk3);
    let _: u64 = b.push_block(*b"DATA", ntree_addr, b.sdna_of("bNodeTree"), 1, ntree);
    let mat_addr: u64 = b.alloc_addr();
    let mut mat: Vec<u8> = Vec::new();
    push_id_header(&mut mat, "MAHeroMetal");
    mat.extend_from_slice(&0.5f32.to_le_bytes());
    mat.extend_from_slice(&0.5f32.to_le_bytes());
    mat.extend_from_slice(&0.5f32.to_le_bytes());
    mat.extend_from_slice(&1.0f32.to_le_bytes());
    mat.extend_from_slice(&0.1f32.to_le_bytes());
    mat.extend_from_slice(&0.5f32.to_le_bytes());
    mat.extend_from_slice(&ntree_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"MA\0\0", mat_addr, b.sdna_of("Material"), 1, mat);
    let mat_arr_addr: u64 = b.push_raw_bytes(mat_addr.to_le_bytes().to_vec());
    let verts_zup: [[f32; 3]; 5] = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [2.5, 1.5, 0.5],
        [1.0, 2.5, 1.0],
        [-0.5, 1.0, 0.5],
    ];
    let mut mvert_bytes: Vec<u8> = Vec::new();
    for v in verts_zup.iter() {
        for c in v.iter() {
            mvert_bytes.extend_from_slice(&c.to_le_bytes());
        }
        mvert_bytes.extend_from_slice(&0i16.to_le_bytes());
        mvert_bytes.extend_from_slice(&0i16.to_le_bytes());
        mvert_bytes.extend_from_slice(&32_767i16.to_le_bytes());
    }
    let mvert_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(*b"DATA", mvert_addr, b.sdna_of("MVert"), 5, mvert_bytes);
    let mut mpoly_bytes: Vec<u8> = Vec::new();
    mpoly_bytes.extend_from_slice(&0i32.to_le_bytes());
    mpoly_bytes.extend_from_slice(&5i32.to_le_bytes());
    mpoly_bytes.extend_from_slice(&0i16.to_le_bytes());
    let mpoly_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(*b"DATA", mpoly_addr, b.sdna_of("MPoly"), 1, mpoly_bytes);
    let mut mloop_bytes: Vec<u8> = Vec::new();
    for idx in 0i32..5i32 {
        mloop_bytes.extend_from_slice(&idx.to_le_bytes());
    }
    let mloop_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(*b"DATA", mloop_addr, b.sdna_of("MLoop"), 5, mloop_bytes);
    let mut muv_bytes: Vec<u8> = Vec::new();
    for idx in 0..5 {
        let u: f32 = (idx as f32) * 0.2;
        let v: f32 = 1.0 - u;
        muv_bytes.extend_from_slice(&u.to_le_bytes());
        muv_bytes.extend_from_slice(&v.to_le_bytes());
    }
    let muv_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(*b"DATA", muv_addr, b.sdna_of("MLoopUV"), 5, muv_bytes);
    let mut mcol_bytes: Vec<u8> = Vec::new();
    for idx in 0..5u8 {
        mcol_bytes.extend_from_slice(&[200, 100 + idx * 10, 50, 255]);
    }
    let mcol_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(*b"DATA", mcol_addr, b.sdna_of("MLoopCol"), 5, mcol_bytes);
    let mut dvert_bytes: Vec<u8> = Vec::new();
    for v_idx in 0..5 {
        let mut dw_bytes: Vec<u8> = Vec::new();
        let w0: f32 = if v_idx < 2 { 0.8 } else { 0.25 };
        let w1: f32 = 1.0 - w0;
        dw_bytes.extend_from_slice(&0i32.to_le_bytes());
        dw_bytes.extend_from_slice(&w0.to_le_bytes());
        dw_bytes.extend_from_slice(&1i32.to_le_bytes());
        dw_bytes.extend_from_slice(&w1.to_le_bytes());
        let dw_addr: u64 = b.alloc_addr();
        let _: u64 = b.push_block(*b"DATA", dw_addr, b.sdna_of("MDeformWeight"), 2, dw_bytes);
        dvert_bytes.extend_from_slice(&dw_addr.to_le_bytes());
        dvert_bytes.extend_from_slice(&2i32.to_le_bytes());
    }
    let dvert_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        dvert_addr,
        b.sdna_of("MDeformVert"),
        5,
        dvert_bytes,
    );
    let mesh_addr: u64 = b.alloc_addr();
    let mut mesh: Vec<u8> = Vec::new();
    push_id_header(&mut mesh, "MEPentagonMesh");
    mesh.extend_from_slice(&5i32.to_le_bytes());
    mesh.extend_from_slice(&1i32.to_le_bytes());
    mesh.extend_from_slice(&5i32.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&1i16.to_le_bytes());
    mesh.extend_from_slice(&mat_arr_addr.to_le_bytes());
    mesh.extend_from_slice(&mvert_addr.to_le_bytes());
    mesh.extend_from_slice(&mpoly_addr.to_le_bytes());
    mesh.extend_from_slice(&mloop_addr.to_le_bytes());
    mesh.extend_from_slice(&muv_addr.to_le_bytes());
    mesh.extend_from_slice(&mcol_addr.to_le_bytes());
    mesh.extend_from_slice(&dvert_addr.to_le_bytes());
    mesh.extend_from_slice(&0u64.to_le_bytes());
    mesh.extend_from_slice(&0u64.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0u64.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0u64.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0u64.to_le_bytes());
    push_list_base(&mut mesh, 0, 0);
    let _: u64 = b.push_block(*b"ME\0\0", mesh_addr, b.sdna_of("Mesh"), 1, mesh);
    let tip_bone_addr: u64 = b.alloc_addr();
    let mut tip_bone: Vec<u8> = Vec::new();
    tip_bone.extend_from_slice(&0u64.to_le_bytes());
    tip_bone.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(&mut tip_bone, "TipBone", 64);
    push_list_base(&mut tip_bone, 0, 0);
    push_translation_mat4(&mut tip_bone, 0.0, 0.0, 2.0);
    let _: u64 = b.push_block(*b"DATA", tip_bone_addr, b.sdna_of("Bone"), 1, tip_bone);
    let root_bone_addr: u64 = b.alloc_addr();
    let mut root_bone: Vec<u8> = Vec::new();
    root_bone.extend_from_slice(&0u64.to_le_bytes());
    root_bone.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(&mut root_bone, "RootBone", 64);
    push_list_base(&mut root_bone, tip_bone_addr, tip_bone_addr);
    push_translation_mat4(&mut root_bone, 0.0, 0.0, 1.0);
    let _: u64 = b.push_block(*b"DATA", root_bone_addr, b.sdna_of("Bone"), 1, root_bone);
    let arm_addr: u64 = b.alloc_addr();
    let mut arm: Vec<u8> = Vec::new();
    push_id_header(&mut arm, "ARHeroRig");
    push_list_base(&mut arm, root_bone_addr, root_bone_addr);
    let _: u64 = b.push_block(*b"AR\0\0", arm_addr, b.sdna_of("bArmature"), 1, arm);
    let vg1_addr: u64 = b.alloc_addr();
    let vg0_addr: u64 = b.alloc_addr();
    let mut vg1: Vec<u8> = Vec::new();
    vg1.extend_from_slice(&0u64.to_le_bytes());
    vg1.extend_from_slice(&vg0_addr.to_le_bytes());
    push_fixed_cstr(&mut vg1, "TipBone", 64);
    let _: u64 = b.push_block(*b"DATA", vg1_addr, b.sdna_of("bDeformGroup"), 1, vg1);
    let mut vg0: Vec<u8> = Vec::new();
    vg0.extend_from_slice(&vg1_addr.to_le_bytes());
    vg0.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(&mut vg0, "RootBone", 64);
    let _: u64 = b.push_block(*b"DATA", vg0_addr, b.sdna_of("bDeformGroup"), 1, vg0);
    let fc_loc_z: u64 = b.alloc_addr();
    let fc_rot_x: u64 = b.alloc_addr();
    let fc_bone_q: u64 = b.alloc_addr();
    let _: u64 = push_fcurve_block(
        &mut b,
        fc_loc_z,
        fc_rot_x,
        "location",
        2,
        &[(0.0, 0.0), (24.0, 4.0)],
    );
    let _: u64 = push_fcurve_block(
        &mut b,
        fc_rot_x,
        fc_bone_q,
        "rotation_euler",
        0,
        &[(0.0, 0.0), (24.0, 1.570_796_4)],
    );
    let _: u64 = push_fcurve_block(
        &mut b,
        fc_bone_q,
        0,
        "pose.bones[\"TipBone\"].rotation_quaternion",
        0,
        &[(0.0, 1.0), (24.0, 0.707_106_77)],
    );
    let action_addr: u64 = b.alloc_addr();
    let mut act: Vec<u8> = Vec::new();
    push_id_header(&mut act, "ACWalkCycle");
    push_list_base(&mut act, fc_loc_z, fc_bone_q);
    act.extend_from_slice(&0i32.to_le_bytes());
    act.extend_from_slice(&0u64.to_le_bytes());
    let _: u64 = b.push_block(*b"AC\0\0", action_addr, b.sdna_of("bAction"), 1, act);
    let adt_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        adt_addr,
        b.sdna_of("AnimData"),
        1,
        action_addr.to_le_bytes().to_vec(),
    );
    let cam_addr: u64 = b.alloc_addr();
    let mut cam: Vec<u8> = Vec::new();
    push_id_header(&mut cam, "CAMainCam");
    cam.push(0);
    cam.extend_from_slice(&35.0f32.to_le_bytes());
    cam.extend_from_slice(&36.0f32.to_le_bytes());
    cam.extend_from_slice(&24.0f32.to_le_bytes());
    cam.extend_from_slice(&6.0f32.to_le_bytes());
    cam.extend_from_slice(&0.2f32.to_le_bytes());
    cam.extend_from_slice(&500.0f32.to_le_bytes());
    let _: u64 = b.push_block(*b"CA\0\0", cam_addr, b.sdna_of("Camera"), 1, cam);
    let light_addr: u64 = b.alloc_addr();
    let mut light: Vec<u8> = Vec::new();
    push_id_header(&mut light, "LASpotKey");
    light.extend_from_slice(&2i16.to_le_bytes());
    light.extend_from_slice(&1.0f32.to_le_bytes());
    light.extend_from_slice(&0.9f32.to_le_bytes());
    light.extend_from_slice(&0.7f32.to_le_bytes());
    light.extend_from_slice(&120.0f32.to_le_bytes());
    light.extend_from_slice(&0.8f32.to_le_bytes());
    light.extend_from_slice(&0.25f32.to_le_bytes());
    light.extend_from_slice(&1.0f32.to_le_bytes());
    light.extend_from_slice(&1.0f32.to_le_bytes());
    light.extend_from_slice(&25.0f32.to_le_bytes());
    let _: u64 = b.push_block(*b"LA\0\0", light_addr, b.sdna_of("Light"), 1, light);
    let ob_arm_addr: u64 = b.alloc_addr();
    let mut ob_arm: Vec<u8> = Vec::new();
    push_id_header(&mut ob_arm, "OBHeroRigObj");
    ob_arm.extend_from_slice(&25i16.to_le_bytes());
    ob_arm.extend_from_slice(&0u64.to_le_bytes());
    ob_arm.extend_from_slice(&arm_addr.to_le_bytes());
    push_translation_mat4(&mut ob_arm, 0.0, 2.0, 3.0);
    ob_arm.extend_from_slice(&0i16.to_le_bytes());
    push_list_base(&mut ob_arm, 0, 0);
    ob_arm.extend_from_slice(&0u64.to_le_bytes());
    let _: u64 = b.push_block(*b"OB\0\0", ob_arm_addr, b.sdna_of("Object"), 1, ob_arm);
    let ob_mesh_addr: u64 = b.alloc_addr();
    let mut ob_mesh: Vec<u8> = Vec::new();
    push_id_header(&mut ob_mesh, "OBHeroPentagon");
    ob_mesh.extend_from_slice(&1i16.to_le_bytes());
    ob_mesh.extend_from_slice(&ob_arm_addr.to_le_bytes());
    ob_mesh.extend_from_slice(&mesh_addr.to_le_bytes());
    push_translation_mat4(&mut ob_mesh, 1.0, 2.0, 4.0);
    ob_mesh.extend_from_slice(&0i16.to_le_bytes());
    push_list_base(&mut ob_mesh, vg0_addr, vg1_addr);
    ob_mesh.extend_from_slice(&adt_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"OB\0\0", ob_mesh_addr, b.sdna_of("Object"), 1, ob_mesh);
    let ob_cam_addr: u64 = b.alloc_addr();
    let mut ob_cam: Vec<u8> = Vec::new();
    push_id_header(&mut ob_cam, "OBMainCamObj");
    ob_cam.extend_from_slice(&11i16.to_le_bytes());
    ob_cam.extend_from_slice(&0u64.to_le_bytes());
    ob_cam.extend_from_slice(&cam_addr.to_le_bytes());
    push_translation_mat4(&mut ob_cam, 0.0, -5.0, 2.0);
    ob_cam.extend_from_slice(&0i16.to_le_bytes());
    push_list_base(&mut ob_cam, 0, 0);
    ob_cam.extend_from_slice(&0u64.to_le_bytes());
    let _: u64 = b.push_block(*b"OB\0\0", ob_cam_addr, b.sdna_of("Object"), 1, ob_cam);
    let ob_light_addr: u64 = b.alloc_addr();
    let mut ob_light: Vec<u8> = Vec::new();
    push_id_header(&mut ob_light, "OBSpotKeyObj");
    ob_light.extend_from_slice(&10i16.to_le_bytes());
    ob_light.extend_from_slice(&0u64.to_le_bytes());
    ob_light.extend_from_slice(&light_addr.to_le_bytes());
    push_translation_mat4(&mut ob_light, 3.0, -2.0, 6.0);
    ob_light.extend_from_slice(&0i16.to_le_bytes());
    push_list_base(&mut ob_light, 0, 0);
    ob_light.extend_from_slice(&0u64.to_le_bytes());
    let _: u64 = b.push_block(*b"OB\0\0", ob_light_addr, b.sdna_of("Object"), 1, ob_light);
    let co_mesh: u64 = b.alloc_addr();
    let mut co_buf: Vec<u8> = Vec::new();
    co_buf.extend_from_slice(&0u64.to_le_bytes());
    co_buf.extend_from_slice(&0u64.to_le_bytes());
    co_buf.extend_from_slice(&ob_mesh_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", co_mesh, b.sdna_of("CollectionObject"), 1, co_buf);
    let hero_col_addr: u64 = b.alloc_addr();
    let mut hero_col: Vec<u8> = Vec::new();
    push_id_header(&mut hero_col, "GRHeroCollection");
    push_list_base(&mut hero_col, co_mesh, co_mesh);
    push_list_base(&mut hero_col, 0, 0);
    let _: u64 = b.push_block(
        *b"GR\0\0",
        hero_col_addr,
        b.sdna_of("Collection"),
        1,
        hero_col,
    );
    let cc_addr: u64 = b.alloc_addr();
    let mut cc_buf: Vec<u8> = Vec::new();
    cc_buf.extend_from_slice(&0u64.to_le_bytes());
    cc_buf.extend_from_slice(&0u64.to_le_bytes());
    cc_buf.extend_from_slice(&hero_col_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", cc_addr, b.sdna_of("CollectionChild"), 1, cc_buf);
    let master_col_addr: u64 = b.alloc_addr();
    let mut master_col: Vec<u8> = Vec::new();
    push_id_header(&mut master_col, "GRScene Collection");
    push_list_base(&mut master_col, 0, 0);
    push_list_base(&mut master_col, cc_addr, cc_addr);
    let _: u64 = b.push_block(
        *b"GR\0\0",
        master_col_addr,
        b.sdna_of("Collection"),
        1,
        master_col,
    );
    let scene_addr: u64 = b.alloc_addr();
    let mut sc: Vec<u8> = Vec::new();
    push_id_header(&mut sc, "SCStudio3x");
    sc.extend_from_slice(&24i16.to_le_bytes());
    sc.extend_from_slice(&master_col_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"SC\0\0", scene_addr, b.sdna_of("Scene"), 1, sc);
    b.finish()
}

fn build_synthetic_blend_5x_customdata_complete() -> Vec<u8> {
    let mut b: SyntheticBlendBuilder = SyntheticBlendBuilder::new(true, *b"501");
    register_common_blend_sdna(&mut b);
    let tga_bytes: Vec<u8> = build_minimal_tga_2x2([
        [10, 220, 120, 255],
        [20, 180, 210, 255],
        [240, 140, 30, 255],
        [255, 255, 255, 255],
    ]);
    let tga_data_addr: u64 = b.push_raw_bytes(tga_bytes.clone());
    let pf_addr: u64 = b.alloc_addr();
    let mut pf: Vec<u8> = Vec::new();
    pf.extend_from_slice(&(tga_bytes.len() as i32).to_le_bytes());
    pf.extend_from_slice(&tga_data_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", pf_addr, b.sdna_of("PackedFile"), 1, pf);
    let img_addr: u64 = b.alloc_addr();
    let mut img: Vec<u8> = Vec::new();
    push_id_header(&mut img, "IMPackedTga");
    img.extend_from_slice(&pf_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"IM\0\0", img_addr, b.sdna_of("Image"), 1, img);
    let s_bc: u64 = b.alloc_addr();
    let s_em: u64 = b.alloc_addr();
    let s_cw: u64 = b.alloc_addr();
    let s_cr: u64 = b.alloc_addr();
    let s_sw: u64 = b.alloc_addr();
    let s_sp: u64 = b.alloc_addr();
    let s_tw: u64 = b.alloc_addr();
    let _: u64 = push_socket_rgba(&mut b, s_bc, s_em, "Base Color", [0.2, 0.7, 0.9, 1.0]);
    let _: u64 = push_socket_rgba(&mut b, s_em, s_cw, "Emission Color", [0.8, 0.3, 0.1, 1.0]);
    let _: u64 = push_socket_float(&mut b, s_cw, s_cr, "Coat Weight", 0.85);
    let _: u64 = push_socket_float(&mut b, s_cr, s_sw, "Coat Roughness", 0.08);
    let _: u64 = push_socket_float(&mut b, s_sw, s_sp, "Sheen Weight", 0.45);
    let _: u64 = push_socket_float(&mut b, s_sp, s_tw, "Specular IOR Level", 0.8);
    let _: u64 = push_socket_float(&mut b, s_tw, 0, "Transmission Weight", 0.5);
    let n_bsdf: u64 = b.alloc_addr();
    let n_tex: u64 = b.alloc_addr();
    let mut n1: Vec<u8> = Vec::new();
    n1.extend_from_slice(&n_tex.to_le_bytes());
    n1.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(&mut n1, "ShaderNodeBsdfPrincipled", 64);
    n1.extend_from_slice(&193i16.to_le_bytes());
    n1.extend_from_slice(&0u64.to_le_bytes());
    push_list_base(&mut n1, s_bc, s_tw);
    let _: u64 = b.push_block(*b"DATA", n_bsdf, b.sdna_of("bNode"), 1, n1);
    let mut n2: Vec<u8> = Vec::new();
    n2.extend_from_slice(&0u64.to_le_bytes());
    n2.extend_from_slice(&n_bsdf.to_le_bytes());
    push_fixed_cstr(&mut n2, "ShaderNodeTexImage", 64);
    n2.extend_from_slice(&143i16.to_le_bytes());
    n2.extend_from_slice(&img_addr.to_le_bytes());
    push_list_base(&mut n2, 0, 0);
    let _: u64 = b.push_block(*b"DATA", n_tex, b.sdna_of("bNode"), 1, n2);
    let lnk: u64 = b.alloc_addr();
    let mut lbuf: Vec<u8> = Vec::new();
    lbuf.extend_from_slice(&0u64.to_le_bytes());
    lbuf.extend_from_slice(&0u64.to_le_bytes());
    lbuf.extend_from_slice(&n_tex.to_le_bytes());
    lbuf.extend_from_slice(&s_bc.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", lnk, b.sdna_of("bNodeLink"), 1, lbuf);
    let ntree_addr: u64 = b.alloc_addr();
    let mut ntree: Vec<u8> = Vec::new();
    push_id_header(&mut ntree, "NTModernV5");
    push_list_base(&mut ntree, n_bsdf, n_tex);
    push_list_base(&mut ntree, lnk, lnk);
    let _: u64 = b.push_block(*b"DATA", ntree_addr, b.sdna_of("bNodeTree"), 1, ntree);
    let mat_addr: u64 = b.alloc_addr();
    let mut mat: Vec<u8> = Vec::new();
    push_id_header(&mut mat, "MAV5GlassCoat");
    for v in [0.1f32, 0.2, 0.3, 1.0, 0.0, 0.2] {
        mat.extend_from_slice(&v.to_le_bytes());
    }
    mat.extend_from_slice(&ntree_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"MA\0\0", mat_addr, b.sdna_of("Material"), 1, mat);
    let mat_arr_addr: u64 = b.push_raw_bytes(mat_addr.to_le_bytes().to_vec());
    let mut pos_bytes: Vec<u8> = Vec::new();
    let quad_zup: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    for p in quad_zup.iter() {
        for c in p.iter() {
            pos_bytes.extend_from_slice(&c.to_le_bytes());
        }
    }
    let pos_addr: u64 = b.push_raw_bytes(pos_bytes);
    let mut vlayers: Vec<u8> = Vec::new();
    vlayers.extend_from_slice(&48i32.to_le_bytes());
    push_fixed_cstr(&mut vlayers, "position", 64);
    vlayers.extend_from_slice(&pos_addr.to_le_bytes());
    let vlayers_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        vlayers_addr,
        b.sdna_of("CustomDataLayer"),
        1,
        vlayers,
    );
    let mut corner_bytes: Vec<u8> = Vec::new();
    for c in [0i32, 1, 2, 3] {
        corner_bytes.extend_from_slice(&c.to_le_bytes());
    }
    let corner_addr: u64 = b.push_raw_bytes(corner_bytes);
    let mut uv_bytes: Vec<u8> = Vec::new();
    for uv in [[0.0f32, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
        uv_bytes.extend_from_slice(&uv[0].to_le_bytes());
        uv_bytes.extend_from_slice(&uv[1].to_le_bytes());
    }
    let uv_addr: u64 = b.push_raw_bytes(uv_bytes);
    let col_addr: u64 = b.push_raw_bytes(vec![
        255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
    ]);
    let mut llayers: Vec<u8> = Vec::new();
    llayers.extend_from_slice(&10i32.to_le_bytes());
    push_fixed_cstr(&mut llayers, ".corner_vert", 64);
    llayers.extend_from_slice(&corner_addr.to_le_bytes());
    llayers.extend_from_slice(&49i32.to_le_bytes());
    push_fixed_cstr(&mut llayers, "UVMap", 64);
    llayers.extend_from_slice(&uv_addr.to_le_bytes());
    llayers.extend_from_slice(&50i32.to_le_bytes());
    push_fixed_cstr(&mut llayers, "Color", 64);
    llayers.extend_from_slice(&col_addr.to_le_bytes());
    let llayers_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        llayers_addr,
        b.sdna_of("CustomDataLayer"),
        3,
        llayers,
    );
    let mut face_off_bytes: Vec<u8> = Vec::new();
    face_off_bytes.extend_from_slice(&0i32.to_le_bytes());
    face_off_bytes.extend_from_slice(&4i32.to_le_bytes());
    let face_off_addr: u64 = b.push_raw_bytes(face_off_bytes);
    let mut kb_basis_pos: Vec<u8> = Vec::new();
    let mut kb_smile_pos: Vec<u8> = Vec::new();
    for (idx, p) in quad_zup.iter().enumerate() {
        for c in p.iter() {
            kb_basis_pos.extend_from_slice(&c.to_le_bytes());
        }
        let dz: f32 = if idx >= 2 { 0.5 } else { 0.0 };
        kb_smile_pos.extend_from_slice(&p[0].to_le_bytes());
        kb_smile_pos.extend_from_slice(&p[1].to_le_bytes());
        kb_smile_pos.extend_from_slice(&(p[2] + dz).to_le_bytes());
    }
    let kb_basis_data: u64 = b.push_raw_bytes(kb_basis_pos);
    let kb_smile_data: u64 = b.push_raw_bytes(kb_smile_pos);
    let kb_smile_addr: u64 = b.alloc_addr();
    let kb_basis_addr: u64 = b.alloc_addr();
    let mut kbs: Vec<u8> = Vec::new();
    kbs.extend_from_slice(&0u64.to_le_bytes());
    kbs.extend_from_slice(&kb_basis_addr.to_le_bytes());
    push_fixed_cstr(&mut kbs, "Smile", 64);
    kbs.extend_from_slice(&0.4f32.to_le_bytes());
    kbs.extend_from_slice(&4i32.to_le_bytes());
    kbs.extend_from_slice(&kb_smile_data.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", kb_smile_addr, b.sdna_of("KeyBlock"), 1, kbs);
    let mut kbb: Vec<u8> = Vec::new();
    kbb.extend_from_slice(&kb_smile_addr.to_le_bytes());
    kbb.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(&mut kbb, "Basis", 64);
    kbb.extend_from_slice(&0.0f32.to_le_bytes());
    kbb.extend_from_slice(&4i32.to_le_bytes());
    kbb.extend_from_slice(&kb_basis_data.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", kb_basis_addr, b.sdna_of("KeyBlock"), 1, kbb);
    let key_addr: u64 = b.alloc_addr();
    let mut key_buf: Vec<u8> = Vec::new();
    push_id_header(&mut key_buf, "KEFaceKeys");
    push_list_base(&mut key_buf, kb_basis_addr, kb_smile_addr);
    let _: u64 = b.push_block(*b"KE\0\0", key_addr, b.sdna_of("Key"), 1, key_buf);
    let mesh_addr: u64 = b.alloc_addr();
    let mut mesh: Vec<u8> = Vec::new();
    push_id_header(&mut mesh, "MEQuadV5");
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&4i32.to_le_bytes());
    mesh.extend_from_slice(&1i32.to_le_bytes());
    mesh.extend_from_slice(&4i32.to_le_bytes());
    mesh.extend_from_slice(&1i16.to_le_bytes());
    mesh.extend_from_slice(&mat_arr_addr.to_le_bytes());
    for _ in 0..6 {
        mesh.extend_from_slice(&0u64.to_le_bytes());
    }
    mesh.extend_from_slice(&face_off_addr.to_le_bytes());
    mesh.extend_from_slice(&vlayers_addr.to_le_bytes());
    mesh.extend_from_slice(&1i32.to_le_bytes());
    mesh.extend_from_slice(&llayers_addr.to_le_bytes());
    mesh.extend_from_slice(&3i32.to_le_bytes());
    mesh.extend_from_slice(&0u64.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&key_addr.to_le_bytes());
    push_list_base(&mut mesh, 0, 0);
    let _: u64 = b.push_block(*b"ME\0\0", mesh_addr, b.sdna_of("Mesh"), 1, mesh);
    let fc_smile: u64 = b.alloc_addr();
    let _: u64 = push_fcurve_block(
        &mut b,
        fc_smile,
        0,
        "key_blocks[\"Smile\"].value",
        0,
        &[(0.0, 0.0), (30.0, 1.0)],
    );
    let fc_ptr_arr: u64 = b.push_raw_bytes(fc_smile.to_le_bytes().to_vec());
    let cb_addr: u64 = b.alloc_addr();
    let mut cb: Vec<u8> = Vec::new();
    cb.extend_from_slice(&1i32.to_le_bytes());
    cb.extend_from_slice(&fc_ptr_arr.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", cb_addr, b.sdna_of("ActionChannelbag"), 1, cb);
    let cb_ptr_arr: u64 = b.push_raw_bytes(cb_addr.to_le_bytes().to_vec());
    let strip_addr: u64 = b.alloc_addr();
    let mut strip: Vec<u8> = Vec::new();
    strip.extend_from_slice(&1i32.to_le_bytes());
    strip.extend_from_slice(&cb_ptr_arr.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", strip_addr, b.sdna_of("ActionStrip"), 1, strip);
    let strip_ptr_arr: u64 = b.push_raw_bytes(strip_addr.to_le_bytes().to_vec());
    let layer_addr: u64 = b.alloc_addr();
    let mut layer: Vec<u8> = Vec::new();
    layer.extend_from_slice(&1i32.to_le_bytes());
    layer.extend_from_slice(&strip_ptr_arr.to_le_bytes());
    let _: u64 = b.push_block(*b"DATA", layer_addr, b.sdna_of("ActionLayer"), 1, layer);
    let layer_ptr_arr: u64 = b.push_raw_bytes(layer_addr.to_le_bytes().to_vec());
    let act_addr: u64 = b.alloc_addr();
    let mut act: Vec<u8> = Vec::new();
    push_id_header(&mut act, "ACLayeredSmile");
    push_list_base(&mut act, 0, 0);
    act.extend_from_slice(&1i32.to_le_bytes());
    act.extend_from_slice(&layer_ptr_arr.to_le_bytes());
    let _: u64 = b.push_block(*b"AC\0\0", act_addr, b.sdna_of("bAction"), 1, act);
    let adt_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        adt_addr,
        b.sdna_of("AnimData"),
        1,
        act_addr.to_le_bytes().to_vec(),
    );
    let ob_addr: u64 = b.alloc_addr();
    let mut ob: Vec<u8> = Vec::new();
    push_id_header(&mut ob, "OBFaceQuadV5");
    ob.extend_from_slice(&1i16.to_le_bytes());
    ob.extend_from_slice(&0u64.to_le_bytes());
    ob.extend_from_slice(&mesh_addr.to_le_bytes());
    push_translation_mat4(&mut ob, 0.0, 0.0, 0.0);
    ob.extend_from_slice(&0i16.to_le_bytes());
    push_list_base(&mut ob, 0, 0);
    ob.extend_from_slice(&adt_addr.to_le_bytes());
    let _: u64 = b.push_block(*b"OB\0\0", ob_addr, b.sdna_of("Object"), 1, ob);
    let scene_addr: u64 = b.alloc_addr();
    let mut sc: Vec<u8> = Vec::new();
    push_id_header(&mut sc, "SCBlender5Scene");
    sc.extend_from_slice(&30i16.to_le_bytes());
    sc.extend_from_slice(&0u64.to_le_bytes());
    let _: u64 = b.push_block(*b"SC\0\0", scene_addr, b.sdna_of("Scene"), 1, sc);
    b.finish()
}

fn build_synthetic_blend_50k_tris() -> Vec<u8> {
    let mut b: SyntheticBlendBuilder = SyntheticBlendBuilder::new(true, *b"501");
    register_common_blend_sdna(&mut b);
    let grid: usize = 160;
    let quad_count: usize = 25_000;
    let vert_count: usize = (grid + 1) * (grid + 1);
    let mut pos_bytes: Vec<u8> = Vec::with_capacity(vert_count * 12);
    for r in 0..=grid {
        for c in 0..=grid {
            let x: f32 = (c as f32) * 0.1;
            let y: f32 = (r as f32) * 0.1;
            let z: f32 = ((x * 0.5).sin() * (y * 0.5).cos()) * 0.25;
            pos_bytes.extend_from_slice(&x.to_le_bytes());
            pos_bytes.extend_from_slice(&y.to_le_bytes());
            pos_bytes.extend_from_slice(&z.to_le_bytes());
        }
    }
    let pos_addr: u64 = b.push_raw_bytes(pos_bytes);
    let mut vlayers: Vec<u8> = Vec::new();
    vlayers.extend_from_slice(&48i32.to_le_bytes());
    push_fixed_cstr(&mut vlayers, "position", 64);
    vlayers.extend_from_slice(&pos_addr.to_le_bytes());
    let vlayers_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        vlayers_addr,
        b.sdna_of("CustomDataLayer"),
        1,
        vlayers,
    );
    let mut corner_bytes: Vec<u8> = Vec::with_capacity(quad_count * 16);
    let mut face_off_bytes: Vec<u8> = Vec::with_capacity((quad_count + 1) * 4);
    face_off_bytes.extend_from_slice(&0i32.to_le_bytes());
    let mut emitted: usize = 0;
    for r in 0..grid {
        for c in 0..grid {
            if emitted >= quad_count {
                break;
            }
            let stride: i32 = (grid + 1) as i32;
            let v0: i32 = (r as i32) * stride + (c as i32);
            let v1: i32 = v0 + 1;
            let v2: i32 = v1 + stride;
            let v3: i32 = v0 + stride;
            for v in [v0, v1, v2, v3] {
                corner_bytes.extend_from_slice(&v.to_le_bytes());
            }
            emitted += 1;
            face_off_bytes.extend_from_slice(&((emitted * 4) as i32).to_le_bytes());
        }
        if emitted >= quad_count {
            break;
        }
    }
    let corner_addr: u64 = b.push_raw_bytes(corner_bytes);
    let face_off_addr: u64 = b.push_raw_bytes(face_off_bytes);
    let mut llayers: Vec<u8> = Vec::new();
    llayers.extend_from_slice(&10i32.to_le_bytes());
    push_fixed_cstr(&mut llayers, ".corner_vert", 64);
    llayers.extend_from_slice(&corner_addr.to_le_bytes());
    let llayers_addr: u64 = b.alloc_addr();
    let _: u64 = b.push_block(
        *b"DATA",
        llayers_addr,
        b.sdna_of("CustomDataLayer"),
        1,
        llayers,
    );
    let mesh_addr: u64 = b.alloc_addr();
    let mut mesh: Vec<u8> = Vec::new();
    push_id_header(&mut mesh, "MEBench50K");
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&(vert_count as i32).to_le_bytes());
    mesh.extend_from_slice(&(quad_count as i32).to_le_bytes());
    mesh.extend_from_slice(&((quad_count * 4) as i32).to_le_bytes());
    mesh.extend_from_slice(&0i16.to_le_bytes());
    for _ in 0..7 {
        mesh.extend_from_slice(&0u64.to_le_bytes());
    }
    mesh.extend_from_slice(&face_off_addr.to_le_bytes());
    mesh.extend_from_slice(&vlayers_addr.to_le_bytes());
    mesh.extend_from_slice(&1i32.to_le_bytes());
    mesh.extend_from_slice(&llayers_addr.to_le_bytes());
    mesh.extend_from_slice(&1i32.to_le_bytes());
    mesh.extend_from_slice(&0u64.to_le_bytes());
    mesh.extend_from_slice(&0i32.to_le_bytes());
    mesh.extend_from_slice(&0u64.to_le_bytes());
    push_list_base(&mut mesh, 0, 0);
    let _: u64 = b.push_block(*b"ME\0\0", mesh_addr, b.sdna_of("Mesh"), 1, mesh);
    let ob_addr: u64 = b.alloc_addr();
    let mut ob: Vec<u8> = Vec::new();
    push_id_header(&mut ob, "OBBench50K");
    ob.extend_from_slice(&1i16.to_le_bytes());
    ob.extend_from_slice(&0u64.to_le_bytes());
    ob.extend_from_slice(&mesh_addr.to_le_bytes());
    push_translation_mat4(&mut ob, 0.0, 0.0, 0.0);
    ob.extend_from_slice(&0i16.to_le_bytes());
    push_list_base(&mut ob, 0, 0);
    ob.extend_from_slice(&0u64.to_le_bytes());
    let _: u64 = b.push_block(*b"OB\0\0", ob_addr, b.sdna_of("Object"), 1, ob);
    b.finish()
}

fn meshopt_zigzag8(delta: u8) -> u8 {
    let signed: i8 = delta as i8;
    ((signed << 1) ^ (signed >> 7)) as u8
}

fn meshopt_zigzag32(delta: u32) -> u32 {
    let signed: i32 = delta as i32;
    ((signed << 1) ^ (signed >> 31)) as u32
}

fn meshopt_push_varint(dst: &mut Vec<u8>, mut v: u32) {
    loop {
        let mut byte_val: u8 = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            byte_val |= 0x80;
        }
        dst.push(byte_val);
        if v == 0 {
            break;
        }
    }
}

fn encode_meshopt_vertex_raw(raw: &[u8], count: usize, stride: usize) -> Vec<u8> {
    let mut out: Vec<u8> = vec![0xa0];
    let block_size: usize = ((8192 / stride) & !15usize).clamp(16, 256);
    let mut last_vertex: Vec<u8> = vec![0u8; stride];
    let mut offset: usize = 0;
    while offset < count {
        let block_count: usize = (count - offset).min(block_size);
        let group_count: usize = block_count.div_ceil(16);
        let ctrl_bytes: usize = group_count.div_ceil(4);
        for k in 0..stride {
            out.extend_from_slice(&vec![0xffu8; ctrl_bytes]);
            let mut last_byte: u8 = last_vertex[k];
            for g in 0..group_count {
                for slot in 0..16 {
                    let v_idx: usize = g * 16 + slot;
                    let delta: u8 = if v_idx < block_count {
                        let cur: u8 = raw[(offset + v_idx) * stride + k];
                        let d: u8 = cur.wrapping_sub(last_byte);
                        last_byte = cur;
                        meshopt_zigzag8(d)
                    } else {
                        0
                    };
                    out.push(delta);
                }
            }
            last_vertex[k] = last_byte;
        }
        offset += block_count;
    }
    out.extend_from_slice(&vec![0u8; stride]);
    out
}

fn encode_meshopt_index_sequence_raw(indices: &[u32]) -> Vec<u8> {
    let mut out: Vec<u8> = vec![0xd0];
    let mut last: [u32; 2] = [0, 0];
    for (i, &idx) in indices.iter().enumerate() {
        let lane: usize = i & 1;
        let delta: u32 = idx.wrapping_sub(last[lane]);
        last[lane] = idx;
        let encoded: u32 = (meshopt_zigzag32(delta) << 1) | (lane as u32);
        meshopt_push_varint(&mut out, encoded);
    }
    out.extend_from_slice(&0u32.to_le_bytes());
    out
}

fn build_subdivided_uv_sphere(stacks: usize, slices: usize, radius: f32) -> Mesh3D {
    let mut vertices: Vec<Vertex3D> = Vec::new();
    let mut indices: Vec<[u32; 3]> = Vec::new();
    for s in 0..=stacks {
        let v: f32 = (s as f32) / (stacks as f32);
        let phi: f32 = v * PI;
        for t in 0..=slices {
            let u: f32 = (t as f32) / (slices as f32);
            let theta: f32 = u * 2.0 * PI;
            let nx: f32 = phi.sin() * theta.cos();
            let ny: f32 = phi.cos();
            let nz: f32 = phi.sin() * theta.sin();
            let pos: Vec3 = Vec3::new(nx * radius, ny * radius, nz * radius);
            let normal: Vec3 = Vec3::new(nx, ny, nz).normalize();
            let tx: f32 = -theta.sin();
            let tz: f32 = theta.cos();
            let tangent: Vec3 = Vec3::new(tx, 0.0, tz).normalize();
            let color: [u8; 4] = [
                ((u * 255.0).round() as u8),
                ((v * 255.0).round() as u8),
                200,
                255,
            ];
            vertices.push(Vertex3D::from_full(
                pos,
                normal,
                [tangent.get_x(), tangent.get_y(), tangent.get_z(), 1.0],
                [u, v],
                [u, v],
                color,
                0,
            ));
        }
    }
    let stride: u32 = (slices + 1) as u32;
    for s in 0..stacks {
        for t in 0..slices {
            let i0: u32 = (s as u32) * stride + (t as u32);
            let i1: u32 = i0 + 1;
            let i2: u32 = i0 + stride;
            let i3: u32 = i2 + 1;
            indices.push([i0, i2, i1]);
            indices.push([i1, i2, i3]);
        }
    }
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        "QuantSphere".to_string(),
        vertices,
        indices,
        PbrMaterial::default(),
    );
    mesh.set_material_index(Some(0));
    let skin_infs: Vec<MeshSkinInfluence3D> = (0..mesh.get_vertices().len())
        .map(|idx: usize| {
            let w0: f32 = if idx.is_multiple_of(2) { 0.75 } else { 0.4 };
            MeshSkinInfluence3D::new([0, 1, 0, 0], [w0, 1.0 - w0, 0.0, 0.0], [0; 4], [0.0; 4])
        })
        .collect();
    mesh.set_skin_influences(skin_infs);
    mesh
}

fn build_glb_from_json_and_bin(json_str: &str, bin: &[u8]) -> Vec<u8> {
    let mut json_padded: Vec<u8> = json_str.as_bytes().to_vec();
    while !json_padded.len().is_multiple_of(4) {
        json_padded.push(b' ');
    }
    let mut bin_padded: Vec<u8> = bin.to_vec();
    while !bin_padded.len().is_multiple_of(4) {
        bin_padded.push(0);
    }
    let total_len: u32 = (12 + 8 + json_padded.len() + 8 + bin_padded.len()) as u32;
    let mut out: Vec<u8> = Vec::with_capacity(total_len as usize);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&total_len.to_le_bytes());
    out.extend_from_slice(&(json_padded.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4e4f_534au32.to_le_bytes());
    out.extend_from_slice(&json_padded);
    out.extend_from_slice(&(bin_padded.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004e_4942u32.to_le_bytes());
    out.extend_from_slice(&bin_padded);
    out
}

#[test]
fn test_zstd_rfc8878_single_multi_skippable_huffman_fse_and_checksum() {
    let mut expected_p1: Vec<u8> = Vec::new();
    expected_p1.extend_from_slice(b"BLENDER-v402");
    for _ in 0..12 {
        expected_p1.extend_from_slice(
            b"ShaderNodeBsdfPrincipled Base Color Metallic Roughness IOR Emission ",
        );
    }
    for byte_val in 0u8..=255u8 {
        expected_p1.push(byte_val);
    }
    let dec_l1: Vec<u8> = decompress_zstd_frame(ZSTD_VEC_MIXED_L1_CHECK).unwrap();
    assert_eq!(dec_l1, expected_p1);
    let dec_l19: Vec<u8> = decompress_zstd_frame(ZSTD_VEC_MIXED_L19_NOCHECK).unwrap();
    assert_eq!(dec_l19, expected_p1);
    let mut expected_p2: Vec<u8> = vec![b'A'; 4096];
    for _ in 0..1024 {
        expected_p2.extend_from_slice(b"XYZ");
    }
    for _ in 0..512 {
        expected_p2.extend_from_slice(&[0, 1, 2, 3]);
    }
    let dec_p2: Vec<u8> = decompress_zstd_frame(ZSTD_VEC_OVERLAP_RLE).unwrap();
    assert_eq!(dec_p2, expected_p2);
    let mut base_4k: Vec<u8> = Vec::with_capacity(4096);
    for i in 0usize..4096usize {
        base_4k.push(((i.wrapping_mul(31)).wrapping_add((i >> 3).wrapping_mul(17))) as u8);
    }
    let mut expected_p3: Vec<u8> = Vec::with_capacity(4096 * 40);
    for _ in 0..40 {
        expected_p3.extend_from_slice(&base_4k);
    }
    let dec_p3: Vec<u8> = decompress_zstd_frame(ZSTD_VEC_MULTIBLOCK_160K).unwrap();
    assert_eq!(dec_p3, expected_p3);
    let mut expected_multi: Vec<u8> = Vec::new();
    for _ in 0..40 {
        expected_multi.extend_from_slice(b"FRAME_ONE_");
    }
    for _ in 0..40 {
        expected_multi.extend_from_slice(b"FRAME_TWO_");
    }
    let dec_multi: Vec<u8> = decompress_zstd_frame(ZSTD_VEC_SEEKABLE_MULTI).unwrap();
    assert_eq!(dec_multi, expected_multi);
    let words: [&[u8]; 12] = [
        b"BLENDER",
        b"PrincipledBSDF",
        b"CustomData",
        b"position",
        b".corner_vert",
        b"face_offset",
        b"Armature",
        b"FCurve",
        b"BezTriple",
        b"Camera",
        b"Light",
        b"PackedFile",
    ];
    let mut expected_huf: Vec<u8> = Vec::new();
    let mut state: u32 = 0x1234_5678;
    for _ in 0..250 {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345) & 0x7fff_ffff;
        expected_huf.extend_from_slice(words[(state as usize) % words.len()]);
        expected_huf.push(((state >> 8) & 0x7f) as u8);
        expected_huf.push(((state >> 16) & 0x7f) as u8);
    }
    let dec_huf: Vec<u8> = decompress_zstd_frame(ZSTD_VEC_HUFFMAN4_FSE).unwrap();
    assert_eq!(dec_huf, expected_huf);
    assert!(decompress_zstd_frame(&[]).unwrap().is_empty());
    assert!(decompress_zstd_frame(b"NOPE1234").is_err());
    assert!(decompress_zstd_frame(&[0x28, 0xb5, 0x2f, 0xfd, 0x04]).is_err());
}

#[test]
fn test_blend_3x_mvert_mpoly_mloop_full_extraction() {
    let raw_blend: Vec<u8> = build_synthetic_blend_3x_complete();
    let gz_blend: Vec<u8> = wrap_gzip_stored(&raw_blend);
    for candidate in [&raw_blend, &gz_blend] {
        let scene: ImportedScene3D = parse_blend_bytes(candidate).unwrap();
        assert_eq!(scene.get_name(), "Studio3x");
        assert_eq!(scene.get_meshes().len(), 1);
        let mesh: &Mesh3D = &scene.get_meshes()[0];
        assert_eq!(mesh.get_name(), "PentagonMesh");
        assert_eq!(mesh.get_indices().len(), 3);
        assert_eq!(mesh.get_vertices().len(), 5);
        let v2_pos: Vec3 = mesh.get_vertices()[2].get_position();
        assert!((v2_pos.get_x() - 2.5).abs() < 1e-4);
        assert!((v2_pos.get_y() - 0.5).abs() < 1e-4);
        assert!((v2_pos.get_z() - (-1.5)).abs() < 1e-4);
        assert!((mesh.get_vertices()[0].get_uv0()[0] - 0.0).abs() < 1e-4);
        assert!((mesh.get_vertices()[0].get_uv0()[1] - 0.0).abs() < 1e-4);
        assert!((mesh.get_vertices()[4].get_uv0()[1] - 0.8).abs() < 1e-4);
        assert_eq!(mesh.get_vertices()[0].get_color0()[0], 200);
        let t_len: f32 = {
            let t: [f32; 4] = mesh.get_vertices()[0].get_tangent();
            (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt()
        };
        assert!((t_len - 1.0).abs() < 1e-3);
        assert_eq!(scene.get_textures().len(), 1);
        assert_eq!(scene.get_textures()[0].get_width(), 2);
        assert_eq!(scene.get_textures()[0].get_height(), 2);
        assert_eq!(scene.get_materials().len(), 1);
        let mat: &PrincipledMaterial3D = &scene.get_materials()[0];
        assert_eq!(mat.get_name(), "HeroMetal");
        assert!((mat.get_base_color_factor()[0] - 0.85).abs() < 1e-4);
        assert!((mat.get_metallic_factor() - 0.72).abs() < 1e-4);
        assert!((mat.get_roughness_factor() - 0.31).abs() < 1e-4);
        assert!((mat.get_ior() - 1.55).abs() < 1e-4);
        assert!((mat.get_emissive_strength() - 2.5).abs() < 1e-4);
        assert!((mat.get_clearcoat_factor() - 0.6).abs() < 1e-4);
        assert!((mat.get_transmission_factor() - 0.2).abs() < 1e-4);
        assert!((mat.get_normal_scale() - 1.75).abs() < 1e-4);
        assert!(mat.try_get_base_color_texture().is_some());
        assert!(mat.try_get_normal_texture().is_some());
        assert_eq!(scene.get_skins().len(), 1);
        assert_eq!(scene.get_skins()[0].get_joints().len(), 2);
        assert_eq!(scene.get_skins()[0].get_inverse_bind_matrices().len(), 2);
        assert_eq!(mesh.get_skin_influences().len(), 5);
        let inf0: MeshSkinInfluence3D = mesh.get_skin_influences()[0];
        let w_sum: f32 = inf0.get_weights_0().iter().sum::<f32>();
        assert!((w_sum - 1.0).abs() < 1e-4);
        assert_eq!(scene.get_cameras().len(), 1);
        assert!(matches!(
            scene.get_cameras()[0].get_projection(),
            GltfCameraProjection::Perspective { znear, .. } if (znear - 0.2).abs() < 1e-4
        ));
        assert_eq!(scene.get_lights().len(), 1);
        assert!(matches!(
            scene.get_lights()[0].get_kind(),
            GltfLightKind::Spot { .. }
        ));
        assert!((scene.get_lights()[0].get_intensity() - 120.0).abs() < 1e-3);
        assert_eq!(scene.get_animations().len(), 1);
        assert_eq!(scene.get_animations()[0].get_name(), "WalkCycle");
        assert!(scene.get_animations()[0].get_channels().len() >= 3);
        assert!((scene.get_animations()[0].get_duration_secs() - 1.0).abs() < 1e-4);
        let cols: Vec<String> = scene
            .get_scene_graph()
            .get_collections()
            .get_entries()
            .iter()
            .map(|c: &CollectionEntry3D| c.get_name().clone())
            .collect();
        assert!(cols.contains(&"HeroCollection".to_string()));
    }
}

#[test]
fn test_blend_4x_5x_customdata_large_bhead_zstd_shapekeys_and_layered_action() {
    let raw_v5: Vec<u8> = build_synthetic_blend_5x_customdata_complete();
    let zstd_v5: Vec<u8> = wrap_zstd_seekable_multiframe(&raw_v5, 256);
    let insp: BlendInspectionReport = BlendInspector::inspect_bytes(&zstd_v5).unwrap();
    assert_eq!(insp.get_compression(), BlendCompression::Zstd);
    assert!(insp.get_is_large_header_v5());
    assert_eq!(insp.get_version_string(), "5.1");
    for candidate in [&raw_v5, &zstd_v5] {
        let scene: ImportedScene3D = parse_blend_bytes(candidate).unwrap();
        assert_eq!(scene.get_name(), "Blender5Scene");
        assert_eq!(scene.get_meshes().len(), 1);
        let mesh: &Mesh3D = &scene.get_meshes()[0];
        assert_eq!(mesh.get_indices().len(), 2);
        assert_eq!(mesh.get_morph_targets().len(), 1);
        assert_eq!(mesh.get_morph_targets()[0].get_name(), "Smile");
        let delta2: [f32; 3] = mesh.get_morph_targets()[0].get_delta_positions()[2];
        assert!((delta2[1] - 0.5).abs() < 1e-4);
        assert_eq!(scene.get_textures().len(), 1);
        assert_eq!(scene.get_textures()[0].get_width(), 2);
        assert_eq!(scene.get_textures()[0].get_height(), 2);
        assert_eq!(scene.get_materials().len(), 1);
        let mat: &PrincipledMaterial3D = &scene.get_materials()[0];
        assert!((mat.get_clearcoat_factor() - 0.85).abs() < 1e-4);
        assert!((mat.get_clearcoat_roughness_factor() - 0.08).abs() < 1e-4);
        assert!((mat.get_specular_factor() - 1.6).abs() < 1e-4);
        assert!((mat.get_transmission_factor() - 0.5).abs() < 1e-4);
        assert_eq!(scene.get_animations().len(), 1);
        assert_eq!(scene.get_animations()[0].get_name(), "LayeredSmile");
        assert_eq!(
            scene.get_animations()[0].get_channels()[0].get_path(),
            GltfAnimationPath::MorphWeights
        );
    }
}

#[test]
fn test_blend_50k_triangle_performance_budget() {
    let blend_50k: Vec<u8> = build_synthetic_blend_50k_tris();
    let started: Instant = Instant::now();
    let scene: ImportedScene3D = parse_blend_bytes(&blend_50k).unwrap();
    let elapsed_ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(scene.get_meshes().len(), 1);
    assert_eq!(scene.get_meshes()[0].get_indices().len(), 50_000);
    let budget_ms: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        500.0
    } else {
        12.0
    };
    assert!(
        elapsed_ms < budget_ms,
        "50K-tri pure-Rust .blend parse took {elapsed_ms:.2} ms (budget={budget_ms:.1} ms)"
    );
    eprintln!("[bench] 50K-tri .blend parse: {elapsed_ms:.2} ms");
}

#[test]
fn test_euv3d_v2_quantization_meshlets_lods_bvh4_mip_tail_and_v1_compat() {
    assert_eq!(size_of::<QuantizedVertex3D>(), 24);
    assert_eq!(size_of::<QuantizedSkinVertex3D>(), 16);
    assert_eq!(size_of::<QuantizedMeshlet3D>(), 64);
    let sphere: Mesh3D = build_subdivided_uv_sphere(16, 16, 2.5);
    let mut graph: SceneGraph3D = SceneGraph3D::default();
    let mut node: SceneNode3D = SceneNode3D::from_name("QuantSphereNode", None);
    node.set_mesh_id(Some(0));
    let _: u32 = graph.add_node(node);
    let _: usize = graph.propagate_world_matrices();
    let tex64: Texture2D3D = Texture2D3D::from_rgba8(
        "Albedo64",
        64,
        64,
        vec![180u8; 64 * 64 * 4],
        TextureColorSpace::Srgb,
        true,
    )
    .unwrap();
    let mut scene: ImportedScene3D = ImportedScene3D::default();
    let _: &mut ImportedScene3D = scene
        .set_name("QuantScene".to_string())
        .set_scene_graph(graph)
        .set_meshes(vec![sphere.clone()])
        .set_materials(vec![PrincipledMaterial3D::default()])
        .set_textures(vec![tex64]);
    let mut cfg: Euv3dBakeConfig = Euv3dBakeConfig::default();
    let _: &mut Euv3dBakeConfig = cfg
        .set_lod_levels(4)
        .set_build_meshlets(true)
        .set_bake_bvh4(true);
    let v1_bytes: Vec<u8> = Euv3dPackage::bake_from_scene(&scene, &cfg).unwrap();
    let v2_bytes: Vec<u8> = Euv3dPackage::bake_v2_from_scene(&scene, &cfg).unwrap();
    let v1_bundle: BakedAssetBundle3D = Euv3dPackage::decode_any_bytes(&v1_bytes).unwrap();
    let v2_bundle: BakedAssetBundle3D = Euv3dPackage::decode_any_bytes(&v2_bytes).unwrap();
    assert_eq!(v1_bundle.get_scene().get_meshes().len(), 1);
    assert_eq!(v2_bundle.get_scene().get_meshes().len(), 1);
    let view_v2: Euv3dPackageView<'_> = Euv3dPackageView::from_bytes(&v2_bytes).unwrap();
    assert_eq!(view_v2.get_header().get_version(), EUV3D_FORMAT_VERSION_V2);
    assert!(
        view_v2
            .section_entry(Euv3dSectionKind::QuantizedVertices)
            .is_some()
    );
    assert!(
        view_v2
            .section_entry(Euv3dSectionKind::QuantizedSkinInfluences)
            .is_some()
    );
    assert!(
        view_v2
            .section_entry(Euv3dSectionKind::TextureMipTails)
            .is_some()
    );
    assert!(
        view_v2
            .section_entry(Euv3dSectionKind::TextureMipHigh)
            .is_some()
    );
    let meshlets: Vec<QuantizedMeshlet3D> = view_v2.read_quantized_meshlets().unwrap();
    assert!(!meshlets.is_empty());
    let mut covered_tris: usize = 0;
    for ml in meshlets.iter() {
        assert!(ml.get_tri_count() <= 64);
        assert!(ml.get_sphere_radius() > 0.0);
        covered_tris += ml.get_tri_count() as usize;
    }
    assert!(covered_tris >= sphere.get_indices().len());
    assert_eq!(v2_bundle.get_lod_chains()[0].get_levels().len(), 4);
    assert!(!v2_bundle.get_local_bvhs().is_empty());
    let decoded_mesh: &Mesh3D = &v2_bundle.get_scene().get_meshes()[0];
    let bbox_extent: f32 = 5.0;
    let mut max_pos_err: f64 = 0.0;
    let mut max_norm_deg: f64 = 0.0;
    for (orig, dec) in sphere
        .get_vertices()
        .iter()
        .zip(decoded_mesh.get_vertices().iter())
    {
        let op: Vec3 = orig.get_position();
        let dp: Vec3 = dec.get_position();
        let dx: f64 = f64::from(op.get_x()) - f64::from(dp.get_x());
        let dy: f64 = f64::from(op.get_y()) - f64::from(dp.get_y());
        let dz: f64 = f64::from(op.get_z()) - f64::from(dp.get_z());
        let p_err: f64 = (dx * dx + dy * dy + dz * dz).sqrt();
        if p_err > max_pos_err {
            max_pos_err = p_err;
        }
        let on: Vec3 = orig.get_normal().normalize();
        let dn: Vec3 = dec.get_normal().normalize();
        let nx: f64 = f64::from(on.get_x()) - f64::from(dn.get_x());
        let ny: f64 = f64::from(on.get_y()) - f64::from(dn.get_y());
        let nz: f64 = f64::from(on.get_z()) - f64::from(dn.get_z());
        let chord: f64 = (nx * nx + ny * ny + nz * nz).sqrt();
        let deg: f64 = (2.0 * (0.5 * chord).clamp(0.0, 1.0).asin()).to_degrees();
        if deg > max_norm_deg {
            max_norm_deg = deg;
        }
        assert_eq!(orig.get_color0(), dec.get_color0());
    }
    assert!(
        max_pos_err < 1e-4 * f64::from(bbox_extent),
        "max_pos_err={max_pos_err} exceeded 1e-4 * {bbox_extent}"
    );
    assert!(
        max_norm_deg < 0.01,
        "max_norm_deg={max_norm_deg} exceeded 0.01 deg"
    );
    eprintln!(
        "[bench] euv3d v2 quant: max_pos_err={max_pos_err:.6} (ratio={:.6}), max_norm_deg={max_norm_deg:.5} deg, meshlets={}",
        max_pos_err / f64::from(bbox_extent),
        meshlets.len()
    );
    let mut tex_1000: Vec<Texture2D3D> = Vec::with_capacity(1000);
    let px32: Vec<u8> = vec![128u8; 32 * 32 * 4];
    for idx in 0..1000 {
        tex_1000.push(
            Texture2D3D::from_rgba8(
                &format!("T{idx}"),
                32,
                32,
                px32.clone(),
                TextureColorSpace::Srgb,
                true,
            )
            .unwrap(),
        );
    }
    let mut mip_scene: ImportedScene3D = ImportedScene3D::default();
    let _: &mut ImportedScene3D = mip_scene
        .set_name("MipTail1000".to_string())
        .set_textures(tex_1000);
    let mut mip_cfg: Euv3dBakeConfig = Euv3dBakeConfig::default();
    let _: &mut Euv3dBakeConfig = mip_cfg
        .set_lod_levels(1)
        .set_build_meshlets(false)
        .set_bake_bvh4(false);
    let mip_pkg_bytes: Vec<u8> = Euv3dPackage::bake_v2_from_scene(&mip_scene, &mip_cfg).unwrap();
    let mip_view: Euv3dPackageView<'_> = Euv3dPackageView::from_bytes(&mip_pkg_bytes).unwrap();
    let mip_tail_slice: &[u8] = mip_view.mip_tail_bytes().unwrap();
    assert!(
        mip_tail_slice.len() <= 5_500_000,
        "1000 mip-tails size {} exceeded 5.5 MB",
        mip_tail_slice.len()
    );
    let parse_start: Instant = Instant::now();
    let dir: Vec<Euv3dMipTailEntry> = mip_view.parse_mip_tail_directory().unwrap();
    let parse_ms: f64 = parse_start.elapsed().as_secs_f64() * 1000.0;
    assert_eq!(dir.len(), 1000);
    let parse_budget_ms: f64 = if env::var_os("LLVM_PROFILE_FILE").is_some() {
        50.0
    } else {
        3.0
    };
    assert!(
        parse_ms < parse_budget_ms,
        "1000 mip-tail directory parse took {parse_ms:.3} ms (budget={parse_budget_ms:.1} ms)"
    );
    eprintln!(
        "[bench] 1000-tex mip-tails: {} bytes ({:.2} MB), parse={parse_ms:.3} ms",
        mip_tail_slice.len(),
        (mip_tail_slice.len() as f64) / (1024.0 * 1024.0)
    );
}

#[test]
fn test_gltf_ext_meshopt_compression_extensions_and_multi_primitive_splitting() {
    let verts: [[f32; 3]; 4] = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    let mut raw_pos: Vec<u8> = Vec::with_capacity(48);
    for v in verts.iter() {
        for c in v.iter() {
            raw_pos.extend_from_slice(&c.to_le_bytes());
        }
    }
    let comp_pos: Vec<u8> = encode_meshopt_vertex_raw(&raw_pos, 4, 12);
    let dec_pos: Vec<u8> = decode_meshopt_vertex_buffer(&comp_pos, 4, 12).unwrap();
    assert_eq!(dec_pos, raw_pos);
    let mut comp_tris: Vec<u8> = vec![0xe0, 0xf0, 0x00];
    let mut codeaux: [u8; 16] = [0u8; 16];
    codeaux[0] = 0x00;
    comp_tris.extend_from_slice(&codeaux);
    let dec_tris: Vec<u8> = decode_meshopt_index_buffer(&comp_tris, 6, 2).unwrap();
    let tris_u16: Vec<u16> = dec_tris
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c: &[u8; 2]| u16::from_le_bytes(*c))
        .collect();
    assert_eq!(tris_u16, vec![0, 1, 2, 0, 2, 3]);
    let seq_in: [u32; 6] = [0, 1, 2, 0, 2, 3];
    let comp_seq: Vec<u8> = encode_meshopt_index_sequence_raw(&seq_in);
    let dec_seq: Vec<u8> = decode_meshopt_index_sequence(&comp_seq, 6, 2).unwrap();
    let seq_u16: Vec<u16> = dec_seq
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c: &[u8; 2]| u16::from_le_bytes(*c))
        .collect();
    assert_eq!(seq_u16, vec![0, 1, 2, 0, 2, 3]);
    let mut bin: Vec<u8> = Vec::new();
    let pos_off: usize = bin.len();
    bin.extend_from_slice(&comp_pos);
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let idx0_off: usize = bin.len();
    bin.extend_from_slice(&comp_tris);
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let idx1_off: usize = bin.len();
    bin.extend_from_slice(&comp_seq);
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let times_off: usize = bin.len();
    for t in [0.0f32, 1.0f32] {
        bin.extend_from_slice(&t.to_le_bytes());
    }
    let trans_off: usize = bin.len();
    for v in [0.0f32, 0.0, 0.0, 0.0, 2.0, 0.0] {
        bin.extend_from_slice(&v.to_le_bytes());
    }
    let gltf_json: Value = json!({
        "asset": { "version": "2.0", "generator": "euv-test" },
        "extensionsUsed": [
            "EXT_meshopt_compression",
            "KHR_materials_anisotropy",
            "KHR_materials_iridescence"
        ],
        "buffers": [{ "byteLength": bin.len() }],
        "bufferViews": [
            {
                "buffer": 0,
                "byteOffset": 0,
                "byteLength": 48,
                "byteStride": 12,
                "extensions": {
                    "EXT_meshopt_compression": {
                        "buffer": 0,
                        "byteOffset": pos_off,
                        "byteLength": comp_pos.len(),
                        "byteStride": 12,
                        "count": 4,
                        "mode": "ATTRIBUTES"
                    }
                }
            },
            {
                "buffer": 0,
                "byteOffset": 0,
                "byteLength": 12,
                "extensions": {
                    "EXT_meshopt_compression": {
                        "buffer": 0,
                        "byteOffset": idx0_off,
                        "byteLength": comp_tris.len(),
                        "byteStride": 2,
                        "count": 6,
                        "mode": "TRIANGLES"
                    }
                }
            },
            {
                "buffer": 0,
                "byteOffset": 0,
                "byteLength": 12,
                "extensions": {
                    "EXT_meshopt_compression": {
                        "buffer": 0,
                        "byteOffset": idx1_off,
                        "byteLength": comp_seq.len(),
                        "byteStride": 2,
                        "count": 6,
                        "mode": "INDICES"
                    }
                }
            },
            { "buffer": 0, "byteOffset": times_off, "byteLength": 8 },
            { "buffer": 0, "byteOffset": trans_off, "byteLength": 24 }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 1, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 2, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 3, "componentType": 5126, "count": 2, "type": "SCALAR" },
            { "bufferView": 4, "componentType": 5126, "count": 2, "type": "VEC3" }
        ],
        "materials": [
            {
                "name": "BrushedAniso",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [0.9, 0.85, 0.8, 1.0],
                    "metallicFactor": 0.9,
                    "roughnessFactor": 0.25
                },
                "extensions": {
                    "KHR_materials_anisotropy": {
                        "anisotropyStrength": 0.8,
                        "anisotropyRotation": 0.625
                    }
                }
            },
            {
                "name": "SoapIridescent",
                "pbrMetallicRoughness": {
                    "baseColorFactor": [0.2, 0.4, 0.9, 1.0],
                    "metallicFactor": 0.1,
                    "roughnessFactor": 0.15
                },
                "extensions": {
                    "KHR_materials_iridescence": {
                        "iridescenceFactor": 0.75,
                        "iridescenceIor": 1.4,
                        "iridescenceThicknessMinimum": 150.0,
                        "iridescenceThicknessMaximum": 450.0
                    }
                }
            }
        ],
        "meshes": [{
            "name": "DualPrimMesh",
            "primitives": [
                { "attributes": { "POSITION": 0 }, "indices": 1, "material": 0 },
                { "attributes": { "POSITION": 0 }, "indices": 2, "material": 1 }
            ]
        }],
        "nodes": [{ "name": "DualNode", "mesh": 0 }],
        "scenes": [{ "name": "MeshoptScene", "nodes": [0] }],
        "scene": 0,
        "animations": [{
            "name": "LiftDual",
            "samplers": [{ "input": 3, "output": 4, "interpolation": "LINEAR" }],
            "channels": [{ "sampler": 0, "target": { "node": 0, "path": "translation" } }]
        }]
    });
    let glb: Vec<u8> = build_glb_from_json_and_bin(&gltf_json.to_string(), &bin);
    let scene: ImportedScene3D = parse_gltf_or_glb_bytes(&glb, None).unwrap();
    assert_eq!(scene.get_meshes().len(), 2);
    assert_eq!(scene.get_meshes()[0].get_material_index(), Some(0));
    assert_eq!(scene.get_meshes()[1].get_material_index(), Some(1));
    assert_eq!(scene.get_scene_graph().get_nodes().len(), 2);
    assert_eq!(
        scene.get_scene_graph().get_nodes()[0].get_mesh_id(),
        Some(0)
    );
    assert_eq!(scene.get_scene_graph().get_nodes()[1].get_parent(), Some(0));
    assert_eq!(
        scene.get_scene_graph().get_nodes()[1].get_mesh_id(),
        Some(1)
    );
    assert_eq!(scene.get_animations().len(), 1);
    assert_eq!(
        scene.get_animations()[0].get_channels()[0].get_target_node(),
        0
    );
    let ext_records: Vec<GltfMaterialExtensionData> =
        MemoryGltfResolver::parse_gltf_material_extensions(&gltf_json.to_string()).unwrap();
    assert_eq!(ext_records.len(), 2);
    assert!((ext_records[0].get_anisotropy_strength() - 0.8).abs() < 1e-4);
    assert!((ext_records[0].get_anisotropy_rotation() - 0.625).abs() < 1e-4);
    assert!((ext_records[1].get_iridescence_factor() - 0.75).abs() < 1e-4);
    assert!((ext_records[1].get_iridescence_ior() - 1.4).abs() < 1e-4);
    assert!((ext_records[1].get_iridescence_thickness_min() - 150.0).abs() < 1e-4);
    assert!((ext_records[1].get_iridescence_thickness_max() - 450.0).abs() < 1e-4);
}
