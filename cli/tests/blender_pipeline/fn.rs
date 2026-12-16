use super::*;

fn push_fixed_cstr(dst: &mut Vec<u8>, text: &str, fixed_len: usize) {
    let bytes: &[u8] = text.as_bytes();
    let copy_len: usize = bytes.len().min(fixed_len.saturating_sub(1));
    dst.extend_from_slice(&bytes[..copy_len]);
    dst.resize(dst.len() + (fixed_len - copy_len), 0);
}

fn push_id_hdr(dst: &mut Vec<u8>, name_with_prefix: &str) {
    dst.extend_from_slice(&0u64.to_le_bytes());
    dst.extend_from_slice(&0u64.to_le_bytes());
    push_fixed_cstr(dst, name_with_prefix, 66);
}

fn wrap_zstd_raw_seekable(payload: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let frame_start: usize = out.len();
    out.extend_from_slice(&0xfd2f_b528u32.to_le_bytes());
    out.push(0xa0);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    let bh: u32 = 1u32 | ((payload.len() as u32) << 3);
    out.push((bh & 0xff) as u8);
    out.push(((bh >> 8) & 0xff) as u8);
    out.push(((bh >> 16) & 0xff) as u8);
    out.extend_from_slice(payload);
    let comp_len: u32 = (out.len() - frame_start) as u32;
    let mut seek_body: Vec<u8> = Vec::new();
    seek_body.extend_from_slice(&comp_len.to_le_bytes());
    seek_body.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    seek_body.extend_from_slice(&1u32.to_le_bytes());
    seek_body.push(0);
    seek_body.extend_from_slice(&0x8f92_eab1u32.to_le_bytes());
    out.extend_from_slice(&0x184d_2a5eu32.to_le_bytes());
    out.extend_from_slice(&(seek_body.len() as u32).to_le_bytes());
    out.extend_from_slice(&seek_body);
    out
}

fn build_tga_4x4() -> Vec<u8> {
    let mut tga: Vec<u8> = vec![0u8; 18];
    tga[2] = 2;
    tga[12..14].copy_from_slice(&4u16.to_le_bytes());
    tga[14..16].copy_from_slice(&4u16.to_le_bytes());
    tga[16] = 32;
    tga[17] = 0x20;
    for idx in 0u8..16u8 {
        tga.extend_from_slice(&[idx * 15, 180, 220 - idx * 10, 255]);
    }
    tga
}

fn write_large_bhead(
    dst: &mut Vec<u8>,
    code: [u8; 4],
    addr: u64,
    sdna: u32,
    count: i64,
    data: &[u8],
) {
    dst.extend_from_slice(&code);
    dst.extend_from_slice(&sdna.to_le_bytes());
    dst.extend_from_slice(&addr.to_le_bytes());
    dst.extend_from_slice(&(data.len() as i64).to_le_bytes());
    dst.extend_from_slice(&count.to_le_bytes());
    dst.extend_from_slice(data);
}

fn add_cli_sdna_struct(
    ns: &mut Vec<&'static str>,
    ts: &mut Vec<&'static str>,
    tls: &mut Vec<u16>,
    ss: &mut Vec<(u16, Vec<(u16, u16)>)>,
    s_name: &'static str,
    flds: &[(&'static str, &'static str)],
) -> u32 {
    let mut total: usize = 0;
    let mut enc: Vec<(u16, u16)> = Vec::new();
    for &(ft, fnm) in flds.iter() {
        let t_idx: u16 = match ts.iter().position(|x: &&str| *x == ft) {
            Some(p) => p as u16,
            None => {
                let i: u16 = ts.len() as u16;
                ts.push(ft);
                tls.push(0);
                i
            }
        };
        let n_idx: u16 = match ns.iter().position(|x: &&str| *x == fnm) {
            Some(p) => p as u16,
            None => {
                let i: u16 = ns.len() as u16;
                ns.push(fnm);
                i
            }
        };
        let is_ptr: bool = fnm.starts_with('*');
        let mut elems: usize = 1;
        let mut rest: &str = fnm;
        while let Some(open) = rest.find('[') {
            if let Some(close) = rest[(open + 1)..].find(']') {
                if let Ok(d) = rest[(open + 1)..(open + 1 + close)].parse::<usize>() {
                    elems *= d;
                }
                rest = &rest[(open + 2 + close)..];
            } else {
                break;
            }
        }
        let base: usize = if is_ptr {
            8
        } else {
            usize::from(tls[usize::from(t_idx)])
        };
        total += base * elems;
        enc.push((t_idx, n_idx));
    }
    let s_ti: u16 = match ts.iter().position(|x: &&str| *x == s_name) {
        Some(p) => {
            tls[p] = total as u16;
            p as u16
        }
        None => {
            let i: u16 = ts.len() as u16;
            ts.push(s_name);
            tls.push(total as u16);
            i
        }
    };
    let s_idx: u32 = ss.len() as u32;
    ss.push((s_ti, enc));
    s_idx
}

