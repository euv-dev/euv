use super::*;

fn push_glb_aligned(bin: &mut Vec<u8>, bytes: &[u8]) -> (usize, usize) {
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let offset: usize = bin.len();
    bin.extend_from_slice(bytes);
    (offset, bytes.len())
}

fn build_uv_sphere_mesh(lat_segs: usize, lon_segs: usize, radius: f32) -> Mesh3D {
    let mut vertices: Vec<Vertex3D> = Vec::new();
    let mut indices: Vec<[u32; 3]> = Vec::new();
    let rings: usize = lat_segs.max(4);
    let sectors: usize = lon_segs.max(6);
    for ring_idx in 0..=rings {
        let v_frac: f32 = (ring_idx as f32) / (rings as f32);
        let phi: f32 = v_frac * PI;
        let sin_phi: f32 = phi.sin();
        let cos_phi: f32 = phi.cos();
        for sec_idx in 0..=sectors {
            let u_frac: f32 = (sec_idx as f32) / (sectors as f32);
            let theta: f32 = u_frac * 2.0 * PI;
            let sin_theta: f32 = theta.sin();
            let cos_theta: f32 = theta.cos();
            let normal_vec: Vec3 = Vec3::new(sin_phi * cos_theta, cos_phi, sin_phi * sin_theta);
            let pos_vec: Vec3 = normal_vec.scale(radius);
            let tangent_vec: Vec3 = Vec3::new(-sin_theta, 0.0, cos_theta).normalize();
            vertices.push(Vertex3D::from_full(
                pos_vec,
                normal_vec.normalize(),
                [
                    tangent_vec.get_x(),
                    tangent_vec.get_y(),
                    tangent_vec.get_z(),
                    1.0,
                ],
                [u_frac, v_frac],
                [u_frac, v_frac],
                [255, 255, 255, 255],
                7,
            ));
        }
    }
    let stride: u32 = (sectors + 1) as u32;
    for ring_idx in 0..rings {
        for sec_idx in 0..sectors {
            let row0: u32 = (ring_idx as u32) * stride + (sec_idx as u32);
            let row1: u32 = row0 + stride;
            indices.push([row0, row0 + 1, row1]);
            indices.push([row1, row0 + 1, row1 + 1]);
        }
    }
    let mut sphere: Mesh3D = Mesh3D::from_parts(
        "calibration_uv_sphere".to_string(),
        vertices,
        indices,
        PbrMaterial::default(),
    );
    sphere.set_is_closed(true);
    sphere
}

