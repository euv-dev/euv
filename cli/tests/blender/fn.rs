use super::*;

fn wrap_deflate_stored(raw: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut pos: usize = 0;
    loop {
        let rem: usize = raw.len().saturating_sub(pos);
        let chunk_len: usize = rem.min(65_535);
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

fn wrap_gzip_stored(raw: &[u8]) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(raw.len() + 24);
    out.extend_from_slice(&[0x1f, 0x8b, 0x08, 0x00, 0, 0, 0, 0, 0x00, 0xff]);
    out.extend_from_slice(&wrap_deflate_stored(raw));
    out.extend_from_slice(&DecodedRgbaImage::compute_crc32(raw).to_le_bytes());
    out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
    out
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
    let blocks: [([u8; 4], &str); 7] = [
        (*b"SC\0\0", "SCStudioScene"),
        (*b"GR\0\0", "GRHeroCollection"),
        (*b"OB\0\0", "OBStudioCube"),
        (*b"ME\0\0", "MECubeMesh"),
        (*b"MA\0\0", "MAPrincipledSteel"),
        (*b"CA\0\0", "CAMainCamera"),
        (*b"AR\0\0", "ARHeroRig"),
    ];
    for (code, label) in blocks {
        let payload: Vec<u8> = build_id_payload(label);
        push_blend_block(&mut out, is_v5, code, &payload);
    }
    let dna: Vec<u8> = build_synthetic_sdna(if is_v5 { "name[258]" } else { "name[66]" });
    push_blend_block(&mut out, is_v5, *b"DNA1", &dna);
    push_blend_block(&mut out, is_v5, *b"ENDB", &[]);
    out
}

fn build_synthetic_glb_cube() -> Vec<u8> {
    let positions: [[f32; 3]; 8] = [
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    let normals: [[f32; 3]; 8] = [
        [-0.577, -0.577, -0.577],
        [0.577, -0.577, -0.577],
        [0.577, 0.577, -0.577],
        [-0.577, 0.577, -0.577],
        [-0.577, -0.577, 0.577],
        [0.577, -0.577, 0.577],
        [0.577, 0.577, 0.577],
        [-0.577, 0.577, 0.577],
    ];
    let uvs: [[f32; 2]; 8] = [
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
        [0.0, 0.0],
        [1.0, 0.0],
        [1.0, 1.0],
        [0.0, 1.0],
    ];
    let indices: [u16; 36] = [
        0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 2, 3, 7, 2, 7, 6, 1, 2, 6, 1, 6, 5,
        0, 4, 7, 0, 7, 3,
    ];
    let mut bin: Vec<u8> = Vec::new();
    let pos_off: usize = bin.len();
    for pos in positions {
        for lane in pos {
            bin.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let pos_len: usize = bin.len() - pos_off;
    let norm_off: usize = bin.len();
    for norm in normals {
        for lane in norm {
            bin.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let norm_len: usize = bin.len() - norm_off;
    let uv_off: usize = bin.len();
    for uv in uvs {
        for lane in uv {
            bin.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let uv_len: usize = bin.len() - uv_off;
    let idx_off: usize = bin.len();
    for idx in indices {
        bin.extend_from_slice(&idx.to_le_bytes());
    }
    let idx_len: usize = bin.len() - idx_off;
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let gltf_json: String = format!(
        "{{\"asset\":{{\"version\":\"2.0\",\"generator\":\"Khronos glTF Blender I/O 5.1\"}},\"extensionsUsed\":[\"KHR_materials_ior\",\"KHR_materials_clearcoat\",\"KHR_lights_punctual\"],\"extensions\":{{\"KHR_lights_punctual\":{{\"lights\":[{{\"name\":\"KeySun\",\"type\":\"directional\",\"color\":[1.0,0.96,0.9],\"intensity\":4.5}}]}}}},\"scene\":0,\"scenes\":[{{\"name\":\"HeroStudio\",\"nodes\":[0,1,2]}}],\"nodes\":[{{\"name\":\"HeroCube\",\"mesh\":0,\"extras\":{{\"euv\":{{\"collections\":[\"HeroAssets\"],\"collider\":\"box\",\"cast_shadows\":true}}}}}},{{\"name\":\"StudioCam\",\"camera\":0,\"translation\":[0.0,2.5,6.0]}},{{\"name\":\"KeySunNode\",\"extensions\":{{\"KHR_lights_punctual\":{{\"light\":0}}}}}}],\"cameras\":[{{\"name\":\"StudioCam\",\"type\":\"perspective\",\"perspective\":{{\"yfov\":0.85,\"znear\":0.1,\"zfar\":200.0}}}}],\"materials\":[{{\"name\":\"BrushedTitanium\",\"pbrMetallicRoughness\":{{\"baseColorFactor\":[0.82,0.84,0.88,1.0],\"metallicFactor\":0.9,\"roughnessFactor\":0.28}},\"extensions\":{{\"KHR_materials_ior\":{{\"ior\":1.5}},\"KHR_materials_clearcoat\":{{\"clearcoatFactor\":0.6,\"clearcoatRoughnessFactor\":0.12}}}}}}],\"meshes\":[{{\"name\":\"HeroCubeMesh\",\"primitives\":[{{\"attributes\":{{\"POSITION\":0,\"NORMAL\":1,\"TEXCOORD_0\":2}},\"indices\":3,\"material\":0}}]}}],\"buffers\":[{{\"byteLength\":{}}}],\"bufferViews\":[{{\"buffer\":0,\"byteOffset\":{pos_off},\"byteLength\":{pos_len}}},{{\"buffer\":0,\"byteOffset\":{norm_off},\"byteLength\":{norm_len}}},{{\"buffer\":0,\"byteOffset\":{uv_off},\"byteLength\":{uv_len}}},{{\"buffer\":0,\"byteOffset\":{idx_off},\"byteLength\":{idx_len}}}],\"accessors\":[{{\"bufferView\":0,\"componentType\":5126,\"count\":8,\"type\":\"VEC3\",\"min\":[-1,-1,-1],\"max\":[1,1,1]}},{{\"bufferView\":1,\"componentType\":5126,\"count\":8,\"type\":\"VEC3\"}},{{\"bufferView\":2,\"componentType\":5126,\"count\":8,\"type\":\"VEC2\"}},{{\"bufferView\":3,\"componentType\":5123,\"count\":36,\"type\":\"SCALAR\"}}]}}",
        bin.len(),
    );
    let mut json_bytes: Vec<u8> = gltf_json.into_bytes();
    while !json_bytes.len().is_multiple_of(4) {
        json_bytes.push(b' ');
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

#[cfg(feature = "update-server")]
fn raw_http_request(
    addr: SocketAddr,
    method: &str,
    path: &str,
    content_type: Option<&str>,
    body: &[u8],
) -> (String, Vec<u8>) {
    let mut stream: TcpStream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut req: Vec<u8> = format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\n").into_bytes();
    if let Some(mime) = content_type {
        req.extend_from_slice(format!("Content-Type: {mime}\r\n").as_bytes());
    }
    if !body.is_empty() || method == "POST" {
        req.extend_from_slice(format!("Content-Length: {}\r\n", body.len()).as_bytes());
    }
    req.extend_from_slice(b"Connection: close\r\n\r\n");
    req.extend_from_slice(body);
    stream.write_all(&req).unwrap();
    stream.flush().unwrap();
    let mut resp_bytes: Vec<u8> = Vec::new();
    let _: usize = stream.read_to_end(&mut resp_bytes).unwrap();
    let split_pos: usize = resp_bytes
        .windows(4)
        .position(|win: &[u8]| win == b"\r\n\r\n")
        .unwrap_or(resp_bytes.len());
    let head: String = String::from_utf8_lossy(&resp_bytes[..split_pos]).into_owned();
    let payload: Vec<u8> = if split_pos + 4 <= resp_bytes.len() {
        resp_bytes[split_pos + 4..].to_vec()
    } else {
        Vec::new()
    };
    (head, payload)
}

#[test]
fn blender_inspect_parses_synthetic_blend_v4_and_v5_gzip_without_blender_binary() {
    let tmp_dir: PathBuf = env::temp_dir().join("euv_cli_blender_inspect_blend_test");
    drop(fs::remove_dir_all(&tmp_dir));
    fs::create_dir_all(&tmp_dir).unwrap();
    let blend4_path: PathBuf = tmp_dir.join("scene_v42.blend");
    let blend5_gz_path: PathBuf = tmp_dir.join("scene_v51_gz.blend");
    let blend4: Vec<u8> = build_synthetic_blend(false);
    let blend5_gz: Vec<u8> = wrap_gzip_stored(&build_synthetic_blend(true));
    fs::write(&blend4_path, &blend4).unwrap();
    fs::write(&blend5_gz_path, &blend5_gz).unwrap();
    let cli_v4: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "inspect",
        blend4_path.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let out_v4: String = Cli::execute(&cli_v4).unwrap();
    let rep_v4: BlenderInspectReport = from_str::<BlenderInspectReport>(&out_v4).unwrap();
    assert_eq!(rep_v4.get_format(), BlenderAssetFormat::Blend);
    let blend_v4: &BlenderNativeBlendSummary = rep_v4.try_get_blend().as_ref().unwrap();
    assert_eq!(blend_v4.get_version(), "4.2");
    assert!(!blend_v4.get_is_large_header_v5());
    assert_eq!(blend_v4.get_compression(), "none");
    assert_eq!(blend_v4.get_dna_struct_count(), 1);
    assert_eq!(blend_v4.get_scenes(), &vec!["StudioScene".to_string()]);
    assert_eq!(blend_v4.get_objects(), &vec!["StudioCube".to_string()]);
    assert_eq!(
        blend_v4.get_materials(),
        &vec!["PrincipledSteel".to_string()]
    );
    assert_eq!(blend_v4.get_armatures(), &vec!["HeroRig".to_string()]);
    let cli_v5: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "inspect",
        blend5_gz_path.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let out_v5: String = Cli::execute(&cli_v5).unwrap();
    let rep_v5: BlenderInspectReport = from_str::<BlenderInspectReport>(&out_v5).unwrap();
    let blend_v5: &BlenderNativeBlendSummary = rep_v5.try_get_blend().as_ref().unwrap();
    assert_eq!(blend_v5.get_version(), "5.1");
    assert!(blend_v5.get_is_large_header_v5());
    assert_eq!(blend_v5.get_compression(), "gzip");
    assert_eq!(blend_v5.get_meshes(), &vec!["CubeMesh".to_string()]);
    let text_summary: String = format_blender_inspect_report(&rep_v5);
    assert!(text_summary.contains("blender_version: 5.1"));
    drop(fs::remove_dir_all(&tmp_dir));
}

#[test]
fn blender_inspect_import_and_bake_roundtrip_glb_to_euv3d() {
    let tmp_dir: PathBuf = env::temp_dir().join("euv_cli_blender_glb_euv3d_test");
    drop(fs::remove_dir_all(&tmp_dir));
    fs::create_dir_all(&tmp_dir).unwrap();
    let glb_path: PathBuf = tmp_dir.join("hero_cube.glb");
    let euv3d_path: PathBuf = tmp_dir.join("hero_cube.euv3d");
    let import_out_dir: PathBuf = tmp_dir.join("imported");
    let glb_bytes: Vec<u8> = build_synthetic_glb_cube();
    fs::write(&glb_path, &glb_bytes).unwrap();
    let inspect_glb_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "inspect",
        glb_path.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let glb_json: String = Cli::execute(&inspect_glb_cli).unwrap();
    let glb_rep: BlenderInspectReport = from_str::<BlenderInspectReport>(&glb_json).unwrap();
    assert_eq!(glb_rep.get_format(), BlenderAssetFormat::Glb);
    let glb_scene: &BlenderSceneSummary = glb_rep.try_get_scene().as_ref().unwrap();
    assert_eq!(glb_scene.get_name(), "HeroStudio");
    assert_eq!(glb_scene.get_mesh_count(), 1);
    assert_eq!(glb_scene.get_total_vertices(), 8);
    assert_eq!(glb_scene.get_total_triangles(), 12);
    assert_eq!(glb_scene.get_material_count(), 1);
    assert_eq!(glb_scene.get_camera_count(), 1);
    assert_eq!(glb_scene.get_light_count(), 1);
    assert!(
        glb_scene
            .get_collections()
            .contains(&"HeroAssets".to_string())
    );
    let bake_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "bake",
        glb_path.to_str().unwrap(),
        "--out",
        euv3d_path.to_str().unwrap(),
        "--lods",
        "4",
        "--meshlets",
        "--bvh4",
        "--json",
    ])
    .unwrap();
    let bake_json: String = Cli::execute(&bake_cli).unwrap();
    let bake_rep: BlenderBakeReport = from_str::<BlenderBakeReport>(&bake_json).unwrap();
    assert!(euv3d_path.is_file());
    assert!(bake_rep.get_output_bytes() > 64);
    assert_eq!(bake_rep.get_lod_levels(), 4);
    assert!(bake_rep.get_meshlets_enabled());
    assert!(bake_rep.get_bvh4_enabled());
    assert!(bake_rep.get_section_count() >= 4);
    let inspect_euv3d_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "inspect",
        euv3d_path.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let euv3d_json: String = Cli::execute(&inspect_euv3d_cli).unwrap();
    let euv3d_rep: BlenderInspectReport = from_str::<BlenderInspectReport>(&euv3d_json).unwrap();
    assert_eq!(euv3d_rep.get_format(), BlenderAssetFormat::Euv3d);
    let pkg: &BlenderEuv3dSummary = euv3d_rep.try_get_euv3d().as_ref().unwrap();
    assert!(pkg.get_has_bvh4());
    assert!(pkg.get_has_meshlets());
    assert_eq!(pkg.get_bvh_count(), 1);
    for section in pkg.get_sections().iter() {
        assert!(section.get_aligned_64());
    }
    let decoded_scene: &BlenderSceneSummary = euv3d_rep.try_get_scene().as_ref().unwrap();
    assert_eq!(decoded_scene.get_mesh_count(), 1);
    assert_eq!(decoded_scene.get_total_triangles(), 12);
    let import_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "import",
        glb_path.to_str().unwrap(),
        "--out",
        import_out_dir.to_str().unwrap(),
        "--bake",
        "--json",
    ])
    .unwrap();
    let import_json: String = Cli::execute(&import_cli).unwrap();
    let import_rep: BlenderImportReport = from_str::<BlenderImportReport>(&import_json).unwrap();
    assert!(Path::new(import_rep.try_get_asset_output_path().as_ref().unwrap()).is_file());
    assert!(Path::new(import_rep.try_get_baked_euv3d_path().as_ref().unwrap()).is_file());
    assert!(Path::new(import_rep.try_get_manifest_path().as_ref().unwrap()).is_file());
    let plan_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "bake",
        "character.blend",
        "--out",
        "dist/character.euv3d",
        "--plan",
    ])
    .unwrap();
    let plan_json: String = Cli::execute(&plan_cli).unwrap();
    let plan_rep: BlenderBakeReport = from_str::<BlenderBakeReport>(&plan_json).unwrap();
    assert_eq!(plan_rep.get_input_format(), BlenderAssetFormat::Blend);
    assert!(!plan_rep.get_planned_command().is_empty());
    drop(fs::remove_dir_all(&tmp_dir));
}

#[test]
fn blender_addon_install_print_and_write_produce_valid_python_syntax() {
    let print_cli: Cli =
        Cli::try_parse_from(["euv", "blender", "addon-install", "--print"]).unwrap();
    let py_source: String = Cli::execute(&print_cli).unwrap();
    assert!(py_source.contains("bl_info"));
    assert!(py_source.contains("depsgraph_update_post"));
    assert!(py_source.contains("9877"));
    assert!(py_source.contains("/blender/delta"));
    assert!(py_source.contains("/blender/asset/"));
    let tmp_dir: PathBuf = env::temp_dir().join("euv_cli_blender_addon_py_test");
    drop(fs::remove_dir_all(&tmp_dir));
    fs::create_dir_all(&tmp_dir).unwrap();
    let out_file: PathBuf = tmp_dir.join(BLENDER_LIVE_LINK_ADDON_FILENAME);
    let install_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "addon-install",
        "--out",
        out_file.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    let rep_json: String = Cli::execute(&install_cli).unwrap();
    let rep: BlenderAddonInstallReport = from_str::<BlenderAddonInstallReport>(&rep_json).unwrap();
    assert_eq!(rep.get_default_port(), DEFAULT_BLENDER_SYNC_PORT);
    assert_eq!(rep.get_byte_length(), py_source.len());
    assert!(out_file.is_file());
    let export_py_file: PathBuf = tmp_dir.join("export_blend_to_glb.py");
    fs::write(&export_py_file, EXPORT_BLEND_TO_GLB_PY).unwrap();
    let py_check: Output = Command::new("python3")
        .args([
            "-m",
            "py_compile",
            out_file.to_str().unwrap(),
            export_py_file.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        py_check.status.success(),
        "py_compile failed: {}",
        String::from_utf8_lossy(&py_check.stderr)
    );
    drop(fs::remove_dir_all(&tmp_dir));
}

#[test]
fn blender_doctor_probes_mcp_reachability_and_version_parser() {
    assert_eq!(
        parse_blender_version_line("Blender 5.1.0\n\tbuild date: 2026-04-01"),
        Some((5, 1, 0))
    );
    assert_eq!(
        parse_blender_version_line("Blender 4.2.3 LTS"),
        Some((4, 2, 3))
    );
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mock_port: u16 = listener.local_addr().unwrap().port();
    let cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "doctor",
        "--mcp-port",
        &mock_port.to_string(),
        "--json",
    ])
    .unwrap();
    let json_out: String = Cli::execute(&cli).unwrap();
    let rep: BlenderDoctorReport = from_str::<BlenderDoctorReport>(&json_out).unwrap();
    assert!(rep.get_mcp_reachable());
    assert_eq!(rep.get_mcp_port(), mock_port);
    assert_eq!(rep.get_live_sync_default_port(), 9877);
    let formatted: String = format_blender_doctor_report(&rep);
    assert!(formatted.contains("blender-mcp"));
    drop(listener);
}

#[cfg(feature = "update-server")]
#[test]
fn blender_live_sync_receives_delta_and_glb_and_streams_sse_on_ephemeral_port() {
    let tmp_dir: PathBuf = env::temp_dir().join("euv_cli_blender_live_sync_test");
    drop(fs::remove_dir_all(&tmp_dir));
    fs::create_dir_all(&tmp_dir).unwrap();
    let mut cfg: BlenderLiveSyncConfig = BlenderLiveSyncConfig::default();
    let _: &mut BlenderLiveSyncConfig = cfg
        .set_port(0)
        .set_out_dir(Some(tmp_dir.clone()))
        .set_heartbeat_ms(0);
    let mut handle: BlenderLiveSyncHandle = start_blender_live_sync_server(cfg).unwrap();
    let addr: SocketAddr = handle.address();
    assert_ne!(addr.port(), 0);
    let mut sse_stream: TcpStream = TcpStream::connect(addr).unwrap();
    sse_stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    sse_stream
        .write_all(
            b"GET /blender/events HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\n\r\n",
        )
        .unwrap();
    sse_stream.flush().unwrap();
    let mut sse_reader: BufReader<TcpStream> = BufReader::new(sse_stream);
    let mut header_buf: String = String::new();
    loop {
        let mut line: String = String::new();
        let read_n: usize = sse_reader.read_line(&mut line).unwrap();
        assert!(read_n > 0);
        header_buf.push_str(&line);
        if header_buf.ends_with("\r\n\r\n") {
            break;
        }
    }
    assert!(header_buf.contains("200"));
    assert!(
        header_buf
            .to_ascii_lowercase()
            .contains("text/event-stream")
    );
    let delta_body: &str = "{\"scene_name\":\"LiveStudio\",\"frame\":42,\"transforms\":[{\"name\":\"HeroCube\",\"translation\":[1.5,2.0,-3.0],\"rotation\":[0.0,0.7071,0.0,0.7071],\"scale\":[1.0,1.0,1.0]}],\"materials\":[{\"name\":\"BrushedTitanium\",\"metallic\":0.95,\"roughness\":0.18,\"clearcoat\":0.75}]}";
    let (delta_head, delta_resp): (String, Vec<u8>) = raw_http_request(
        addr,
        "POST",
        "/blender/delta",
        Some("application/json"),
        delta_body.as_bytes(),
    );
    assert!(delta_head.contains("200"));
    let delta_resp_str: String = String::from_utf8_lossy(&delta_resp).into_owned();
    assert!(delta_resp_str.contains("\"seq\":1"));
    assert!(delta_resp_str.contains("\"kind\":\"delta\""));
    let glb_bytes: Vec<u8> = build_synthetic_glb_cube();
    let (asset_head, asset_resp): (String, Vec<u8>) = raw_http_request(
        addr,
        "POST",
        "/blender/asset/hero",
        Some("model/gltf-binary"),
        &glb_bytes,
    );
    assert!(asset_head.contains("200"));
    let notice: BlenderLiveAssetNotice =
        from_str::<BlenderLiveAssetNotice>(&String::from_utf8_lossy(&asset_resp)).unwrap();
    assert_eq!(notice.get_seq(), 2);
    assert_eq!(notice.get_asset_id(), "hero");
    assert_eq!(notice.get_format(), BlenderAssetFormat::Glb);
    assert_eq!(notice.get_mesh_count(), 1);
    assert_eq!(notice.get_triangle_count(), 12);
    assert!(tmp_dir.join("hero.glb").is_file());
    let mut sse_collected: String = String::new();
    for _ in 0..40 {
        let mut line: String = String::new();
        let bytes_read: usize = sse_reader.read_line(&mut line).unwrap();
        if bytes_read == 0 {
            break;
        }
        sse_collected.push_str(&line);
        if sse_collected.contains("event: blender.delta")
            && sse_collected.contains("event: blender.asset")
            && sse_collected.contains("\"asset_id\":\"hero\"")
            && sse_collected.contains("\"LiveStudio\"")
        {
            break;
        }
    }
    assert!(sse_collected.contains("event: blender.delta"));
    assert!(sse_collected.contains("event: blender.asset"));
    assert!(sse_collected.contains("\"LiveStudio\""));
    assert!(sse_collected.contains("\"asset_id\":\"hero\""));
    let (get_head, fetched_glb): (String, Vec<u8>) =
        raw_http_request(addr, "GET", "/blender/asset/hero", None, &[]);
    assert!(get_head.contains("200"));
    assert!(get_head.to_ascii_lowercase().contains("model/gltf-binary"));
    assert_eq!(fetched_glb, glb_bytes);
    let (status_head, status_body): (String, Vec<u8>) =
        raw_http_request(addr, "GET", "/blender/status", None, &[]);
    assert!(status_head.contains("200"));
    let status_rep: BlenderLiveSyncReport =
        from_str::<BlenderLiveSyncReport>(&String::from_utf8_lossy(&status_body)).unwrap();
    assert_eq!(status_rep.get_latest_seq(), 2);
    assert_eq!(status_rep.get_delta_count(), 1);
    assert_eq!(status_rep.get_asset_count(), 1);
    assert_eq!(status_rep.get_asset_ids(), &vec!["hero".to_string()]);
    handle.shutdown();
    let watch_glb: PathBuf = tmp_dir.join("watch_cube.glb");
    let watch_out: PathBuf = tmp_dir.join("watch_out");
    fs::write(&watch_glb, &glb_bytes).unwrap();
    let watch_cli: Cli = Cli::try_parse_from([
        "euv",
        "blender",
        "watch",
        watch_glb.to_str().unwrap(),
        "--out",
        watch_out.to_str().unwrap(),
        "--port",
        "0",
        "--once",
        "--json",
    ])
    .unwrap();
    let watch_json: String = Cli::execute(&watch_cli).unwrap();
    let watch_rep: BlenderWatchReport = from_str::<BlenderWatchReport>(&watch_json).unwrap();
    assert_eq!(watch_rep.get_baked_assets().len(), 1);
    assert!(watch_out.join("watch_cube.euv3d").is_file());
    assert!(watch_rep.try_get_live_sync_url().is_some());
    drop(fs::remove_dir_all(&tmp_dir));
}