fn build_synthetic_v5_zstd_blend() -> Vec<u8> {
    let mut names: Vec<&str> = Vec::new();
    let mut types: Vec<&str> = vec!["char", "short", "int", "float", "void"];
    let mut tlens: Vec<u16> = vec![1, 2, 4, 4, 0];
    let mut structs: Vec<(u16, Vec<(u16, u16)>)> = Vec::new();
    let _: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "ID",
        &[("void", "*next"), ("void", "*prev"), ("char", "name[66]")],
    );
    let sdna_cdl: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "CustomDataLayer",
        &[("int", "type"), ("char", "name[64]"), ("void", "*data")],
    );
    let _: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "CustomData",
        &[("CustomDataLayer", "*layers"), ("int", "totlayer")],
    );
    let sdna_pf: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "PackedFile",
        &[("int", "size"), ("void", "*data")],
    );
    let sdna_img: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "Image",
        &[("ID", "id"), ("PackedFile", "*packedfile")],
    );
    let sdna_mat: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "Material",
        &[
            ("ID", "id"),
            ("float", "r"),
            ("float", "g"),
            ("float", "b"),
            ("float", "a"),
            ("float", "metallic"),
            ("float", "roughness"),
        ],
    );
    let sdna_mesh: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "Mesh",
        &[
            ("ID", "id"),
            ("int", "verts_num"),
            ("int", "faces_num"),
            ("int", "corners_num"),
            ("short", "totcol"),
            ("void", "**mat"),
            ("int", "*face_offset_indices"),
            ("CustomData", "vdata"),
            ("CustomData", "ldata"),
        ],
    );
    let sdna_ob: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "Object",
        &[
            ("ID", "id"),
            ("short", "type"),
            ("void", "*data"),
            ("float", "obmat[4][4]"),
        ],
    );
    let sdna_sc: u32 = add_cli_sdna_struct(
        &mut names,
        &mut types,
        &mut tlens,
        &mut structs,
        "Scene",
        &[("ID", "id")],
    );
    let mut out: Vec<u8> = b"BLENDER17-01v0501".to_vec();
    let tga: Vec<u8> = build_tga_4x4();
    let tga_addr: u64 = 0x1_0000;
    write_large_bhead(&mut out, *b"DATA", tga_addr, 0, 1, &tga);
    let pf_addr: u64 = 0x1_1000;
    let mut pf: Vec<u8> = Vec::new();
    pf.extend_from_slice(&(tga.len() as i32).to_le_bytes());
    pf.extend_from_slice(&tga_addr.to_le_bytes());
    write_large_bhead(&mut out, *b"DATA", pf_addr, sdna_pf, 1, &pf);
    let img_addr: u64 = 0x1_2000;
    let mut img: Vec<u8> = Vec::new();
    push_id_hdr(&mut img, "IMCliAlbedo");
    img.extend_from_slice(&pf_addr.to_le_bytes());
    write_large_bhead(&mut out, *b"IM\0\0", img_addr, sdna_img, 1, &img);
    let mat_addr: u64 = 0x1_3000;
    let mut mat: Vec<u8> = Vec::new();
    push_id_hdr(&mut mat, "MACliMat");
    for v in [0.7f32, 0.3, 0.2, 1.0, 0.4, 0.35] {
        mat.extend_from_slice(&v.to_le_bytes());
    }
    write_large_bhead(&mut out, *b"MA\0\0", mat_addr, sdna_mat, 1, &mat);
    let mat_arr_addr: u64 = 0x1_4000;
    write_large_bhead(
        &mut out,
        *b"DATA",
        mat_arr_addr,
        0,
        1,
        &mat_addr.to_le_bytes(),
    );
    let mut pos: Vec<u8> = Vec::new();
    for p in [
        [0.0f32, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ] {
        for c in p {
            pos.extend_from_slice(&c.to_le_bytes());
        }
    }
    let pos_addr: u64 = 0x1_5000;
    write_large_bhead(&mut out, *b"DATA", pos_addr, 0, 4, &pos);
    let mut vlay: Vec<u8> = Vec::new();
    vlay.extend_from_slice(&48i32.to_le_bytes());
    push_fixed_cstr(&mut vlay, "position", 64);
    vlay.extend_from_slice(&pos_addr.to_le_bytes());
    let vlay_addr: u64 = 0x1_6000;
    write_large_bhead(&mut out, *b"DATA", vlay_addr, sdna_cdl, 1, &vlay);
    let mut corners: Vec<u8> = Vec::new();
    for c in [0i32, 1, 2, 3] {
        corners.extend_from_slice(&c.to_le_bytes());
    }
    let corners_addr: u64 = 0x1_7000;
    write_large_bhead(&mut out, *b"DATA", corners_addr, 0, 4, &corners);
    let mut llay: Vec<u8> = Vec::new();
    llay.extend_from_slice(&10i32.to_le_bytes());
    push_fixed_cstr(&mut llay, ".corner_vert", 64);
    llay.extend_from_slice(&corners_addr.to_le_bytes());
    let llay_addr: u64 = 0x1_8000;
    write_large_bhead(&mut out, *b"DATA", llay_addr, sdna_cdl, 1, &llay);
    let mut face_off: Vec<u8> = Vec::new();
    face_off.extend_from_slice(&0i32.to_le_bytes());
    face_off.extend_from_slice(&4i32.to_le_bytes());
    let face_off_addr: u64 = 0x1_9000;
    write_large_bhead(&mut out, *b"DATA", face_off_addr, 0, 2, &face_off);
    let mesh_addr: u64 = 0x1_a000;
    let mut mesh: Vec<u8> = Vec::new();
    push_id_hdr(&mut mesh, "MECliQuad");
    mesh.extend_from_slice(&4i32.to_le_bytes());
    mesh.extend_from_slice(&1i32.to_le_bytes());
    mesh.extend_from_slice(&4i32.to_le_bytes());
    mesh.extend_from_slice(&1i16.to_le_bytes());
    mesh.extend_from_slice(&mat_arr_addr.to_le_bytes());
    mesh.extend_from_slice(&face_off_addr.to_le_bytes());
    mesh.extend_from_slice(&vlay_addr.to_le_bytes());
    mesh.extend_from_slice(&1i32.to_le_bytes());
    mesh.extend_from_slice(&llay_addr.to_le_bytes());
    mesh.extend_from_slice(&1i32.to_le_bytes());
    write_large_bhead(&mut out, *b"ME\0\0", mesh_addr, sdna_mesh, 1, &mesh);
    let ob_addr: u64 = 0x1_b000;
    let mut ob: Vec<u8> = Vec::new();
    push_id_hdr(&mut ob, "OBCliQuad");
    ob.extend_from_slice(&1i16.to_le_bytes());
    ob.extend_from_slice(&mesh_addr.to_le_bytes());
    let ident: [f32; 16] = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    for val in ident {
        ob.extend_from_slice(&val.to_le_bytes());
    }
    write_large_bhead(&mut out, *b"OB\0\0", ob_addr, sdna_ob, 1, &ob);
    let sc_addr: u64 = 0x1_c000;
    let mut sc: Vec<u8> = Vec::new();
    push_id_hdr(&mut sc, "SCCliNativeScene");
    write_large_bhead(&mut out, *b"SC\0\0", sc_addr, sdna_sc, 1, &sc);
    let mut dna: Vec<u8> = Vec::new();
    dna.extend_from_slice(b"SDNA");
    dna.extend_from_slice(b"NAME");
    dna.extend_from_slice(&(names.len() as u32).to_le_bytes());
    for n in names.iter() {
        dna.extend_from_slice(n.as_bytes());
        dna.push(0);
    }
    while !dna.len().is_multiple_of(4) {
        dna.push(0);
    }
    dna.extend_from_slice(b"TYPE");
    dna.extend_from_slice(&(types.len() as u32).to_le_bytes());
    for t in types.iter() {
        dna.extend_from_slice(t.as_bytes());
        dna.push(0);
    }
    while !dna.len().is_multiple_of(4) {
        dna.push(0);
    }
    dna.extend_from_slice(b"TLEN");
    for &l in tlens.iter() {
        dna.extend_from_slice(&l.to_le_bytes());
    }
    while !dna.len().is_multiple_of(4) {
        dna.push(0);
    }
    dna.extend_from_slice(b"STRC");
    dna.extend_from_slice(&(structs.len() as u32).to_le_bytes());
    for (st, fl) in structs.iter() {
        dna.extend_from_slice(&st.to_le_bytes());
        dna.extend_from_slice(&(fl.len() as u16).to_le_bytes());
        for &(ft, fn_i) in fl.iter() {
            dna.extend_from_slice(&ft.to_le_bytes());
            dna.extend_from_slice(&fn_i.to_le_bytes());
        }
    }
    write_large_bhead(&mut out, *b"DNA1", 0, 0, 1, &dna);
    write_large_bhead(&mut out, *b"ENDB", 0, 0, 0, &[]);
    wrap_zstd_raw_seekable(&out)
}