fn build_runtime_roundtrip_glb() -> Vec<u8> {
    let mut bin: Vec<u8> = Vec::new();
    let positions: [[f32; 3]; 4] = [
        [-0.5, 0.0, 0.0],
        [0.5, 0.0, 0.0],
        [0.5, 1.0, 0.0],
        [-0.5, 1.0, 0.0],
    ];
    let mut pos_bytes: Vec<u8> = Vec::with_capacity(48);
    for point in positions.iter() {
        for lane in point.iter() {
            pos_bytes.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let (pos_off, pos_len): (usize, usize) = push_glb_aligned(&mut bin, &pos_bytes);
    let mut norm_bytes: Vec<u8> = Vec::with_capacity(48);
    for _ in 0..4usize {
        for lane in [0.0_f32, 0.0, 1.0] {
            norm_bytes.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let (norm_off, norm_len): (usize, usize) = push_glb_aligned(&mut bin, &norm_bytes);
    let mut uv_bytes: Vec<u8> = Vec::with_capacity(32);
    for uv in [[0.0_f32, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]] {
        uv_bytes.extend_from_slice(&uv[0].to_le_bytes());
        uv_bytes.extend_from_slice(&uv[1].to_le_bytes());
    }
    let (uv_off, uv_len): (usize, usize) = push_glb_aligned(&mut bin, &uv_bytes);
    let joints_bytes: [u8; 16] = [0, 1, 0, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0];
    let (jnt_off, jnt_len): (usize, usize) = push_glb_aligned(&mut bin, &joints_bytes);
    let mut weights_bytes: Vec<u8> = Vec::with_capacity(64);
    for weight_vec in [
        [1.0_f32, 0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
    ] {
        for lane in weight_vec.iter() {
            weights_bytes.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let (wgt_off, wgt_len): (usize, usize) = push_glb_aligned(&mut bin, &weights_bytes);
    let mut idx_bytes: Vec<u8> = Vec::with_capacity(12);
    for idx in [0_u16, 1, 2, 0, 2, 3] {
        idx_bytes.extend_from_slice(&idx.to_le_bytes());
    }
    let (idx_off, idx_len): (usize, usize) = push_glb_aligned(&mut bin, &idx_bytes);
    let mut morph_bytes: Vec<u8> = Vec::with_capacity(48);
    for delta in [
        [0.0_f32, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.5, 0.0],
        [0.0, 0.5, 0.0],
    ] {
        for lane in delta.iter() {
            morph_bytes.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let (morph_off, morph_len): (usize, usize) = push_glb_aligned(&mut bin, &morph_bytes);
    let ibm0: Mat4 = Mat4::identity();
    let ibm1: Mat4 = Mat4::from_trs_quat(
        Vec3::new(0.0, -1.0, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    let mut ibm_bytes: Vec<u8> = Vec::with_capacity(128);
    for mat_item in [ibm0, ibm1] {
        for elem in mat_item.get_elements() {
            ibm_bytes.extend_from_slice(&elem.to_le_bytes());
        }
    }
    let (ibm_off, ibm_len): (usize, usize) = push_glb_aligned(&mut bin, &ibm_bytes);
    let mut time_bytes: Vec<u8> = Vec::with_capacity(8);
    for time_val in [0.0_f32, 1.0] {
        time_bytes.extend_from_slice(&time_val.to_le_bytes());
    }
    let (time_off, time_len): (usize, usize) = push_glb_aligned(&mut bin, &time_bytes);
    let mut anim_pos_bytes: Vec<u8> = Vec::with_capacity(24);
    for pos_val in [[2.0_f32, 0.0, 0.0], [6.0, 0.0, 0.0]] {
        for lane in pos_val.iter() {
            anim_pos_bytes.extend_from_slice(&lane.to_le_bytes());
        }
    }
    let (apos_off, apos_len): (usize, usize) = push_glb_aligned(&mut bin, &anim_pos_bytes);
    let mut anim_morph_bytes: Vec<u8> = Vec::with_capacity(8);
    for mw_val in [0.0_f32, 1.0] {
        anim_morph_bytes.extend_from_slice(&mw_val.to_le_bytes());
    }
    let (amw_off, amw_len): (usize, usize) = push_glb_aligned(&mut bin, &anim_morph_bytes);
    let mut tex_rgba: Vec<u8> = Vec::with_capacity(4 * 4 * 4);
    for row_idx in 0..4_u8 {
        for col_idx in 0..4_u8 {
            tex_rgba.extend_from_slice(&[80 + col_idx * 40, 120 + row_idx * 30, 210, 255]);
        }
    }
    let png_bytes: Vec<u8> =
        DecodedRgbaImage::encode_png_rgba(4, 4, &tex_rgba).expect("encode runtime fixture png");
    let (png_off, png_len): (usize, usize) = push_glb_aligned(&mut bin, &png_bytes);
    let doc: Value = json!({
        "asset": { "version": "2.0", "generator": "Blender 4.3 glTF Test" },
        "extensionsUsed": [
            "KHR_materials_clearcoat",
            "KHR_materials_sheen",
            "KHR_materials_emissive_strength",
            "KHR_lights_punctual"
        ],
        "extensions": {
            "KHR_lights_punctual": {
                "lights": [
                    { "name": "KeyPoint", "type": "point", "color": [1.0, 0.9, 0.8], "intensity": 12.0, "range": 15.0 },
                    { "name": "FillSpot", "type": "spot", "color": [0.7, 0.85, 1.0], "intensity": 8.0, "range": 20.0, "spot": { "innerConeAngle": 0.25, "outerConeAngle": 0.65 } }
                ]
            }
        },
        "scene": 0,
        "scenes": [{ "name": "RuntimeScene", "nodes": [0, 4, 5, 6] }],
        "nodes": [
            { "name": "ParentPivot", "translation": [2.0, 0.0, 0.0], "children": [1, 2], "extras": { "collections": ["Hero"] } },
            { "name": "SkinnedBanner", "mesh": 0, "skin": 0, "translation": [0.0, 1.0, 0.0], "weights": [0.0], "extras": { "collections": ["Hero"] } },
            { "name": "JointRoot", "translation": [0.0, 1.0, 0.0], "children": [3] },
            { "name": "JointTip", "translation": [0.0, 1.0, 0.0] },
            { "name": "MainPerspCam", "camera": 0, "translation": [0.0, 2.0, 6.0] },
            { "name": "OrthoDraftCam", "camera": 1, "translation": [0.0, 2.0, 8.0] },
            { "name": "PointLightNode", "translation": [2.0, 4.0, 3.0], "extensions": { "KHR_lights_punctual": { "light": 0 } } }
        ],
        "cameras": [
            { "name": "PerspCam", "type": "perspective", "perspective": { "yfov": 0.85, "znear": 0.1, "zfar": 200.0 } },
            { "name": "OrthoCam", "type": "orthographic", "orthographic": { "xmag": 4.0, "ymag": 3.0, "znear": 0.1, "zfar": 100.0 } }
        ],
        "skins": [
            { "name": "BannerRig", "joints": [2, 3], "skeleton": 2, "inverseBindMatrices": 7 }
        ],
        "meshes": [
            {
                "name": "BannerMesh",
                "weights": [0.0],
                "extras": { "targetNames": ["StretchUp"] },
                "primitives": [{
                    "attributes": {
                        "POSITION": 0,
                        "NORMAL": 1,
                        "TEXCOORD_0": 2,
                        "JOINTS_0": 3,
                        "WEIGHTS_0": 4
                    },
                    "indices": 5,
                    "material": 0,
                    "targets": [{ "POSITION": 6 }]
                }]
            }
        ],
        "materials": [
            {
                "name": "ClearcoatBanner",
                "doubleSided": true,
                "pbrMetallicRoughness": {
                    "baseColorFactor": [0.9, 0.35, 0.25, 1.0],
                    "baseColorTexture": { "index": 0 },
                    "metallicFactor": 0.2,
                    "roughnessFactor": 0.35
                },
                "emissiveFactor": [0.1, 0.05, 0.0],
                "extensions": {
                    "KHR_materials_emissive_strength": { "emissiveStrength": 2.0 },
                    "KHR_materials_clearcoat": { "clearcoatFactor": 0.8, "clearcoatRoughnessFactor": 0.1 },
                    "KHR_materials_sheen": { "sheenColorFactor": [0.6, 0.6, 0.7], "sheenRoughnessFactor": 0.4 }
                }
            }
        ],
        "textures": [{ "source": 0 }],
        "images": [{ "bufferView": 11, "mimeType": "image/png" }],
        "animations": [
            {
                "name": "SlideAndStretch",
                "samplers": [
                    { "input": 8, "interpolation": "LINEAR", "output": 9 },
                    { "input": 8, "interpolation": "LINEAR", "output": 10 }
                ],
                "channels": [
                    { "sampler": 0, "target": { "node": 0, "path": "translation" } },
                    { "sampler": 1, "target": { "node": 1, "path": "weights" } }
                ]
            }
        ],
        "buffers": [{ "byteLength": bin.len() }],
        "bufferViews": [
            { "buffer": 0, "byteOffset": pos_off, "byteLength": pos_len },
            { "buffer": 0, "byteOffset": norm_off, "byteLength": norm_len },
            { "buffer": 0, "byteOffset": uv_off, "byteLength": uv_len },
            { "buffer": 0, "byteOffset": jnt_off, "byteLength": jnt_len },
            { "buffer": 0, "byteOffset": wgt_off, "byteLength": wgt_len },
            { "buffer": 0, "byteOffset": idx_off, "byteLength": idx_len },
            { "buffer": 0, "byteOffset": morph_off, "byteLength": morph_len },
            { "buffer": 0, "byteOffset": ibm_off, "byteLength": ibm_len },
            { "buffer": 0, "byteOffset": time_off, "byteLength": time_len },
            { "buffer": 0, "byteOffset": apos_off, "byteLength": apos_len },
            { "buffer": 0, "byteOffset": amw_off, "byteLength": amw_len },
            { "buffer": 0, "byteOffset": png_off, "byteLength": png_len }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 1, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 2, "componentType": 5126, "count": 4, "type": "VEC2" },
            { "bufferView": 3, "componentType": 5121, "count": 4, "type": "VEC4" },
            { "bufferView": 4, "componentType": 5126, "count": 4, "type": "VEC4" },
            { "bufferView": 5, "componentType": 5123, "count": 6, "type": "SCALAR" },
            { "bufferView": 6, "componentType": 5126, "count": 4, "type": "VEC3" },
            { "bufferView": 7, "componentType": 5126, "count": 2, "type": "MAT4" },
            { "bufferView": 8, "componentType": 5126, "count": 2, "type": "SCALAR" },
            { "bufferView": 9, "componentType": 5126, "count": 2, "type": "VEC3" },
            { "bufferView": 10, "componentType": 5126, "count": 2, "type": "SCALAR" }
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
    glb.extend_from_slice(&0x4654_6C67_u32.to_le_bytes());
    glb.extend_from_slice(&2_u32.to_le_bytes());
    glb.extend_from_slice(&total_len.to_le_bytes());
    glb.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x4E4F_534A_u32.to_le_bytes());
    glb.extend_from_slice(&json_bytes);
    glb.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x004E_4942_u32.to_le_bytes());
    glb.extend_from_slice(&bin);
    glb
}

fn pixel_luminance(img: &ImageBuffer, px: u32, py: u32) -> f32 {
    let idx: usize = ((py as usize) * (img.get_width() as usize) + (px as usize)) * 4;
    let data: &[u8] = img.get_pixels();
    0.2126 * f32::from(data[idx])
        + 0.7152 * f32::from(data[idx + 1])
        + 0.0722 * f32::from(data[idx + 2])
}

#[test]
fn test_three_bone_lbs_and_dqs_skinning_with_non_identity_ibm_and_twist_volume() {
    let mut graph: SceneGraph3D = SceneGraph3D::default();
    let mesh_node_id: u32 = graph.add_node(SceneNode3D::from_name("SkinnedMeshNode", None));
    graph.set_local_trs(
        mesh_node_id,
        Vec3::new(5.0, 0.0, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    let joint_root: u32 = graph.add_node(SceneNode3D::from_name("JointRoot", None));
    graph.set_local_trs(
        joint_root,
        Vec3::new(5.0, 0.0, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    let joint_mid: u32 = graph.add_node(SceneNode3D::from_name("JointMid", Some(joint_root)));
    graph.set_local_trs(
        joint_mid,
        Vec3::new(0.0, 1.0, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    let joint_tip: u32 = graph.add_node(SceneNode3D::from_name("JointTip", Some(joint_mid)));
    graph.set_local_trs(
        joint_tip,
        Vec3::new(0.0, 1.0, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    let _: usize = graph.propagate_world_matrices();
    let ibm0: Mat4 =
        Mat4::from_trs_quat(Vec3::new(0.0, 0.0, 0.0), Quat::identity(), Vec3::splat(1.0));
    let ibm1: Mat4 = Mat4::from_trs_quat(
        Vec3::new(0.0, -1.0, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    let ibm2: Mat4 = Mat4::from_trs_quat(
        Vec3::new(0.0, -2.0, 0.0),
        Quat::identity(),
        Vec3::splat(1.0),
    );
    let mut skin: Skin3D = Skin3D::new(
        "ThreeBoneRig",
        vec![joint_root, joint_mid, joint_tip],
        Some(joint_root),
        vec![ibm0, ibm1, ibm2],
    );
    let mesh_world: Mat4 = graph.get_nodes()[mesh_node_id as usize].get_world_matrix();
    let vertices: Vec<Vertex3D> = vec![
        Vertex3D::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
        Vertex3D::new(Vec3::new(1.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
        Vertex3D::new(Vec3::new(0.0, 2.5, 0.0), Vec3::new(0.0, 1.0, 0.0)),
    ];
    let influences: Vec<MeshSkinInfluence3D> = vec![
        MeshSkinInfluence3D::new([0, 0, 0, 0], [1.0, 0.0, 0.0, 0.0], [0; 4], [0.0; 4]),
        MeshSkinInfluence3D::new([0, 1, 0, 0], [0.5, 0.5, 0.0, 0.0], [0; 4], [0.0; 4]),
        MeshSkinInfluence3D::new([2, 0, 0, 0], [1.0, 0.0, 0.0, 0.0], [0; 4], [0.0; 4]),
    ];
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        "ThreeBoneMesh".to_string(),
        vertices.clone(),
        vec![[0, 1, 2]],
        PbrMaterial::default(),
    );
    mesh.set_skin_influences(influences);
    let mut scratch: SkinPaletteScratch3D = SkinPaletteScratch3D::default();
    let did_rest: bool = skin.deform_mesh_into(&mesh, &[], mesh_world, &graph, &mut scratch);
    assert!(did_rest);
    for (idx, rest_v) in vertices.iter().enumerate() {
        let deformed_p: Vec3 = scratch.get_skinned_vertices()[idx].get_position();
        assert!(
            deformed_p.sub(rest_v.get_position()).length() < 1.0e-4,
            "bind pose vertex {} diverged: {:?}",
            idx,
            deformed_p
        );
    }
    graph.set_local_trs(
        joint_mid,
        Vec3::new(0.0, 1.0, 0.0),
        Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), FRAC_PI_2),
        Vec3::splat(1.0),
    );
    let _: usize = graph.propagate_world_matrices();
    skin.set_skinning_mode(SkinningMode::LinearBlend);
    let _: bool = skin.deform_mesh_into(&mesh, &[], mesh_world, &graph, &mut scratch);
    let tip_bent: Vec3 = scratch.get_skinned_vertices()[2].get_position();
    assert!(
        tip_bent.sub(Vec3::new(-1.5, 1.0, 0.0)).length() < 1.0e-4,
        "90-deg bent tip expected (-1.5, 1.0, 0.0), got {:?}",
        tip_bent
    );
    graph.set_local_trs(
        joint_mid,
        Vec3::new(0.0, 1.0, 0.0),
        Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), PI),
        Vec3::splat(1.0),
    );
    let _: usize = graph.propagate_world_matrices();
    skin.set_skinning_mode(SkinningMode::LinearBlend);
    let _: bool = skin.deform_mesh_into(&mesh, &[], mesh_world, &graph, &mut scratch);
    let lbs_ring_pos: Vec3 = scratch.get_skinned_vertices()[1].get_position();
    let lbs_radius: f32 = (lbs_ring_pos.get_x() * lbs_ring_pos.get_x()
        + lbs_ring_pos.get_z() * lbs_ring_pos.get_z())
    .sqrt();
    assert!(
        lbs_radius < 0.05,
        "LBS should exhibit candy-wrapper collapse at 180 deg twist, got radius {}",
        lbs_radius
    );
    skin.set_skinning_mode(SkinningMode::DualQuaternion);
    let _: bool = skin.deform_mesh_into(&mesh, &[], mesh_world, &graph, &mut scratch);
    let dqs_ring_pos: Vec3 = scratch.get_skinned_vertices()[1].get_position();
    let dqs_radius: f32 = (dqs_ring_pos.get_x() * dqs_ring_pos.get_x()
        + dqs_ring_pos.get_z() * dqs_ring_pos.get_z())
    .sqrt();
    assert!(
        (dqs_radius - 1.0).abs() < 1.0e-4,
        "DQS must preserve radial volume at 180 deg twist, got radius {} at {:?}",
        dqs_radius,
        dqs_ring_pos
    );
    assert!((dqs_ring_pos.get_y() - 1.0).abs() < 1.0e-4);
    let mat_cap_before: usize = scratch.get_skin_matrices().capacity();
    let vert_cap_before: usize = scratch.get_skinned_vertices().capacity();
    for _ in 0..8usize {
        let _: bool = skin.deform_mesh_into(&mesh, &[], mesh_world, &graph, &mut scratch);
    }
    assert_eq!(scratch.get_skin_matrices().capacity(), mat_cap_before);
    assert_eq!(scratch.get_skinned_vertices().capacity(), vert_cap_before);
}

#[test]
fn test_two_target_shape_key_morphing_before_skinning_order() {
    let mut graph: SceneGraph3D = SceneGraph3D::default();
    let bone_id: u32 = graph.add_node(SceneNode3D::from_name("RotateBone", None));
    graph.set_local_trs(
        bone_id,
        Vec3::zero(),
        Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), FRAC_PI_2),
        Vec3::splat(1.0),
    );
    let _: usize = graph.propagate_world_matrices();
    let skin: Skin3D = Skin3D::new(
        "SingleBoneSkin",
        vec![bone_id],
        Some(bone_id),
        vec![Mat4::identity()],
    );
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        "MorphSkinMesh".to_string(),
        vec![Vertex3D::new(
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        )],
        vec![[0, 0, 0]],
        PbrMaterial::default(),
    );
    mesh.set_skin_influences(vec![MeshSkinInfluence3D::new(
        [0, 0, 0, 0],
        [1.0, 0.0, 0.0, 0.0],
        [0; 4],
        [0.0; 4],
    )]);
    let mut target_x: MorphTarget3D = MorphTarget3D::default();
    target_x.set_name("ExpandX".to_string());
    target_x.set_delta_positions(vec![[2.0, 0.0, 0.0]]);
    target_x.set_delta_normals(vec![[0.0, 0.0, 0.0]]);
    let mut target_y: MorphTarget3D = MorphTarget3D::default();
    target_y.set_name("ExpandY".to_string());
    target_y.set_delta_positions(vec![[0.0, 3.0, 0.0]]);
    target_y.set_delta_normals(vec![[0.0, 1.0, 0.0]]);
    mesh.set_morph_targets(vec![target_x, target_y]);
    let mut scratch: SkinPaletteScratch3D = SkinPaletteScratch3D::default();
    let did_deform: bool =
        skin.deform_mesh_into(&mesh, &[0.5, 1.0], Mat4::identity(), &graph, &mut scratch);
    assert!(did_deform);
    let out_vert: Vertex3D = scratch.get_skinned_vertices()[0];
    let expected_pos: Vec3 = Vec3::new(-3.0, 2.0, 0.0);
    assert!(
        out_vert.get_position().sub(expected_pos).length() < 1.0e-4,
        "Shape keys must run before armature skinning: expected {:?}, got {:?}",
        expected_pos,
        out_vert.get_position()
    );
    let expected_norm: Vec3 = Vec3::new(-FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0);
    assert!(
        out_vert.get_normal().sub(expected_norm).length() < 1.0e-4,
        "Morphed normal must be rotated by skin: expected {:?}, got {:?}",
        expected_norm,
        out_vert.get_normal()
    );
}

#[test]
fn test_gltf_interpolation_modes_and_nla_mixer_crossfade_additive_mask() {
    let mut step_sampler: ImportedAnimationSampler3D = ImportedAnimationSampler3D::default();
    step_sampler.set_timestamps(vec![0.0, 1.0]);
    step_sampler.set_values(vec![0.0, 0.0, 0.0, 10.0, 0.0, 0.0]);
    step_sampler.set_value_stride(3);
    step_sampler.set_interpolation(GltfInterpolationMode::Step);
    let mut sampled: Vec<f32> = Vec::new();
    sample_gltf_sampler_into(&step_sampler, 0.5, false, &mut sampled);
    assert_eq!(sampled.len(), 3);
    assert!((sampled[0] - 0.0).abs() < 1.0e-5);
    sample_gltf_sampler_into(&step_sampler, 1.0, false, &mut sampled);
    assert!((sampled[0] - 10.0).abs() < 1.0e-5);
    let rot_90: Quat = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), FRAC_PI_2);
    let mut linear_rot_sampler: ImportedAnimationSampler3D = ImportedAnimationSampler3D::default();
    linear_rot_sampler.set_timestamps(vec![0.0, 1.0]);
    linear_rot_sampler.set_values(vec![
        0.0,
        0.0,
        0.0,
        1.0,
        -rot_90.get_x(),
        -rot_90.get_y(),
        -rot_90.get_z(),
        -rot_90.get_w(),
    ]);
    linear_rot_sampler.set_value_stride(4);
    linear_rot_sampler.set_interpolation(GltfInterpolationMode::Linear);
    sample_gltf_sampler_into(&linear_rot_sampler, 0.5, true, &mut sampled);
    assert_eq!(sampled.len(), 4);
    let mid_quat: Quat =
        Quat::from_xyzw(sampled[0], sampled[1], sampled[2], sampled[3]).normalize();
    let expected_45: Quat = Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), PI * 0.25);
    assert!(mid_quat.dot(expected_45).abs() > 0.9999);
    let mut cubic_sampler: ImportedAnimationSampler3D = ImportedAnimationSampler3D::default();
    cubic_sampler.set_timestamps(vec![0.0, 2.0]);
    cubic_sampler.set_values(vec![0.0, 0.0, 3.0, 0.0, 1.0, 0.0]);
    cubic_sampler.set_value_stride(1);
    cubic_sampler.set_interpolation(GltfInterpolationMode::CubicSpline);
    sample_gltf_sampler_into(&cubic_sampler, 0.5, false, &mut sampled);
    let s_25: f32 = 0.25;
    let dt_val: f32 = 2.0;
    let expected_25: f32 = dt_val * (s_25 * s_25 * s_25 - 2.0 * s_25 * s_25 + s_25) * 3.0
        + (-2.0 * s_25 * s_25 * s_25 + 3.0 * s_25 * s_25);
    assert!(
        (sampled[0] - expected_25).abs() < 1.0e-5,
        "CUBICSPLINE at t=0.5 expected {}, got {}",
        expected_25,
        sampled[0]
    );
    sample_gltf_sampler_into(&cubic_sampler, 1.0, false, &mut sampled);
    let expected_50: f32 = dt_val * (0.125 - 0.5 + 0.5) * 3.0 + (-0.25 + 0.75);
    assert!(
        (sampled[0] - expected_50).abs() < 1.0e-5,
        "CUBICSPLINE at t=1.0 expected {}, got {}",
        expected_50,
        sampled[0]
    );
    let mut graph: SceneGraph3D = SceneGraph3D::default();
    let node_a: u32 = graph.add_node(SceneNode3D::from_name("NodeA", None));
    let node_b: u32 = graph.add_node(SceneNode3D::from_name("NodeB", None));
    let _: usize = graph.propagate_world_matrices();
    let mut mixer: AnimationMixer3D = AnimationMixer3D::default();
    mixer.capture_rest_pose(&graph);
    let make_const_vec3_sampler: fn([f32; 3]) -> ImportedAnimationSampler3D =
        |vec_val: [f32; 3]| -> ImportedAnimationSampler3D {
            let mut s_item: ImportedAnimationSampler3D = ImportedAnimationSampler3D::default();
            s_item.set_timestamps(vec![0.0, 1.0]);
            s_item.set_values(vec![
                vec_val[0], vec_val[1], vec_val[2], vec_val[0], vec_val[1], vec_val[2],
            ]);
            s_item.set_value_stride(3);
            s_item.set_interpolation(GltfInterpolationMode::Linear);
            s_item
        };
    let mut clip_base: ImportedAnimationClip3D = ImportedAnimationClip3D::default();
    clip_base.set_name("BaseClip".to_string());
    clip_base.set_duration_secs(1.0);
    clip_base.set_samplers(vec![
        make_const_vec3_sampler([10.0, 0.0, 0.0]),
        make_const_vec3_sampler([4.0, 0.0, 0.0]),
    ]);
    clip_base.set_channels(vec![
        ImportedAnimationChannel3D::new(node_a, GltfAnimationPath::Translation, 0),
        ImportedAnimationChannel3D::new(node_b, GltfAnimationPath::Translation, 1),
    ]);
    let mut clip_override: ImportedAnimationClip3D = ImportedAnimationClip3D::default();
    clip_override.set_name("OverrideClip".to_string());
    clip_override.set_duration_secs(1.0);
    clip_override.set_samplers(vec![make_const_vec3_sampler([20.0, 0.0, 0.0])]);
    clip_override.set_channels(vec![
        ImportedAnimationChannel3D::new(node_a, GltfAnimationPath::Translation, 0),
        ImportedAnimationChannel3D::new(node_b, GltfAnimationPath::Translation, 0),
    ]);
    let mut clip_additive: ImportedAnimationClip3D = ImportedAnimationClip3D::default();
    clip_additive.set_name("AdditiveClip".to_string());
    clip_additive.set_duration_secs(1.0);
    clip_additive.set_samplers(vec![make_const_vec3_sampler([0.0, 4.0, 0.0])]);
    clip_additive.set_channels(vec![ImportedAnimationChannel3D::new(
        node_a,
        GltfAnimationPath::Translation,
        0,
    )]);
    let idx_base: usize = mixer.add_clip(clip_base);
    let idx_over: usize = mixer.add_clip(clip_override);
    let idx_add: usize = mixer.add_clip(clip_additive);
    let _: usize = mixer.push_layer(
        *NlaLayer3D::new(idx_base)
            .with_weight(1.0)
            .set_blend_mode(NlaBlendMode::Override),
    );
    let mut layer_cross: NlaLayer3D = NlaLayer3D::new(idx_over).with_weight(0.0);
    let _: &mut NlaLayer3D = layer_cross
        .set_blend_mode(NlaBlendMode::Override)
        .set_joint_mask(1_u64 << (node_a as u64));
    let cross_idx: usize = mixer.push_layer(layer_cross);
    let _: bool = mixer.crossfade_layer(cross_idx, 1.0, 1.0);
    let _: usize = mixer.push_layer(
        *NlaLayer3D::new(idx_add)
            .with_weight(0.5)
            .set_blend_mode(NlaBlendMode::Additive),
    );
    let touched: usize = mixer.advance_and_apply(0.5, &mut graph);
    assert!(touched >= 2);
    let pos_a: Vec3 = graph.get_nodes()[node_a as usize].get_local_translation();
    let pos_b: Vec3 = graph.get_nodes()[node_b as usize].get_local_translation();
    assert!(
        (pos_a.get_x() - 15.0).abs() < 1.0e-4 && (pos_a.get_y() - 2.0).abs() < 1.0e-4,
        "NLA crossfade + additive expected (15.0, 2.0, 0.0), got {:?}",
        pos_a
    );
    assert!(
        (pos_b.get_x() - 4.0).abs() < 1.0e-4,
        "Masked node B must stay on layer 0 at x=4.0, got {:?}",
        pos_b
    );
}

#[test]
fn test_world3d_load_imported_scene_glb_live_delta_collections_and_cameras() {
    let glb_bytes: Vec<u8> = build_runtime_roundtrip_glb();
    let mut world: World3D = World3D::default();
    let loaded_objs: Vec<usize> = world
        .load_glb_bytes(glb_bytes.as_slice())
        .expect("load synthetic runtime glb");
    assert_eq!(loaded_objs.len(), 1);
    assert_eq!(world.get_principled_materials().len(), 1);
    assert_eq!(world.get_textures().len(), 1);
    assert_eq!(world.get_skins().len(), 1);
    assert_eq!(world.get_scene_cameras().len(), 2);
    assert_eq!(world.get_point_lights().len(), 1);
    assert!(world.is_object_visible(0));
    let init_pos: Vec3 = world.get_objects()[0].get_transform().get_position();
    assert!(
        init_pos.sub(Vec3::new(2.0, 1.0, 0.0)).length() < 1.0e-4,
        "Hierarchical parent+child world pos expected (2, 1, 0), got {:?}",
        init_pos
    );
    let ticked: usize = world.tick_animations(0.5);
    assert!(ticked > 0);
    let anim_pos: Vec3 = world.get_objects()[0].get_transform().get_position();
    assert!(
        (anim_pos.get_x() - 4.0).abs() < 1.0e-3,
        "Animated parent slide at t=0.5 expected x=4.0, got {:?}",
        anim_pos
    );
    let deformed_opt: Option<&Mesh3D> = world.deformed_mesh_for_object(0);
    assert!(deformed_opt.is_some());
    let top_vertex_y: f32 = deformed_opt.expect("deformed banner mesh").get_vertices()[2]
        .get_position()
        .get_y();
    assert!(
        (top_vertex_y - 1.25).abs() < 1.0e-3,
        "Animated shape key at t=0.5 expected y=1.25, got {}",
        top_vertex_y
    );
    let saved_cam: Camera3D = world.get_camera();
    let delta_applied: bool = world
        .apply_live_delta_json(
            r#"{"kind":"node_transform","node_name":"ParentPivot","translation":[1.0,2.0,3.0],"rotation":[0.0,0.0,0.0,1.0],"scale":[1.0,1.0,1.0],"blender_z_up":true}"#,
        )
        .expect("apply node_transform json delta");
    assert!(delta_applied);
    assert_eq!(world.get_camera(), saved_cam);
    let zup_pos: Vec3 = world.get_objects()[0].get_transform().get_position();
    assert!(
        (zup_pos.get_x() - 1.0).abs() < 1.0e-4
            && (zup_pos.get_y() - 4.0).abs() < 1.0e-4
            && (zup_pos.get_z() - (-2.0)).abs() < 1.0e-4,
        "Blender Z-up delta + child offset expected (1, 4, -2), got {:?}",
        zup_pos
    );
    let mat_applied: bool = world
        .apply_live_delta_json(
            r#"{"kind":"material_params","material_name":"ClearcoatBanner","metallic_factor":0.95,"roughness_factor":0.12,"clearcoat_factor":0.9}"#,
        )
        .expect("apply material_params json delta");
    assert!(mat_applied);
    assert!((world.get_principled_materials()[0].get_metallic_factor() - 0.95).abs() < 1.0e-5);
    assert!((world.get_principled_materials()[0].get_roughness_factor() - 0.12).abs() < 1.0e-5);
    let col_hide: bool = world
        .apply_live_delta_json(
            r#"{"kind":"collection_visibility","collection_name":"Hero","visible":false}"#,
        )
        .expect("hide Hero collection");
    assert!(col_hide);
    assert!(!world.is_object_visible(0));
    let _: bool = world.set_collection_visible("Hero", true);
    assert!(world.is_object_visible(0));
    assert!(world.set_active_scene_camera(Some(1)));
    assert_eq!(world.active_scene_camera_index(), Some(1));
    let ortho_vp: Mat4 = world.active_view_projection(16.0 / 9.0);
    let ortho_elems: [f32; 16] = ortho_vp.get_elements();
    assert!((ortho_elems[15] - 1.0).abs() < 1.0e-4);
    assert!(ortho_elems[11].abs() < 1.0e-4);
}

#[test]
fn test_principled_bsdf_calibration_sphere_smooth_shading_csm_and_features() {
    let mut world: World3D = World3D::default();
    let sun: DirectionalLight3D = DirectionalLight3D {
        direction: Vec3::new(0.55, 0.65, 0.52).normalize(),
        color: Vec3::new(2.8, 2.7, 2.5),
        sky_zenith: Vec3::new(0.25, 0.42, 0.78),
        sky_horizon: Vec3::new(0.55, 0.62, 0.75),
        time_of_day: 13.0,
    };
    world.set_sun(sun);
    world.set_environment_ibl(Some(EnvironmentIbl3D::from_procedural_sky(&sun, 32, 32)));
    world.set_use_agx_tonemap(true);
    let mut cam: Camera3D = Camera3D::default();
    cam.set_position(Vec3::new(0.0, 0.0, 3.6));
    cam.set_yaw(-FRAC_PI_2);
    cam.set_pitch(0.0);
    cam.set_fov_deg(45.0);
    world.set_camera(cam);
    let sphere_mesh_id: usize =
        world.register_mesh(MeshLodChain::from_mesh(build_uv_sphere_mesh(10, 14, 1.0)));
    let mut matte_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    matte_mat.set_base_color_factor([0.75, 0.75, 0.75, 1.0]);
    matte_mat.set_metallic_factor(0.0);
    matte_mat.set_roughness_factor(0.85);
    world.get_mut_principled_materials().push(matte_mat);
    let sphere_obj: usize = world.spawn_object(
        "CalibrationSphere",
        sphere_mesh_id,
        Transform3D::new(Vec3::zero(), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    world.get_mut_objects()[sphere_obj].set_principled_material_id(Some(0));
    let mut quality: RenderQualityConfig = RenderQualityConfig::default();
    quality.set_ray_tracing(RayTracingMode::Off);
    quality.set_anti_aliasing(AntiAliasingMode::Off);
    quality.set_virtual_shadow_maps(false);
    let mut renderer: Renderer3D = Renderer3D::default();
    let img_matte: ImageBuffer = renderer.render_world(&mut world, 160, 160, &quality);
    assert_eq!(img_matte.get_width(), 160);
    assert_eq!(img_matte.get_height(), 160);
    let mut distinct_lumas: HashSet<u8> = HashSet::new();
    for px in 52..108_u32 {
        let lum: u8 = pixel_luminance(&img_matte, px, 80)
            .round()
            .clamp(0.0, 255.0) as u8;
        let _: bool = distinct_lumas.insert(lum);
    }
    assert!(
        distinct_lumas.len() >= 18,
        "Smooth barycentric normal shading must yield continuous luminance gradient, got only {} distinct steps",
        distinct_lumas.len()
    );
    let left_lum: f32 = pixel_luminance(&img_matte, 44, 80);
    let right_lum: f32 = pixel_luminance(&img_matte, 108, 80);
    assert!(
        right_lum > left_lum + 20.0,
        "Sun on +X must illuminate right side brighter than left: right={}, left={}",
        right_lum,
        left_lum
    );
    world.get_mut_principled_materials()[0].set_base_color_factor([0.08, 0.08, 0.08, 1.0]);
    world.get_mut_principled_materials()[0].set_roughness_factor(0.92);
    let img_dark_base: ImageBuffer = renderer.render_world(&mut world, 128, 128, &quality);
    world.get_mut_principled_materials()[0].set_clearcoat_factor(1.0);
    world.get_mut_principled_materials()[0].set_clearcoat_roughness_factor(0.06);
    let img_clearcoat: ImageBuffer = renderer.render_world(&mut world, 128, 128, &quality);
    let mut max_dark: f32 = 0.0;
    let mut max_coat: f32 = 0.0;
    for py in 38..90_u32 {
        for px in 38..90_u32 {
            let dx: i32 = (px as i32) - 64;
            let dy: i32 = (py as i32) - 64;
            if dx * dx + dy * dy <= 24 * 24 {
                max_dark = max_dark.max(pixel_luminance(&img_dark_base, px, py));
                max_coat = max_coat.max(pixel_luminance(&img_clearcoat, px, py));
            }
        }
    }
    assert!(
        max_coat > max_dark + 8.0,
        "Clearcoat must boost peak specular luminance: coat={}, base={}",
        max_coat,
        max_dark
    );
    world.get_mut_principled_materials()[0].set_clearcoat_factor(0.0);
    world.get_mut_principled_materials()[0].set_sheen_color_factor([1.0, 0.95, 0.85]);
    world.get_mut_principled_materials()[0].set_sheen_roughness_factor(0.45);
    let img_sheen: ImageBuffer = renderer.render_world(&mut world, 128, 128, &quality);
    let rim_dark: f32 = pixel_luminance(&img_dark_base, 36, 64);
    let rim_sheen: f32 = pixel_luminance(&img_sheen, 36, 64);
    assert!(
        rim_sheen > rim_dark + 4.0,
        "Charlie sheen must brighten grazing rim: sheen={}, base={}",
        rim_sheen,
        rim_dark
    );
    world.get_mut_principled_materials()[0].set_sheen_color_factor([0.0, 0.0, 0.0]);
    world.get_mut_principled_materials()[0].set_base_color_factor([0.7, 0.7, 0.7, 1.0]);
    world.get_mut_principled_materials()[0].set_roughness_factor(0.4);
    let mut tilted_normal_rgba: Vec<u8> = Vec::with_capacity(4 * 4 * 4);
    for _ in 0..16usize {
        tilted_normal_rgba.extend_from_slice(&[235, 128, 180, 255]);
    }
    let normal_tex: Texture2D3D = Texture2D3D::from_rgba8(
        "tilted_normal",
        4,
        4,
        tilted_normal_rgba,
        TextureColorSpace::Linear,
        true,
    )
    .expect("create normal map texture");
    world.get_mut_textures().push(normal_tex);
    let img_no_nmap: ImageBuffer = renderer.render_world(&mut world, 128, 128, &quality);
    world.get_mut_principled_materials()[0]
        .set_normal_texture(Some(TextureSlot3D::from_index(0, 0)));
    world.get_mut_principled_materials()[0].set_normal_scale(1.0);
    let img_with_nmap: ImageBuffer = renderer.render_world(&mut world, 128, 128, &quality);
    let nmap_diff: f32 =
        (pixel_luminance(&img_with_nmap, 64, 64) - pixel_luminance(&img_no_nmap, 64, 64)).abs();
    assert!(
        nmap_diff > 5.0,
        "Tangent-space normal map must shift surface lighting, delta={}",
        nmap_diff
    );
    world.get_mut_principled_materials()[0].set_normal_texture(None);
    world.get_mut_principled_materials()[0].set_base_color_factor([0.1, 0.1, 0.1, 1.0]);
    world.get_mut_principled_materials()[0].set_roughness_factor(0.08);
    let img_opaque_glass: ImageBuffer = renderer.render_world(&mut world, 128, 128, &quality);
    world.get_mut_principled_materials()[0].set_base_color_factor([0.95, 0.98, 1.0, 1.0]);
    world.get_mut_principled_materials()[0].set_transmission_factor(0.95);
    world.get_mut_principled_materials()[0].set_thickness_factor(1.2);
    world.get_mut_principled_materials()[0].set_attenuation_distance(1.5);
    world.get_mut_principled_materials()[0].set_attenuation_color([0.2, 0.85, 0.95]);
    let img_transmissive: ImageBuffer = renderer.render_world(&mut world, 128, 128, &quality);
    let trans_lum: f32 = pixel_luminance(&img_transmissive, 64, 64);
    let opaque_lum: f32 = pixel_luminance(&img_opaque_glass, 64, 64);
    assert!(
        trans_lum > opaque_lum + 15.0,
        "Beer-Lambert transmission must refract bright environment radiance: trans={}, opaque={}",
        trans_lum,
        opaque_lum
    );
    let mut area_world: World3D = World3D::default();
    area_world.set_sun(DirectionalLight3D {
        direction: Vec3::new(0.0, 1.0, 0.0),
        color: Vec3::zero(),
        sky_zenith: Vec3::zero(),
        sky_horizon: Vec3::zero(),
        time_of_day: 0.0,
    });
    area_world.set_camera(cam);
    let area_sphere_mesh: usize =
        area_world.register_mesh(MeshLodChain::from_mesh(build_uv_sphere_mesh(8, 12, 1.0)));
    let mut white_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    white_mat.set_base_color_factor([0.9, 0.9, 0.9, 1.0]);
    white_mat.set_roughness_factor(0.5);
    area_world.get_mut_principled_materials().push(white_mat);
    let area_obj: usize = area_world.spawn_object(
        "AreaLitSphere",
        area_sphere_mesh,
        Transform3D::new(Vec3::zero(), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    area_world.get_mut_objects()[area_obj].set_principled_material_id(Some(0));
    area_world.get_mut_area_lights().push(AreaLight3D::new_rect(
        Vec3::new(0.0, 0.5, 3.0),
        Vec3::new(0.0, -0.1, -1.0).normalize(),
        Vec3::new(1.0, 0.95, 0.9),
        18.0,
        (2.0, 2.0),
        20.0,
    ));
    area_world.get_mut_area_lights().push(AreaLight3D::new_disk(
        Vec3::new(1.5, 1.0, 2.5),
        Vec3::new(-0.4, -0.2, -1.0).normalize(),
        Vec3::new(0.7, 0.85, 1.0),
        12.0,
        1.2,
        20.0,
    ));
    let img_area: ImageBuffer = renderer.render_world(&mut area_world, 128, 128, &quality);
    assert!(
        pixel_luminance(&img_area, 64, 64) > 35.0,
        "Rect+Disk AreaLight3D must illuminate scene without sun/IBL, got lum={}",
        pixel_luminance(&img_area, 64, 64)
    );
    let mut shadow_world: World3D = World3D::default();
    let shadow_sun: DirectionalLight3D = DirectionalLight3D {
        direction: Vec3::new(0.0, 1.0, 0.0),
        color: Vec3::new(3.2, 3.2, 3.2),
        sky_zenith: Vec3::new(0.05, 0.05, 0.08),
        sky_horizon: Vec3::new(0.05, 0.05, 0.08),
        time_of_day: 12.0,
    };
    shadow_world.set_sun(shadow_sun);
    let mut shadow_cam: Camera3D = Camera3D::default();
    shadow_cam.set_position(Vec3::new(0.0, 6.0, 10.0));
    shadow_cam.set_yaw(-FRAC_PI_2);
    shadow_cam.set_pitch(-0.52);
    shadow_cam.set_fov_deg(50.0);
    shadow_world.set_camera(shadow_cam);
    let ground_mesh: usize = shadow_world.register_mesh(MeshLodChain::from_mesh(
        Mesh3D::ground_plane("ReceiverGround", 20.0, 20.0, 4, PbrMaterial::default()),
    ));
    let caster_mesh: usize = shadow_world.register_mesh(MeshLodChain::from_mesh(Mesh3D::box_mesh(
        "ShadowCaster",
        3.0,
        1.0,
        3.0,
        false,
        PbrMaterial::default(),
    )));
    let mut recv_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    recv_mat.set_base_color_factor([0.85, 0.85, 0.85, 1.0]);
    recv_mat.set_roughness_factor(0.9);
    shadow_world.get_mut_principled_materials().push(recv_mat);
    let ground_obj: usize = shadow_world.spawn_object(
        "GroundReceiver",
        ground_mesh,
        Transform3D::new(Vec3::zero(), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    shadow_world.get_mut_objects()[ground_obj].set_principled_material_id(Some(0));
    let caster_obj: usize = shadow_world.spawn_object(
        "FloatingBlocker",
        caster_mesh,
        Transform3D::new(Vec3::new(0.0, 2.5, 0.0), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        true,
    );
    shadow_world.get_mut_objects()[caster_obj].set_principled_material_id(Some(0));
    let mut vsm: VirtualShadowMap = VirtualShadowMap::default();
    vsm.update_from_world(&shadow_world);
    let vis_shadowed: f32 = vsm.sample_visibility(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    );
    let vis_sunlit: f32 = vsm.sample_visibility(
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    );
    assert!(
        vis_shadowed < 0.45 && vis_sunlit > 0.85,
        "4-cascade CSM must occlude under blocker ({}) and stay sunlit outside ({})",
        vis_shadowed,
        vis_sunlit
    );
    let mut csm_quality: RenderQualityConfig = quality;
    csm_quality.set_virtual_shadow_maps(true);
    let img_csm: ImageBuffer = renderer.render_world(&mut shadow_world, 160, 120, &csm_quality);
    let shadowed_px_lum: f32 = pixel_luminance(&img_csm, 80, 62);
    let sunlit_px_lum: f32 = pixel_luminance(&img_csm, 138, 62);
    assert!(
        sunlit_px_lum > shadowed_px_lum + 15.0,
        "Rendered CSM shadow on ground must darken occluded region: lit={}, shadowed={}",
        sunlit_px_lum,
        shadowed_px_lum
    );
}

#[test]
fn test_lossless_native_hidpi_resolution_and_max_quality_defaults() {
    assert_eq!(QualityPreset::default(), QualityPreset::Ultra);
    assert_eq!(UpscalerMode::default(), UpscalerMode::Native);
    let default_cfg: RenderQualityConfig = RenderQualityConfig::default();
    assert_eq!(default_cfg.get_preset(), QualityPreset::Ultra);
    assert!((default_cfg.get_resolution_scale() - 1.0).abs() < 1.0e-6);
    assert!(!default_cfg.get_dynamic_resolution());
    assert_eq!(default_cfg.get_upscaler(), UpscalerMode::Native);
    let mut world: World3D = World3D::default();
    let tri_mesh: Mesh3D = Mesh3D::from_parts(
        "SingleTri".to_string(),
        vec![
            Vertex3D::new(Vec3::new(-0.5, -0.5, -2.0), Vec3::new(0.0, 0.0, 1.0)),
            Vertex3D::new(Vec3::new(0.5, -0.5, -2.0), Vec3::new(0.0, 0.0, 1.0)),
            Vertex3D::new(Vec3::new(0.0, 0.5, -2.0), Vec3::new(0.0, 0.0, 1.0)),
        ],
        vec![[0, 1, 2]],
        PbrMaterial::default(),
    );
    let mesh_id: usize = world.register_mesh(MeshLodChain::from_mesh(tri_mesh));
    let _: usize = world.spawn_object(
        "Tri",
        mesh_id,
        Transform3D::new(Vec3::zero(), 0.0, Vec3::splat(1.0)),
        PbrMaterial::default(),
        false,
    );
    let mut fast_native_cfg: RenderQualityConfig = default_cfg;
    fast_native_cfg.set_ray_tracing(RayTracingMode::Off);
    fast_native_cfg.set_anti_aliasing(AntiAliasingMode::Off);
    fast_native_cfg.set_virtual_shadow_maps(false);
    let mut renderer: Renderer3D = Renderer3D::default();
    let img_720p: ImageBuffer = renderer.render_world(&mut world, 1280, 720, &fast_native_cfg);
    assert_eq!(img_720p.get_width(), 1280);
    assert_eq!(img_720p.get_height(), 720);
    let img_above_4k: ImageBuffer = renderer.render_world(&mut world, 4096, 2304, &fast_native_cfg);
    assert_eq!(img_above_4k.get_width(), 4096);
    assert_eq!(img_above_4k.get_height(), 2304);
    assert_eq!(img_above_4k.get_pixels().len(), 4096 * 2304 * 4);
}

#[test]
fn test_all_four_principled_shaders_compute_kernels_and_frame_packet_rdg() {
    for lang in [
        GpuShaderLanguage3D::Wgsl,
        GpuShaderLanguage3D::Msl,
        GpuShaderLanguage3D::GlslEs3,
        GpuShaderLanguage3D::Hlsl,
    ] {
        let vertex_src: &'static str = lang.primary_pbr_shader_source();
        let frag_src: &'static str = lang.fragment_pbr_shader_source();
        assert!(
            frag_src.contains("agx_tonemap"),
            "{:?} missing agx_tonemap",
            lang
        );
        assert!(
            frag_src.contains("aces_filmic"),
            "{:?} missing aces_filmic",
            lang
        );
        assert!(
            frag_src.contains("distribution_charlie"),
            "{:?} missing distribution_charlie",
            lang
        );
        assert!(
            frag_src.contains("sample_csm_vogel_16"),
            "{:?} missing 4-cascade sample_csm_vogel_16",
            lang
        );
        assert!(
            frag_src.contains("eval_sh9_diffuse"),
            "{:?} missing SH9 IBL eval_sh9_diffuse",
            lang
        );
        assert!(
            vertex_src.contains("cofactor_normal_matrix"),
            "{:?} missing cofactor_normal_matrix",
            lang
        );
        let compute_src: &'static str = lang.compute_morph_skin_cull_shader_source();
        assert!(
            compute_src.contains("cs_morph_skin")
                || compute_src.contains("euv_3d_compute_morph_skin")
                || compute_src.contains("local_size_x"),
            "{:?} compute shader missing morph+skin kernel",
            lang
        );
        assert!(
            compute_src.contains("cs_frustum_meshlet_cull")
                || compute_src.contains("euv_3d_compute_cull")
                || compute_src.contains("cone_axis_cutoff"),
            "{:?} compute shader missing meshlet frustum+cone cull kernel",
            lang
        );
    }
    let glb_bytes: Vec<u8> = build_runtime_roundtrip_glb();
    let mut world: World3D = World3D::default();
    let _: Vec<usize> = world
        .load_glb_bytes(glb_bytes.as_slice())
        .expect("load glb for frame packet test");
    let sun_env: DirectionalLight3D = world.get_sun();
    world.set_environment_ibl(Some(EnvironmentIbl3D::from_procedural_sky(
        &sun_env, 16, 16,
    )));
    let mut vsm: VirtualShadowMap = VirtualShadowMap::default();
    vsm.update_from_world(&world);
    let cfg: RenderQualityConfig = RenderQualityConfig::default();
    let mut packet: GpuFramePacket3D = GpuFramePacket3D::default();
    let mut scratch: GpuFramePacketScratch3D = GpuFramePacketScratch3D::default();
    packet.build_from_world_into(&world, 1280, 720, &cfg, Mat4::identity(), &mut scratch);
    packet.apply_csm_matrices(&vsm);
    assert!(!packet.get_instances().is_empty());
    assert!(!packet.get_batches().is_empty());
    assert_eq!(packet.get_materials().len(), 1);
    assert_eq!(packet.get_bone_matrices().len(), 2);
    assert!(packet.get_active_pass_count() >= 6);
    let inst_cap: usize = packet.get_instances().capacity();
    let mat_cap: usize = packet.get_materials().capacity();
    let bone_cap: usize = packet.get_bone_matrices().capacity();
    packet.build_from_world_into(&world, 1280, 720, &cfg, Mat4::identity(), &mut scratch);
    assert_eq!(packet.get_instances().capacity(), inst_cap);
    assert_eq!(packet.get_materials().capacity(), mat_cap);
    assert_eq!(packet.get_bone_matrices().capacity(), bone_cap);
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut fast_cfg: RenderQualityConfig = cfg;
    fast_cfg.set_ray_tracing(RayTracingMode::Off);
    fast_cfg.set_anti_aliasing(AntiAliasingMode::Off);
    let _: ImageBuffer = renderer.render_world(&mut world, 160, 120, &fast_cfg);
    assert!(renderer.get_last_executed_rdg_passes() >= 6);
}