fn build_minimal_glb_tri() -> Vec<u8> {
    let mut bin: Vec<u8> = Vec::new();
    for p in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for c in p {
            bin.extend_from_slice(&c.to_le_bytes());
        }
    }
    let idx_off: usize = bin.len();
    for i in [0u16, 1, 2] {
        bin.extend_from_slice(&i.to_le_bytes());
    }
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let json_text: String = format!(
        "{{\"asset\":{{\"version\":\"2.0\"}},\"buffers\":[{{\"byteLength\":{}}}],\"bufferViews\":[{{\"buffer\":0,\"byteOffset\":0,\"byteLength\":36}},{{\"buffer\":0,\"byteOffset\":{idx_off},\"byteLength\":6}}],\"accessors\":[{{\"bufferView\":0,\"componentType\":5126,\"count\":3,\"type\":\"VEC3\"}},{{\"bufferView\":1,\"componentType\":5123,\"count\":3,\"type\":\"SCALAR\"}}],\"meshes\":[{{\"name\":\"TriMesh\",\"primitives\":[{{\"attributes\":{{\"POSITION\":0}},\"indices\":1}}]}}],\"nodes\":[{{\"name\":\"TriNode\",\"mesh\":0}}],\"scenes\":[{{\"name\":\"TriScene\",\"nodes\":[0]}}],\"scene\":0}}",
        bin.len()
    );
    let mut jp: Vec<u8> = json_text.into_bytes();
    while !jp.len().is_multiple_of(4) {
        jp.push(b' ');
    }
    let total: u32 = (12 + 8 + jp.len() + 8 + bin.len()) as u32;
    let mut glb: Vec<u8> = Vec::with_capacity(total as usize);
    glb.extend_from_slice(b"glTF");
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&total.to_le_bytes());
    glb.extend_from_slice(&(jp.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x4e4f_534au32.to_le_bytes());
    glb.extend_from_slice(&jp);
    glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x004e_4942u32.to_le_bytes());
    glb.extend_from_slice(&bin);
    glb
}

#[test]
fn blender_cli_native_zstd_blend_import_cook_v2_and_pack_euvpak() {
    let tmp_dir: PathBuf = env::temp_dir().join("euv_cli_blender_pipeline_v54_test");
    drop(fs::remove_dir_all(&tmp_dir));
    fs::create_dir_all(&tmp_dir).unwrap();
    let blend_path: PathBuf = tmp_dir.join("hero_v5_zstd.blend");
    let glb_path: PathBuf = tmp_dir.join("prop_tri.glb");
    let import_dir: PathBuf = tmp_dir.join("imported_native");
    let cooked_path: PathBuf = tmp_dir.join("hero_v2.euv3d");
    let pak_path: PathBuf = tmp_dir.join("game_bundle.euvpak");
    fs::write(&blend_path, build_synthetic_v5_zstd_blend()).unwrap();
    fs::write(&glb_path, build_minimal_glb_tri()).unwrap();
    let inspect_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "inspect",
        blend_path.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let inspect_json: String = Cli::execute(&inspect_cli).unwrap();
    let inspect_rep: BlenderInspectReport =
        from_str::<BlenderInspectReport>(&inspect_json).unwrap();
    assert_eq!(inspect_rep.get_format(), BlenderAssetFormat::Blend);
    let blend_sum: &BlenderNativeBlendSummary = inspect_rep.try_get_blend().as_ref().unwrap();
    assert_eq!(blend_sum.get_compression(), "zstd");
    assert!(blend_sum.get_is_large_header_v5());
    let scene_sum: &BlenderSceneSummary = inspect_rep.try_get_scene().as_ref().unwrap();
    assert_eq!(scene_sum.get_mesh_count(), 1);
    assert_eq!(scene_sum.get_total_triangles(), 2);
    assert_eq!(scene_sum.get_texture_count(), 1);
    let import_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "import",
        blend_path.to_str().unwrap(),
        "--out",
        import_dir.to_str().unwrap(),
        "--bake",
        "--json",
    ])
    .unwrap();
    let import_json: String = Cli::execute(&import_cli).unwrap();
    let import_rep: BlenderImportReport = from_str::<BlenderImportReport>(&import_json).unwrap();
    assert_eq!(
        import_rep.get_planned_command().first().map(String::as_str),
        Some("native:parse_blend_bytes")
    );
    assert!(Path::new(import_rep.try_get_baked_euv3d_path().as_ref().unwrap()).is_file());
    assert!(Path::new(import_rep.try_get_manifest_path().as_ref().unwrap()).is_file());
    let fallback_plan_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "import",
        blend_path.to_str().unwrap(),
        "--out",
        import_dir.to_str().unwrap(),
        "--use-blender-cli",
        "--plan",
    ])
    .unwrap();
    let fallback_json: String = Cli::execute(&fallback_plan_cli).unwrap();
    let fallback_rep: BlenderImportReport =
        from_str::<BlenderImportReport>(&fallback_json).unwrap();
    assert!(
        fallback_rep
            .get_planned_command()
            .iter()
            .any(|arg: &String| arg == "--background")
    );
    let cook_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "cook",
        blend_path.to_str().unwrap(),
        "--output",
        cooked_path.to_str().unwrap(),
        "--lods",
        "4",
        "--meshlets",
        "--bvh4",
        "--json",
    ])
    .unwrap();
    let cook_json: String = Cli::execute(&cook_cli).unwrap();
    let cook_rep: BlenderCookReport = from_str::<BlenderCookReport>(&cook_json).unwrap();
    assert!(cooked_path.is_file());
    assert_eq!(cook_rep.get_format_version(), EUV3D_FORMAT_VERSION_V2);
    assert!(cook_rep.get_mip_tail_bytes() > 0);
    assert!(cook_rep.get_output_bytes() > 64);
    let inspect_v2_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "inspect",
        cooked_path.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let inspect_v2_json: String = Cli::execute(&inspect_v2_cli).unwrap();
    let inspect_v2_rep: BlenderInspectReport =
        from_str::<BlenderInspectReport>(&inspect_v2_json).unwrap();
    let pkg_sum: &BlenderEuv3dSummary = inspect_v2_rep.try_get_euv3d().as_ref().unwrap();
    assert_eq!(pkg_sum.get_format_version(), EUV3D_FORMAT_VERSION_V2);
    assert!(pkg_sum.get_has_meshlets());
    assert!(pkg_sum.get_has_bvh4());
    assert!(
        pkg_sum
            .get_sections()
            .iter()
            .any(|s: &BlenderEuv3dSectionSummary| s.get_kind() == "quantized_vertices")
    );
    assert!(
        pkg_sum
            .get_sections()
            .iter()
            .any(|s: &BlenderEuv3dSectionSummary| s.get_kind() == "texture_mip_tails")
    );
    let pack_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "pack",
        blend_path.to_str().unwrap(),
        glb_path.to_str().unwrap(),
        "--output",
        pak_path.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let pack_json: String = Cli::execute(&pack_cli).unwrap();
    let pack_rep: BlenderPackReport = from_str::<BlenderPackReport>(&pack_json).unwrap();
    assert!(pak_path.is_file());
    assert_eq!(pack_rep.get_entries().len(), 2);
    assert!(pack_rep.get_entry_count() >= 3);
    assert!(pack_rep.get_mip_tail_superblock_bytes() > 0);
    let archive: EuvPakArchive = EuvPakArchive::open_mmap(&pak_path).unwrap();
    assert!(archive.entry_count() >= 3);
    assert!(!archive.mip_tail_superblock().is_empty());
    let first_vpath: &str = pack_rep.get_entries()[0].get_virtual_path();
    let first_slice: &[u8] = archive.lookup_path(first_vpath).unwrap().get_bytes();
    let decoded_from_pak: BakedAssetBundle3D = Euv3dPackage::decode_any_bytes(first_slice).unwrap();
    assert_eq!(decoded_from_pak.get_scene().get_meshes().len(), 1);
    let second_vpath: &str = pack_rep.get_entries()[1].get_virtual_path();
    let second_slice: &[u8] = archive.lookup_path(second_vpath).unwrap().get_bytes();
    let decoded_second: BakedAssetBundle3D = Euv3dPackage::decode_any_bytes(second_slice).unwrap();
    assert_eq!(decoded_second.get_scene().get_meshes().len(), 1);
    drop(fs::remove_dir_all(&tmp_dir));
}

#[test]
fn blender_cli_cook_plan_and_bake_native_blend_without_external_binary() {
    let tmp_dir: PathBuf = env::temp_dir().join("euv_cli_blender_cook_plan_test");
    drop(fs::remove_dir_all(&tmp_dir));
    fs::create_dir_all(&tmp_dir).unwrap();
    let blend_path: PathBuf = tmp_dir.join("model.blend");
    let baked_path: PathBuf = tmp_dir.join("model_v1.euv3d");
    fs::write(&blend_path, build_synthetic_v5_zstd_blend()).unwrap();
    let cook_plan_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "cook",
        blend_path.to_str().unwrap(),
        "--output",
        tmp_dir.join("plan_v2.euv3d").to_str().unwrap(),
        "--plan",
    ])
    .unwrap();
    let plan_json: String = Cli::execute(&cook_plan_cli).unwrap();
    let plan_rep: BlenderCookReport = from_str::<BlenderCookReport>(&plan_json).unwrap();
    assert_eq!(plan_rep.get_format_version(), EUV3D_FORMAT_VERSION_V2);
    assert_eq!(
        plan_rep.get_planned_command().first().map(String::as_str),
        Some("native:parse_blend_bytes")
    );
    let bake_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "bake",
        blend_path.to_str().unwrap(),
        "--out",
        baked_path.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let bake_json: String = Cli::execute(&bake_cli).unwrap();
    let bake_rep: BlenderBakeReport = from_str::<BlenderBakeReport>(&bake_json).unwrap();
    assert!(baked_path.is_file());
    assert!(bake_rep.get_output_bytes() > 64);
    assert_eq!(
        bake_rep.get_planned_command().first().map(String::as_str),
        Some("native:parse_blend_bytes")
    );
    drop(fs::remove_dir_all(&tmp_dir));
}
