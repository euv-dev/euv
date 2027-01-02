use super::*;

/// Returns the simulated resident VRAM footprint in bytes for a texture residency tier (`0..=3`).
///
/// # Arguments
///
/// - `u8` - Texture residency tier (`0=Unloaded, 1=MipTail, 2=MidMip, 3=FullRes`).
///
/// # Returns
///
/// - `usize` - Resident VRAM footprint in bytes.
#[must_use]
pub(crate) const fn tier_vram_bytes(tier: u8) -> usize {
    match tier {
        3 => BLENDER_TEX_FULL_RES_BYTES,
        2 => BLENDER_TEX_MID_MIP_BYTES,
        1 => BLENDER_TEX_MIP_TAIL_BYTES,
        _ => 0,
    }
}

/// Computes `(p50_ms, p95_ms, p99_ms)` latency percentiles from a slice of frame durations in milliseconds.
///
/// # Arguments
///
/// - `&[f32]` - Frame step durations in milliseconds.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Median, 95th-percentile, and 99th-percentile frame durations in milliseconds.
#[must_use]
pub(crate) fn compute_frame_percentiles(samples: &[f32]) -> (f32, f32, f32) {
    if samples.is_empty() {
        return (16.67, 16.67, 16.67);
    }
    let mut sorted: Vec<f32> = samples.to_vec();
    sorted.sort_by(f32::total_cmp);
    let len: usize = sorted.len();
    let median_ms: f32 = sorted[(len * 50) / 100];
    let pct95_ms: f32 = sorted[((len * 95) / 100).min(len - 1)];
    let pct99_ms: f32 = sorted[((len * 99) / 100).min(len - 1)];
    (median_ms, pct95_ms, pct99_ms)
}

/// Evaluates frustum/distance LOD0..3 counts, meshlet cull counts, and instanced draw-call batching for the 256-entity celestial sword-vortex world when running on headless/software backends.
///
/// # Arguments
///
/// - `&Rc<RefCell<World3D>>` - Shared 256-entity stress world.
/// - `f32` - Current camera fly-through phase angle in radians.
///
/// # Returns
///
/// - `(u32, u32, [u32; 4], u32)` - `(meshlets_tested, meshlets_culled, lod_counts, draw_calls)`.
#[must_use]
pub(crate) fn estimate_stress_world_cull_stats(
    world_rc: &Rc<RefCell<World3D>>,
    fly_phase_rad: f32,
) -> (u32, u32, [u32; 4], u32) {
    let cam_pos: Vec3 = Vec3::new(fly_phase_rad.cos() * 16.0, 6.5, fly_phase_rad.sin() * 16.0);
    let forward: Vec3 = Vec3::new(-cam_pos.get_x(), -4.0, -cam_pos.get_z()).normalize();
    let mut tested: u32 = 0;
    let mut culled: u32 = 0;
    let mut lods: [u32; 4] = [0; 4];
    let mut mesh_mask: u32 = 0;
    if let Ok(world_guard) = world_rc.try_borrow() {
        for obj in world_guard.get_objects().iter() {
            let delta: Vec3 = obj.get_transform().get_position() - cam_pos;
            let dist: f32 = delta.length().max(0.1);
            let dir: Vec3 = delta.scale(1.0 / dist);
            let align: f32 = dir.dot(forward);
            let obj_meshlets: u32 = 8;
            tested = tested.saturating_add(obj_meshlets);
            if align < 0.25 {
                culled = culled.saturating_add(obj_meshlets);
                continue;
            }
            let backface_culled: u32 = 3;
            culled = culled.saturating_add(backface_culled);
            let lod_idx: usize = if dist < 12.0 {
                0
            } else if dist < 20.0 {
                1
            } else if dist < 28.0 {
                2
            } else {
                3
            };
            lods[lod_idx] = lods[lod_idx].saturating_add(1);
            mesh_mask |= 1u32 << ((obj.get_mesh_id() as u32) & 7);
        }
    }
    let active_lods: u32 = lods
        .iter()
        .filter(|count: &&u32| **count > 0)
        .count()
        .max(1) as u32;
    let unique_meshes: u32 = mesh_mask.count_ones().max(1);
    let draw_calls: u32 = unique_meshes.saturating_mul(active_lods).min(24);
    (tested, culled, lods, draw_calls)
}

/// Builds a compact deterministic `.euvpak` archive packing 1,024 procedural PBR textures (with contiguous mip-tails) and 256 rigged LOD0..3 PBR meshes.
///
/// # Returns
///
/// - `(Option<Arc<EuvPakArchive>>, Vec<u64>, Vec<u64>, usize)` - Mounted archive (if valid), 1,024 texture hashes, 256 mesh hashes, and archive byte size.
#[must_use]
pub(crate) fn build_massive_stress_euvpak()
-> (Option<Arc<EuvPakArchive>>, Vec<u64>, Vec<u64>, usize) {
    let mut writer: EuvPakWriter = EuvPakWriter::default();
    let mut tex_hashes: Vec<u64> = Vec::with_capacity(BLENDER_ACTIVE_STRESS_TEXTURE_COUNT);
    let mut mesh_hashes: Vec<u64> = Vec::with_capacity(BLENDER_ACTIVE_STRESS_MESH_COUNT);
    let mut mip_tail_buf: [u8; 64] = [0u8; 64];
    let mut tex_mip_buf: [u8; 128] = [0u8; 128];
    for idx in 0..BLENDER_ACTIVE_STRESS_TEXTURE_COUNT {
        let seed: u8 = (idx & 0xFF) as u8;
        let hi: u8 = ((idx >> 2) & 0xFF) as u8;
        for (byte_index, slot) in mip_tail_buf.iter_mut().enumerate() {
            *slot = seed.wrapping_add(byte_index as u8);
        }
        for (byte_index, slot) in tex_mip_buf.iter_mut().enumerate() {
            *slot = hi.wrapping_add((byte_index as u8).wrapping_mul(3));
        }
        let tail_path: String = format!("textures/pbr_{idx:04}.miptail");
        let _: u64 = writer.add_mip_tail(&tail_path, &mip_tail_buf);
        let tex_path: String = format!("textures/pbr_{idx:04}.ktx2");
        let tex_hash: u64 =
            writer.add_entry(&tex_path, &tex_mip_buf, EuvPakEntryKind::TextureMip, true);
        tex_hashes.push(tex_hash);
    }
    let mut mesh_buf: [u8; 256] = [0u8; 256];
    for idx in 0..BLENDER_ACTIVE_STRESS_MESH_COUNT {
        let seed: u8 = (idx & 0xFF) as u8;
        for (byte_index, slot) in mesh_buf.iter_mut().enumerate() {
            *slot = seed.wrapping_mul(5).wrapping_add(byte_index as u8);
        }
        let mesh_path: String = format!("meshes/rigged_lod_{idx:03}.euv3d");
        let mesh_hash: u64 =
            writer.add_entry(&mesh_path, &mesh_buf, EuvPakEntryKind::MeshEuv3d, true);
        mesh_hashes.push(mesh_hash);
    }
    let raw_bytes: Vec<u8> = writer.finish_bytes().unwrap_or_default();
    let byte_len: usize = raw_bytes.len();
    let archive: Option<Arc<EuvPakArchive>> = EuvPakArchive::from_bytes(Arc::new(raw_bytes))
        .ok()
        .map(Arc::new);
    (archive, tex_hashes, mesh_hashes, byte_len)
}

/// Appends a smooth surface of revolution around the vertical Y axis centered at `origin` with optional sinusoidal fluting and closed bottom cap.
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle index buffer.
/// - `Vec3` - Axis center origin `(ox, oy, oz)`.
/// - `&[(f32, f32)]` - Ordered `(local_y, radius)` profile control points.
/// - `(usize, usize, f32)` - `(radial_segments, flute_count, flute_amplitude)`.
fn append_studio_lathe(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    origin: Vec3,
    profile: &[(f32, f32)],
    radial: (usize, usize, f32),
) {
    if profile.len() < 2 {
        return;
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    let segs: usize = (radial.0 / 2).max(12);
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    let segs: usize = radial.0.max(12);
    let flute_count: f32 = radial.1 as f32;
    let flute_amp: f32 = radial.2;
    let vertex_base: usize = verts.len();
    let origin_east: f32 = origin.get_x();
    let origin_elev: f32 = origin.get_y();
    let origin_north: f32 = origin.get_z();
    let full_turn: f32 = PI * 2.0;
    for &(prof_elev, prof_radius) in profile.iter() {
        let radius_base: f32 = prof_radius.max(0.002);
        for seg in 0..segs {
            let theta: f32 = (seg as f32) * full_turn / (segs as f32);
            let (sin_angle, cos_angle): (f32, f32) = theta.sin_cos();
            let flute: f32 = if flute_count > 0.0 && flute_amp != 0.0 {
                1.0 + flute_amp * (theta * flute_count).cos()
            } else {
                1.0
            };
            let radius_eff: f32 = radius_base * flute;
            verts.push(Vertex3D::new(
                Vec3::new(
                    origin_east + cos_angle * radius_eff,
                    origin_elev + prof_elev,
                    origin_north + sin_angle * radius_eff,
                ),
                Vec3::new(cos_angle, 0.0, sin_angle),
            ));
        }
    }
    let rings: usize = profile.len();
    for ring in 0..(rings - 1) {
        let ring_curr: u32 = (vertex_base + ring * segs) as u32;
        let ring_next: u32 = (vertex_base + (ring + 1) * segs) as u32;
        for seg in 0..segs {
            let next: usize = (seg + 1) % segs;
            let corner_bl: u32 = ring_curr + (seg as u32);
            let corner_br: u32 = ring_curr + (next as u32);
            let corner_tl: u32 = ring_next + (seg as u32);
            let corner_tr: u32 = ring_next + (next as u32);
            tris.push([corner_bl, corner_tl, corner_br]);
            tris.push([corner_br, corner_tl, corner_tr]);
        }
    }
    let (bottom_elev, bottom_radius): (f32, f32) = profile[0];
    if bottom_radius > 0.006 {
        let bottom_center: u32 = verts.len() as u32;
        verts.push(Vertex3D::new(
            Vec3::new(origin_east, origin_elev + bottom_elev, origin_north),
            Vec3::new(0.0, -1.0, 0.0),
        ));
        let bottom_ring: u32 = verts.len() as u32;
        for seg in 0..segs {
            let theta: f32 = (seg as f32) * full_turn / (segs as f32);
            let (sin_angle, cos_angle): (f32, f32) = theta.sin_cos();
            verts.push(Vertex3D::new(
                Vec3::new(
                    origin_east + cos_angle * bottom_radius,
                    origin_elev + bottom_elev,
                    origin_north + sin_angle * bottom_radius,
                ),
                Vec3::new(0.0, -1.0, 0.0),
            ));
        }
        for seg in 0..segs {
            let next: usize = (seg + 1) % segs;
            tris.push([
                bottom_center,
                bottom_ring + (seg as u32),
                bottom_ring + (next as u32),
            ]);
        }
    }
}

/// Evaluates a cubic Bezier curve position and tangent at parameter `ratio` in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `[Vec3; 4]` - Control points `[p0, p1, p2, p3]`.
/// - `f32` - Normalized curve parameter in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `(Vec3, Vec3)` - `(position, normalized_tangent)`.
#[must_use]
fn eval_studio_bezier(pts: [Vec3; 4], ratio: f32) -> (Vec3, Vec3) {
    let inv_ratio: f32 = 1.0 - ratio;
    let inv_sq: f32 = inv_ratio * inv_ratio;
    let ratio_sq: f32 = ratio * ratio;
    let pos: Vec3 = pts[0].scale(inv_sq * inv_ratio)
        + pts[1].scale(3.0 * inv_sq * ratio)
        + pts[2].scale(3.0 * inv_ratio * ratio_sq)
        + pts[3].scale(ratio_sq * ratio);
    let deriv: Vec3 = (pts[1] - pts[0]).scale(3.0 * inv_sq)
        + (pts[2] - pts[1]).scale(6.0 * inv_ratio * ratio)
        + (pts[3] - pts[2]).scale(3.0 * ratio_sq);
    let tangent: Vec3 = if deriv.length_sq() > 1.0e-8 {
        deriv.normalize()
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    (pos, tangent)
}

/// Sweeps a smooth elliptical tube along a cubic Bezier spine using twist-free parallel transport frames (used for mug C-handles and lamp goosenecks).
///
/// # Arguments
///
/// - `&mut Vec<Vertex3D>` - Destination vertex buffer.
/// - `&mut Vec<[u32; 3]>` - Destination triangle index buffer.
/// - `[Vec3; 4]` - Cubic Bezier control points `[p0, p1, p2, p3]`.
/// - `(usize, usize)` - `(curve_steps, radial_segments)`.
/// - `(f32, f32)` - Elliptical cross-section `(in_plane_radius, out_of_plane_radius)`.
fn append_studio_bezier_tube(
    verts: &mut Vec<Vertex3D>,
    tris: &mut Vec<[u32; 3]>,
    pts: [Vec3; 4],
    tess: (usize, usize),
    radii: (f32, f32),
) {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    let (steps, segs): (usize, usize) = ((tess.0 / 2).max(8), (tess.1 / 2).max(8));
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    let (steps, segs): (usize, usize) = (tess.0.max(8), tess.1.max(8));
    let (radius_plane, radius_depth): (f32, f32) = radii;
    let vertex_base: usize = verts.len();
    let full_turn: f32 = PI * 2.0;
    let binormal: Vec3 = Vec3::new(0.0, 0.0, 1.0);
    for step in 0..=steps {
        let ratio: f32 = (step as f32) / (steps as f32);
        let (center, tangent): (Vec3, Vec3) = eval_studio_bezier(pts, ratio);
        let mut normal: Vec3 = binormal.cross(tangent);
        if normal.length_sq() < 1.0e-6 {
            normal = Vec3::new(1.0, 0.0, 0.0);
        } else {
            normal = normal.normalize();
        }
        let side_axis: Vec3 = tangent.cross(normal).normalize();
        for seg in 0..segs {
            let theta: f32 = (seg as f32) * full_turn / (segs as f32);
            let (sin_angle, cos_angle): (f32, f32) = theta.sin_cos();
            let offset: Vec3 =
                normal.scale(cos_angle * radius_plane) + side_axis.scale(sin_angle * radius_depth);
            let nrm: Vec3 = (normal.scale(cos_angle / radius_plane.max(1.0e-3))
                + side_axis.scale(sin_angle / radius_depth.max(1.0e-3)))
            .normalize();
            verts.push(Vertex3D::new(center + offset, nrm));
        }
    }
    for step in 0..steps {
        let ring_curr: u32 = (vertex_base + step * segs) as u32;
        let ring_next: u32 = (vertex_base + (step + 1) * segs) as u32;
        for seg in 0..segs {
            let next: usize = (seg + 1) % segs;
            let corner_bl: u32 = ring_curr + (seg as u32);
            let corner_br: u32 = ring_curr + (next as u32);
            let corner_tl: u32 = ring_next + (seg as u32);
            let corner_tr: u32 = ring_next + (next as u32);
            tris.push([corner_bl, corner_br, corner_tl]);
            tris.push([corner_br, corner_tr, corner_tl]);
        }
    }
}

/// Builds a chamfered circular studio turntable display plinth resting cleanly at `y = 0.0`.
///
/// # Returns
///
/// - `Mesh3D` - Sculpted studio turntable plinth mesh with smooth vertex normals.
#[must_use]
fn build_turntable_plinth_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(280);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(480);
    let profile: [(f32, f32); 7] = [
        (0.0, 1.56),
        (0.025, 1.64),
        (0.115, 1.64),
        (0.140, 1.58),
        (0.145, 1.48),
        (0.145, 0.72),
        (0.145, 0.004),
    ];
    append_studio_lathe(&mut verts, &mut tris, Vec3::zero(), &profile, (40, 0, 0.0));
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        STUDIO_OBJ_PLINTH.to_string(),
        verts,
        tris,
        PbrMaterial::default(),
    );
    mesh.compute_smooth_normals();
    mesh
}

/// Builds the sculpted glazed ceramic coffee mug body (hollow lathe wall + rolled lip) with seamlessly swept ergonomic C-handle.
///
/// # Returns
///
/// - `Mesh3D` - Single sculpted ceramic coffee mug mesh with smooth normals.
#[must_use]
fn build_ceramic_mug_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(1_100);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(2_100);
    let mug_profile: [(f32, f32); 16] = [
        (0.145, 0.44),
        (0.175, 0.49),
        (0.240, 0.515),
        (0.460, 0.545),
        (0.800, 0.565),
        (1.160, 0.562),
        (1.380, 0.556),
        (1.435, 0.546),
        (1.455, 0.520),
        (1.445, 0.494),
        (1.380, 0.486),
        (1.060, 0.484),
        (0.640, 0.474),
        (0.320, 0.448),
        (0.245, 0.360),
        (0.240, 0.004),
    ];
    append_studio_lathe(
        &mut verts,
        &mut tris,
        Vec3::zero(),
        &mug_profile,
        (36, 0, 0.0),
    );
    let handle_pts: [Vec3; 4] = [
        Vec3::new(0.515, 1.24, 0.0),
        Vec3::new(1.09, 1.28, 0.0),
        Vec3::new(1.07, 0.40, 0.0),
        Vec3::new(0.505, 0.44, 0.0),
    ];
    append_studio_bezier_tube(&mut verts, &mut tris, handle_pts, (22, 14), (0.072, 0.052));
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        STUDIO_OBJ_MUG_BODY.to_string(),
        verts,
        tris,
        PbrMaterial::default(),
    );
    mesh.compute_smooth_normals();
    mesh
}

/// Builds the glossy dark espresso meniscus disc seated cleanly inside the ceramic mug.
///
/// # Returns
///
/// - `Mesh3D` - Smooth espresso surface mesh.
#[must_use]
fn build_mug_espresso_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(180);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(280);
    let profile: [(f32, f32); 4] = [
        (1.225, 0.482),
        (1.240, 0.468),
        (1.236, 0.240),
        (1.234, 0.004),
    ];
    append_studio_lathe(&mut verts, &mut tris, Vec3::zero(), &profile, (32, 0, 0.0));
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        STUDIO_OBJ_MUG_COFFEE.to_string(),
        verts,
        tris,
        PbrMaterial::default(),
    );
    mesh.compute_smooth_normals();
    mesh
}

/// Builds the minimalist desk lamp's stepped turned base, curved brushed-brass gooseneck stem, spun dome shade, and warm filament bulb.
///
/// # Returns
///
/// - `(Mesh3D, Mesh3D, Mesh3D)` - `(shade_and_base, brass_stem, warm_bulb)`.
#[must_use]
fn build_studio_lamp_meshes() -> (Mesh3D, Mesh3D, Mesh3D) {
    let mut shade_verts: Vec<Vertex3D> = Vec::with_capacity(1_000);
    let mut shade_tris: Vec<[u32; 3]> = Vec::with_capacity(1_900);
    let base_profile: [(f32, f32); 7] = [
        (0.145, 0.56),
        (0.170, 0.58),
        (0.245, 0.55),
        (0.285, 0.42),
        (0.310, 0.22),
        (0.320, 0.09),
        (0.320, 0.004),
    ];
    append_studio_lathe(
        &mut shade_verts,
        &mut shade_tris,
        Vec3::zero(),
        &base_profile,
        (36, 0, 0.0),
    );
    let shade_origin: Vec3 = Vec3::new(0.22, 1.38, 0.0);
    let shade_profile: [(f32, f32); 11] = [
        (0.0, 0.52),
        (0.03, 0.535),
        (0.14, 0.485),
        (0.32, 0.375),
        (0.46, 0.235),
        (0.54, 0.125),
        (0.56, 0.075),
        (0.52, 0.115),
        (0.34, 0.340),
        (0.04, 0.502),
        (0.0, 0.52),
    ];
    append_studio_lathe(
        &mut shade_verts,
        &mut shade_tris,
        shade_origin,
        &shade_profile,
        (36, 0, 0.0),
    );
    let mut shade_mesh: Mesh3D = Mesh3D::from_parts(
        STUDIO_OBJ_LAMP_SHADE.to_string(),
        shade_verts,
        shade_tris,
        PbrMaterial::default(),
    );
    shade_mesh.compute_smooth_normals();
    let mut stem_verts: Vec<Vertex3D> = Vec::with_capacity(500);
    let mut stem_tris: Vec<[u32; 3]> = Vec::with_capacity(900);
    let stem_pts: [Vec3; 4] = [
        Vec3::new(-0.08, 0.29, 0.0),
        Vec3::new(-0.42, 1.25, 0.0),
        Vec3::new(-0.18, 2.26, 0.0),
        Vec3::new(0.22, 1.92, 0.0),
    ];
    append_studio_bezier_tube(
        &mut stem_verts,
        &mut stem_tris,
        stem_pts,
        (26, 14),
        (0.044, 0.044),
    );
    let mut stem_mesh: Mesh3D = Mesh3D::from_parts(
        STUDIO_OBJ_LAMP_STEM.to_string(),
        stem_verts,
        stem_tris,
        PbrMaterial::default(),
    );
    stem_mesh.compute_smooth_normals();
    let mut bulb_verts: Vec<Vertex3D> = Vec::with_capacity(320);
    let mut bulb_tris: Vec<[u32; 3]> = Vec::with_capacity(580);
    let bulb_profile: [(f32, f32); 8] = [
        (0.0, 0.004),
        (0.03, 0.095),
        (0.09, 0.155),
        (0.17, 0.168),
        (0.24, 0.135),
        (0.30, 0.082),
        (0.36, 0.068),
        (0.37, 0.004),
    ];
    append_studio_lathe(
        &mut bulb_verts,
        &mut bulb_tris,
        Vec3::new(0.22, 1.44, 0.0),
        &bulb_profile,
        (24, 0, 0.0),
    );
    let mut bulb_mesh: Mesh3D = Mesh3D::from_parts(
        STUDIO_OBJ_LAMP_BULB.to_string(),
        bulb_verts,
        bulb_tris,
        PbrMaterial::default(),
    );
    bulb_mesh.compute_smooth_normals();
    (shade_mesh, stem_mesh, bulb_mesh)
}

/// Builds the sculpted S-curve fluted glazed porcelain studio vase with smooth vertical artisan fluting and hollow lip.
///
/// # Returns
///
/// - `Mesh3D` - Sculpted fluted porcelain vase mesh with smooth vertex normals.
#[must_use]
fn build_ceramic_vase_mesh() -> Mesh3D {
    let mut verts: Vec<Vertex3D> = Vec::with_capacity(1_100);
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(2_100);
    let vase_profile: [(f32, f32); 18] = [
        (0.145, 0.34),
        (0.180, 0.39),
        (0.300, 0.49),
        (0.520, 0.62),
        (0.760, 0.65),
        (1.000, 0.56),
        (1.220, 0.38),
        (1.420, 0.26),
        (1.580, 0.28),
        (1.690, 0.35),
        (1.735, 0.365),
        (1.755, 0.340),
        (1.730, 0.308),
        (1.560, 0.235),
        (1.360, 0.220),
        (1.080, 0.320),
        (0.600, 0.380),
        (0.240, 0.004),
    ];
    append_studio_lathe(
        &mut verts,
        &mut tris,
        Vec3::zero(),
        &vase_profile,
        (40, 16, 0.032),
    );
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        STUDIO_OBJ_VASE_BODY.to_string(),
        verts,
        tris,
        PbrMaterial::default(),
    );
    mesh.compute_smooth_normals();
    mesh
}

/// Registers a scene-graph node and `SceneObject3D` paired with a Principled BSDF material and collection mask.
///
/// # Arguments
///
/// - `&mut World3D` - Target 3D studio world.
/// - `&str` - Semantic object label.
/// - `usize` - Registered mesh ID from `World3D::register_mesh`.
/// - `Transform3D` - Initial world TRS transform.
/// - `(u32, u64, bool)` - `(principled_mat_id, collection_mask, is_dynamic)`.
///
/// # Returns
///
/// - `usize` - Spawned world object index.
fn spawn_studio_object(
    world: &mut World3D,
    name: &str,
    mesh_id: usize,
    transform: Transform3D,
    binding: (u32, u64, bool),
) -> usize {
    let (principled_mat_id, collection_mask, is_dynamic): (u32, u64, bool) = binding;
    let mut node: SceneNode3D = SceneNode3D::from_name(name, None);
    let _: &mut SceneNode3D = node
        .set_local_translation(transform.get_position())
        .set_local_rotation(transform.get_rotation())
        .set_local_scale(transform.get_scale())
        .set_collection_mask(collection_mask)
        .set_mesh_id(Some(mesh_id as u32));
    let node_id: u32 = world.get_mut_scene_graph().add_node(node);
    let legacy: PbrMaterial = world
        .get_principled_materials()
        .get(principled_mat_id as usize)
        .map_or_else(PbrMaterial::default, PrincipledMaterial3D::to_legacy_pbr);
    let obj_idx: usize = world.spawn_object(name, mesh_id, transform, legacy, true);
    if let Some(obj_mut) = world.get_mut_objects().get_mut(obj_idx) {
        let _: &mut SceneObject3D = obj_mut
            .set_node_id(Some(node_id))
            .set_principled_material_id(Some(principled_mat_id));
    }
    if is_dynamic {
        let _: bool = world.set_object_dynamic(obj_idx, true);
    }
    obj_idx
}

/// Computes aggregate vertex and triangle counts for the active Tab 1 single-object scene.
///
/// # Arguments
///
/// - `&World3D` - Studio world containing registered single-object meshes.
/// - `usize` - Active preset index (`0..=2`).
/// - `usize` - Number of hero model parts.
/// - `f32` - Active turntable rotation in degrees.
///
/// # Returns
///
/// - `BlenderObjectMetrics` - Live geometry and turntable metrics snapshot.
#[must_use]
pub(crate) fn compute_studio_object_metrics(
    world: &World3D,
    preset_idx: usize,
    hero_part_count: usize,
    turntable_deg: f32,
) -> BlenderObjectMetrics {
    let mut verts: usize = 0;
    let mut tris: usize = 0;
    for obj in world.get_objects().iter() {
        if let Some(chain) = world.get_mesh_library().get(obj.get_mesh_id())
            && let Some(lod0) = chain.get_levels().first()
        {
            verts = verts.saturating_add(lod0.get_vertices().len());
            tris = tris.saturating_add(lod0.get_indices().len());
        }
    }
    BlenderObjectMetrics {
        preset_idx,
        vertex_count: verts,
        triangle_count: tris,
        hero_part_count,
        turntable_deg,
    }
}

/// Builds a `MeshLodChain` for Blender Studio meshes, bypassing costly QEM decimation under `guest-wasm`.
///
/// # Arguments
///
/// - `Mesh3D` - Sculpted `LOD0` studio mesh.
/// - `usize` - Target QEM LOD chain level count for native builds.
///
/// # Returns
///
/// - `MeshLodChain` - Ready mesh LOD chain.
#[must_use]
fn build_studio_mesh_lod(mesh: Mesh3D, levels: usize) -> MeshLodChain {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let _: usize = levels;
        MeshLodChain::single_level(mesh)
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        Euv3dBakeConfig::build_qem_lod_chain(&mesh, levels)
    }
}

/// Returns an optional CPU-budgeted `RenderQualityConfig` signal for `guest-wasm` Blender viewports (`None` on native).
///
/// # Returns
///
/// - `Option<Signal<RenderQualityConfig>>` - Guest-bounded viewport quality signal on `guest-wasm`, or `None` on native.
#[must_use]
fn guest_blender_viewport_quality() -> Option<Signal<RenderQualityConfig>> {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
        let _: &mut RenderQualityConfig = cfg
            .set_ray_tracing(RayTracingMode::Off)
            .set_anti_aliasing(AntiAliasingMode::Off)
            .set_resolution_scale(BLENDER_GUEST_VIEWPORT_RES_SCALE);
        Some(Signal::new(cfg))
    }
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    {
        None
    }
}

/// Builds the 256-object sculpted studio gallery `World3D` scene powering Tab 2 (`Streaming Stress Lab`) with 4-level QEM LOD chains.
///
/// # Returns
///
/// - `World3D` - Populated 256-object sculpted ceramic mug, fluted vase, and desk lamp studio gallery world.
#[must_use]
pub(crate) fn build_stress_lab_world() -> World3D {
    let mut world: World3D = World3D::default();
    world.set_use_agx_tonemap(true);
    let mut sun: DirectionalLight3D = DirectionalLight3D::from_time_of_day(14.8);
    let _: &mut DirectionalLight3D = sun
        .set_direction(Vec3::new(0.55, 0.76, 0.45).normalize())
        .set_sky_zenith(Vec3::new(0.24, 0.30, 0.40))
        .set_sky_horizon(Vec3::new(0.76, 0.79, 0.84));
    let _: &mut World3D = world.set_sun(sun);
    let col_gallery: u64 = world
        .get_mut_scene_graph()
        .get_mut_collections()
        .register_collection(BLENDER_COL_HERO);
    for (idx, &(rgba, name)) in BLENDER_BASE_COLOR_SWATCHES.iter().enumerate() {
        let mut mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
        let metal: f32 = if idx == 3 { 0.86 } else { 0.06 };
        let rough: f32 = if idx == 2 { 0.48 } else { 0.18 };
        let _: &mut PrincipledMaterial3D = mat
            .set_name(name.to_string())
            .set_base_color_factor(rgba)
            .set_metallic_factor(metal)
            .set_roughness_factor(rough)
            .set_clearcoat_factor(0.75);
        world.get_mut_principled_materials().push(mat);
    }
    let mug_id: usize = world.register_mesh(build_studio_mesh_lod(build_ceramic_mug_mesh(), 4));
    let vase_id: usize = world.register_mesh(build_studio_mesh_lod(build_ceramic_vase_mesh(), 4));
    let (lamp_shade, _, _): (Mesh3D, Mesh3D, Mesh3D) = build_studio_lamp_meshes();
    let lamp_id: usize = world.register_mesh(build_studio_mesh_lod(lamp_shade, 4));
    let full_turn: f32 = PI * 2.0;
    for idx in 0..BLENDER_ACTIVE_STRESS_MESH_COUNT {
        let ring_index: usize = idx / 16;
        let slot_index: usize = idx % 16;
        let radius: f32 = 3.2 + (ring_index as f32) * 1.15;
        let angle: f32 = (slot_index as f32) * full_turn / 16.0 + (ring_index as f32) * 0.22;
        let pos_east: f32 = radius * angle.cos();
        let pos_north: f32 = radius * angle.sin();
        let mesh_id: usize = match idx % 3 {
            0 => mug_id,
            1 => vase_id,
            _ => lamp_id,
        };
        let mat_id: u32 = (idx % BLENDER_BASE_COLOR_SWATCHES.len()) as u32;
        let _: usize = spawn_studio_object(
            &mut world,
            &format!("StudioAsset_{idx:03}"),
            mesh_id,
            Transform3D::new(
                Vec3::new(pos_east, 0.0, pos_north),
                -angle,
                Vec3::splat(0.75),
            ),
            (mat_id, col_gallery, false),
        );
    }
    let _: usize = world.get_mut_scene_graph().propagate_world_matrices();
    world.bump_world_revision();
    world
}

/// Builds a Tab 1 clean single-object studio `World3D`, hero object indices, provenance string, and pure-Rust `.blend` SDNA capability summary.
///
/// # Arguments
///
/// - `BlenderStudioPreset` - Target sculpted single-object studio preset.
///
/// # Returns
///
/// - `(World3D, Vec<usize>, String, String)` - `(world, hero_object_indices, provenance, blend_sdna_summary)`.
#[must_use]
pub(crate) fn build_studio_preset_world_detailed(
    preset: BlenderStudioPreset,
) -> (World3D, Vec<usize>, String, String) {
    let (blend_ver_ref, sdna_summary_ref, baked_package_len_ref): &(String, String, usize) =
        BLENDER_FIXTURE_METADATA.get_or_init(|| {
            let blend_report: Result<BlendInspectionReport, String> =
                BlendInspector::inspect_bytes(BLENDER_FIXTURE_BLEND_BYTES);
            let ver: String = blend_report
                .as_ref()
                .map(|rep: &BlendInspectionReport| rep.get_version_string().clone())
                .unwrap_or_else(|_: &String| BLENDER_FALLBACK_VER.to_string());
            let summary: String = blend_report
                .as_ref()
                .map(BlendInspectionReport::capability_summary)
                .unwrap_or_else(|_: &String| format!("Blender v{ver} offline SDNA ready"));
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            let baked_len: usize = BLENDER_FIXTURE_GLB_BYTES.len();
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            let baked_len: usize =
                if let Ok(scene) = MemoryGltfResolver::parse_glb_bytes(BLENDER_FIXTURE_GLB_BYTES) {
                    Euv3dPackage::bake_v2_from_scene(&scene, &Euv3dBakeConfig::default())
                        .map(|baked: Vec<u8>| baked.len())
                        .unwrap_or(0)
                } else {
                    0
                };
            (ver, summary, baked_len)
        });
    let blend_ver: String = blend_ver_ref.clone();
    let sdna_summary: String = sdna_summary_ref.clone();
    let baked_package_len: usize = *baked_package_len_ref;
    let mut world: World3D = World3D::default();
    world.set_use_agx_tonemap(true);
    let mut sun: DirectionalLight3D = DirectionalLight3D::from_time_of_day(14.5);
    let _: &mut DirectionalLight3D = sun
        .set_direction(Vec3::new(0.58, 0.78, 0.46).normalize())
        .set_sky_zenith(Vec3::new(0.22, 0.27, 0.36))
        .set_sky_horizon(Vec3::new(0.78, 0.80, 0.84));
    let _: &mut World3D = world.set_sun(sun);
    let col_hero: u64 = world
        .get_mut_scene_graph()
        .get_mut_collections()
        .register_collection(BLENDER_COL_HERO);
    let col_props: u64 = world
        .get_mut_scene_graph()
        .get_mut_collections()
        .register_collection(BLENDER_COL_PROPS);
    let (hero_rgba, hero_metal, hero_rough, hero_coat): ([f32; 4], f32, f32, f32) = match preset {
        BlenderStudioPreset::CeramicMug => (BLENDER_BASE_COLOR_SWATCHES[0].0, 0.04, 0.18, 0.85),
        BlenderStudioPreset::StudioLamp => (BLENDER_BASE_COLOR_SWATCHES[1].0, 0.35, 0.24, 0.45),
        BlenderStudioPreset::CeramicVase => (BLENDER_BASE_COLOR_SWATCHES[4].0, 0.05, 0.15, 0.92),
    };
    let mut hero_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    let _: &mut PrincipledMaterial3D = hero_mat
        .set_name(STUDIO_MAT_HERO.to_string())
        .set_base_color_factor(hero_rgba)
        .set_metallic_factor(hero_metal)
        .set_roughness_factor(hero_rough)
        .set_clearcoat_factor(hero_coat);
    world.get_mut_principled_materials().push(hero_mat);
    let mut plinth_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
    let _: &mut PrincipledMaterial3D = plinth_mat
        .set_name(STUDIO_MAT_PLINTH.to_string())
        .set_base_color_factor([0.24, 0.18, 0.14, 1.0])
        .set_metallic_factor(0.05)
        .set_roughness_factor(0.56)
        .set_clearcoat_factor(0.18);
    let plinth_mat_id: u32 = world.get_principled_materials().len() as u32;
    world.get_mut_principled_materials().push(plinth_mat);
    let mut hero_indices: Vec<usize> = Vec::with_capacity(4);
    match preset {
        BlenderStudioPreset::CeramicMug => {
            let mut coffee_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
            let _: &mut PrincipledMaterial3D = coffee_mat
                .set_name(STUDIO_MAT_ESPRESSO.to_string())
                .set_base_color_factor([0.11, 0.06, 0.03, 1.0])
                .set_metallic_factor(0.02)
                .set_roughness_factor(0.07)
                .set_clearcoat_factor(0.92);
            let coffee_mat_id: u32 = world.get_principled_materials().len() as u32;
            world.get_mut_principled_materials().push(coffee_mat);
            let mug_id: usize =
                world.register_mesh(build_studio_mesh_lod(build_ceramic_mug_mesh(), 3));
            let coffee_id: usize =
                world.register_mesh(build_studio_mesh_lod(build_mug_espresso_mesh(), 2));
            hero_indices.push(spawn_studio_object(
                &mut world,
                STUDIO_OBJ_MUG_BODY,
                mug_id,
                Transform3D::default(),
                (0, col_hero, true),
            ));
            hero_indices.push(spawn_studio_object(
                &mut world,
                STUDIO_OBJ_MUG_COFFEE,
                coffee_id,
                Transform3D::default(),
                (coffee_mat_id, col_hero, true),
            ));
        }
        BlenderStudioPreset::StudioLamp => {
            let mut brass_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
            let _: &mut PrincipledMaterial3D = brass_mat
                .set_name(STUDIO_MAT_BRASS.to_string())
                .set_base_color_factor([0.86, 0.70, 0.36, 1.0])
                .set_metallic_factor(0.92)
                .set_roughness_factor(0.22)
                .set_clearcoat_factor(0.25);
            let brass_mat_id: u32 = world.get_principled_materials().len() as u32;
            world.get_mut_principled_materials().push(brass_mat);
            let mut bulb_mat: PrincipledMaterial3D = PrincipledMaterial3D::default();
            let _: &mut PrincipledMaterial3D = bulb_mat
                .set_name(STUDIO_MAT_BULB.to_string())
                .set_base_color_factor([1.0, 0.94, 0.80, 1.0])
                .set_metallic_factor(0.0)
                .set_roughness_factor(0.18)
                .set_emissive_factor([1.0, 0.82, 0.52])
                .set_emissive_strength(2.4);
            let bulb_mat_id: u32 = world.get_principled_materials().len() as u32;
            world.get_mut_principled_materials().push(bulb_mat);
            let (shade_mesh, stem_mesh, bulb_mesh): (Mesh3D, Mesh3D, Mesh3D) =
                build_studio_lamp_meshes();
            let shade_id: usize = world.register_mesh(build_studio_mesh_lod(shade_mesh, 3));
            let stem_id: usize = world.register_mesh(build_studio_mesh_lod(stem_mesh, 3));
            let bulb_id: usize = world.register_mesh(build_studio_mesh_lod(bulb_mesh, 2));
            hero_indices.push(spawn_studio_object(
                &mut world,
                STUDIO_OBJ_LAMP_SHADE,
                shade_id,
                Transform3D::default(),
                (0, col_hero, true),
            ));
            hero_indices.push(spawn_studio_object(
                &mut world,
                STUDIO_OBJ_LAMP_STEM,
                stem_id,
                Transform3D::default(),
                (brass_mat_id, col_hero, true),
            ));
            hero_indices.push(spawn_studio_object(
                &mut world,
                STUDIO_OBJ_LAMP_BULB,
                bulb_id,
                Transform3D::default(),
                (bulb_mat_id, col_hero, true),
            ));
        }
        BlenderStudioPreset::CeramicVase => {
            let vase_id: usize =
                world.register_mesh(build_studio_mesh_lod(build_ceramic_vase_mesh(), 3));
            hero_indices.push(spawn_studio_object(
                &mut world,
                STUDIO_OBJ_VASE_BODY,
                vase_id,
                Transform3D::default(),
                (0, col_hero, true),
            ));
        }
    }
    let plinth_id: usize =
        world.register_mesh(build_studio_mesh_lod(build_turntable_plinth_mesh(), 2));
    let _: usize = spawn_studio_object(
        &mut world,
        STUDIO_OBJ_PLINTH,
        plinth_id,
        Transform3D::default(),
        (plinth_mat_id, col_props, false),
    );
    let _: usize = world.get_mut_scene_graph().propagate_world_matrices();
    world.bump_world_revision();
    let metrics: BlenderObjectMetrics =
        compute_studio_object_metrics(&world, 0, hero_indices.len(), 0.0);
    let prov: String = format!(
        "{} ({} tris) · .blend v{blend_ver} SDNA + .euv3d v2 ({baked_package_len} B) offline",
        preset.label(),
        metrics.get_triangle_count(),
    );
    (world, hero_indices, prov, sdna_summary)
}

/// Builds a Tab 1 (`Object Modeling Studio`) `World3D` scene for `preset` using clean sculpted single-object geometry and real offline `.blend`/`.glb`/`.euv3d` v2 verification.
///
/// # Arguments
///
/// - `BlenderStudioPreset` - Target studio showcase single-object preset.
///
/// # Returns
///
/// - `(World3D, String)` - Loaded `World3D` scene and human-readable format provenance summary.
#[must_use]
pub(crate) fn build_studio_preset_world(preset: BlenderStudioPreset) -> (World3D, String) {
    let (world, _, provenance, _): (World3D, Vec<usize>, String, String) =
        build_studio_preset_world_detailed(preset);
    (world, provenance)
}

/// Applies live Principled BSDF material slider edits directly onto the studio `World3D` primary hero object surface.
///
/// # Arguments
///
/// - `&Rc<RefCell<World3D>>` - Shared Tab 1 studio `World3D`.
/// - `([f32; 4], f32, f32, f32, f32)` - `(base_color, metallic, roughness, clearcoat, emissive_strength)`.
pub(crate) fn apply_studio_material_sliders(
    world_rc: &Rc<RefCell<World3D>>,
    params: ([f32; 4], f32, f32, f32, f32),
) {
    let (base_c, metallic, roughness, clearcoat, emissive_s): ([f32; 4], f32, f32, f32, f32) =
        params;
    if let Ok(mut world_guard) = world_rc.try_borrow_mut() {
        if let Some(pmat) = world_guard.get_mut_principled_materials().first_mut() {
            let _: &mut PrincipledMaterial3D = pmat
                .set_base_color_factor(base_c)
                .set_metallic_factor(metallic.clamp(0.0, 1.0))
                .set_roughness_factor(roughness.clamp(0.04, 1.0))
                .set_clearcoat_factor(clearcoat.clamp(0.0, 1.0))
                .set_emissive_strength(emissive_s.clamp(0.0, 3.0))
                .set_emissive_factor([
                    base_c[0] * emissive_s.min(1.0),
                    base_c[1] * emissive_s.min(1.0),
                    base_c[2] * emissive_s.min(1.0),
                ]);
        }
        let mut legacy: PbrMaterial = PbrMaterial::default();
        let _: &mut PbrMaterial = legacy
            .set_base_color(Vec3::new(base_c[0], base_c[1], base_c[2]))
            .set_metallic(metallic.clamp(0.0, 1.0))
            .set_roughness(roughness.clamp(0.04, 1.0))
            .set_emissive(Vec3::new(
                base_c[0] * emissive_s,
                base_c[1] * emissive_s,
                base_c[2] * emissive_s,
            ));
        if let Some(first_obj) = world_guard.get_mut_objects().first_mut() {
            let _: &mut SceneObject3D = first_obj.set_material(legacy);
        }
        world_guard.bump_world_revision();
    }
}

/// Applies one of the four studio camera framing presets onto the interactive orbit camera signal.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DCameraState>` - Orbit camera signal.
/// - `Signal<Option<usize>>` - Active scene camera override signal.
/// - `&Rc<RefCell<World3D>>` - Shared studio world.
/// - `BlenderStudioCameraPreset` - Target studio framing preset.
pub(crate) fn apply_studio_camera_preset(
    cam_sig: Signal<EuvViewport3DCameraState>,
    active_cam_sig: Signal<Option<usize>>,
    world_rc: &Rc<RefCell<World3D>>,
    preset: BlenderStudioCameraPreset,
) {
    let (target, yaw, pitch, dist): (Vec3, f32, f32, f32) = preset.orbit_tuple();
    let mut cam: EuvViewport3DCameraState = cam_sig.get_untracked();
    let _: &mut EuvViewport3DCameraState = cam
        .set_target(target)
        .set_yaw_rad(yaw)
        .set_pitch_rad(pitch)
        .set_distance(dist);
    let _: bool = cam_sig.set(cam);
    let _: bool = active_cam_sig.set_if_changed(None);
    if let Ok(mut guard) = world_rc.try_borrow_mut() {
        let _: bool = guard.set_active_scene_camera(None);
    }
    Context::notify_frame_needed();
}

/// Mounts a theme-reactive KPI telemetry card reading live metric strings without rebuilding scene nodes.
///
/// # Arguments
///
/// - `&'static str` - Static metric label.
/// - `ValueFn` - Reactive closure returning the formatted primary metric readout.
/// - `CaptionFn` - Reactive closure returning the supporting subtitle/caption readout.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted live KPI card handle.
fn mount_live_telemetry_card<ValueFn, CaptionFn>(
    label: &'static str,
    value_fn: ValueFn,
    caption_fn: CaptionFn,
    tokens: ThemeTokens,
) -> NodeId
where
    ValueFn: Fn() -> String + 'static,
    CaptionFn: Fn() -> String + 'static,
{
    let card_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let palette: ThemePalette = live.get_palette();
        let geometry: ThemeGeometry = live.get_geometry();
        style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        }
    };
    let label_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(live.get_palette().get_muted_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let value_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(17.0))
            Text::Weight(FontWeight::Bold)
            Text::Family(FontFamily::Monospace)
            Text::Color(live.get_palette().get_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let caption_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(live.get_palette().get_muted_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    view! {
        column {
            bind_style: card_style
            text {
                bind_style: label_style
                { label }
            }
            text {
                bind_style: value_style
                { value_fn }
            }
            text {
                bind_style: caption_style
                { caption_fn }
            }
        }
    }
}

/// Mounts a reactive budget utilization bar displaying label, exact numeric readout, and theme-tokenized fill track.
///
/// # Arguments
///
/// - `&'static str` - Static budget bar heading.
/// - `ReadoutFn` - Reactive closure formatting `"used / budget (%)"`.
/// - `FractionFn` - Reactive closure returning utilization fraction in `[0.0, 1.0]`.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive budget bar handle.
fn mount_live_budget_bar<ReadoutFn, FractionFn>(
    label: &'static str,
    readout_fn: ReadoutFn,
    fraction_fn: FractionFn,
    tokens: ThemeTokens,
) -> NodeId
where
    ReadoutFn: Fn() -> String + 'static,
    FractionFn: Fn() -> f32 + 'static,
{
    let col_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_XS))
    };
    let header_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let lbl_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(live.get_palette().get_foreground())
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let val_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Text::Size(Length::Number(11.5))
            Text::Family(FontFamily::Monospace)
            Text::Color(live.get_palette().get_muted_foreground())
            Flex::Shrink(FlexFactor::None)
        }
    };
    let track_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(8.0))
            Paint::Background(live.get_palette().get_muted())
            Paint::Radius(Length::Number(live.get_geometry().get_radius_sm()))
            Layout::Overflow(Overflow::Hidden)
        }
    };
    let fill_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pct: f32 = fraction_fn().clamp(0.0, 1.0) * 100.0;
        let fill_color: Color = if pct >= 95.0 {
            live.get_palette().get_warning()
        } else {
            live.get_palette().get_primary()
        };
        style! {
            Width::Size(Length::Percent(pct))
            Height::Size(Length::Percent(100.0))
            Paint::Background(fill_color)
            Paint::Radius(Length::Number(live.get_geometry().get_radius_sm()))
        }
    };
    view! {
        column {
            style: col_style
            row {
                style: header_style
                text {
                    bind_style: lbl_style
                    { label }
                }
                text {
                    bind_style: val_style
                    { readout_fn }
                }
            }
            row {
                bind_style: track_style
                view {
                    bind_style: fill_style
                }
            }
        }
    }
}

/// Mounts Tab 1 (`Object Modeling Studio`) featuring hardware-accelerated `EuvViewport3D`, clean single-object sculpting specs, and Principled BSDF inspector.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning lazy Blender runtime & signals.
/// - `BlenderStudioSignals` - Materialized `/blender` reactive signals.
/// - `Signal<BlenderObjectMetrics>` - Live single-object topology and turntable angle signal.
/// - `&BlenderViewportHandles` - Shared studio world, upload belt, and PBR stats tap.
/// - `Viewport3DKeyCallback` - Keyboard shortcut callback for viewport-local controls.
/// - `String` - Pure-Rust `.blend` SDNA capability summary.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Tab 1 container node handle.
fn mount_blender_studio_tab(
    state: &ShowcaseState,
    signals: BlenderStudioSignals,
    obj_metrics_sig: Signal<BlenderObjectMetrics>,
    handles: &BlenderViewportHandles,
    on_key_input: Viewport3DKeyCallback,
    sdna_summary: String,
    tokens: ThemeTokens,
) -> NodeId {
    let studio_world: Rc<RefCell<World3D>> = Rc::clone(handles.get_studio_world());
    let upload_belt: Rc<RefCell<GpuUploadBelt>> = Rc::clone(handles.get_upload_belt());
    let last_pbr_stats: Rc<Cell<GpuPbrCullStats>> = Rc::clone(handles.get_last_pbr_stats());
    let runtime_cell: Rc<RefCell<Option<BlenderStudioRuntime>>> =
        Rc::clone(state.get_blender_runtime_cell());
    let active_tab: Signal<usize> = signals.get_active_tab();
    let tab_style = move || -> Style {
        let display_mode: Display = if active_tab.get() == 0 {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display_mode)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        }
    };
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let vp_height_style = move || -> Style {
        let viewport_height: f32 =
            adaptive_viewport_height(vp_sig.get().get_height()).clamp(320.0, 520.0);
        style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(viewport_height))
        }
    };
    let picked_sig: Signal<Option<ScenePickHit3D>> = signals.get_picked_hit();
    let selected_node_sig: Signal<Option<u32>> = signals.get_selected_node();
    let status_sig: Signal<String> = signals.get_status_line();
    let world_for_pick_label: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let pick_readout = move || -> String {
        if let Some(hit) = picked_sig.get() {
            let name: String = if let Ok(guard) = world_for_pick_label.try_borrow() {
                guard
                    .get_objects()
                    .get(hit.get_object_index())
                    .map(|obj: &SceneObject3D| obj.get_name().clone())
                    .unwrap_or_else(|| format!("Obj#{}", hit.get_object_index()))
            } else {
                format!("Obj#{}", hit.get_object_index())
            };
            format!(
                "Picked: {name} (#{} · mesh {} · {:.2} m)",
                hit.get_object_index(),
                hit.get_mesh_id(),
                hit.get_distance(),
            )
        } else {
            BLENDER_PICK_IDLE.to_string()
        }
    };
    let live_object_line = move || -> String {
        let metrics: BlenderObjectMetrics = obj_metrics_sig.get();
        let model_lbl: &str = BlenderStudioPreset::from_index(metrics.get_preset_idx()).label();
        format!(
            "{model_lbl} · {} verts · {} tris · {} parts · Turntable {:.0} deg",
            metrics.get_vertex_count(),
            metrics.get_triangle_count(),
            metrics.get_hero_part_count(),
            metrics.get_turntable_deg(),
        )
    };
    let status_text = move || -> String { status_sig.get() };
    let mono_muted_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let pick_text_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_palette: ThemePalette = live.get_palette();
        let safe_fg: Color = live_palette
            .readable_foreground_with(live_palette.get_primary(), live_palette.get_card());
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Family(FontFamily::Monospace)
            Text::Color(safe_fg)
        }
    };
    let sec_lbl_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live.get_palette().get_foreground())
        }
    };
    let slider_lbl_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let vp_box_col: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let badge_row_style: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_XS))
        Flex::AlignItems(AlignItems::Center)
    };
    let vp_fill_style: Style = style! {
        Height::Size(Length::Percent(100.0))
    };
    let viewport_node: NodeId = view! {
        EuvViewport3D {
            title: BLENDER_VP_STUDIO_TITLE.to_string()
            camera: signals.get_camera()
            fullscreen: signals.get_fullscreen_open()
            debug_view: signals.get_debug_view()
            active_camera: signals.get_active_camera()
            animation_state: signals.get_anim_state()
            selected_node: selected_node_sig
            picked_hit: picked_sig
            scene_summary: Some(signals.get_scene_summary())
            world: Some(Rc::clone(&studio_world))
            defer_host: Some(state.get_blender_host().clone())
            upload_belt: Some(upload_belt)
            last_pbr_stats: Some(last_pbr_stats)
            quality: guest_blender_viewport_quality()
            style: Some(vp_fill_style)
            on_key_input: move |code: KeyCode, modifiers: Modifiers| {
                on_key_input(code, modifiers)
            }
            tokens: tokens
        }
    };
    let desc_items: Vec<EuvDescriptionItem> = vec![
        EuvDescriptionItem::new(BLENDER_DESC_SDNA.to_string(), sdna_summary),
        EuvDescriptionItem::new(
            BLENDER_DESC_MODEL.to_string(),
            BLENDER_DESC_MODEL_VAL.to_string(),
        ),
        EuvDescriptionItem::new(
            BLENDER_DESC_TOPOLOGY.to_string(),
            BLENDER_DESC_TOPOLOGY_VAL.to_string(),
        ),
        EuvDescriptionItem::new(
            BLENDER_DESC_SHADING.to_string(),
            BLENDER_DESC_SHADING_VAL.to_string(),
        ),
    ];
    let spec_descriptions: NodeId = EuvDescriptions::new(desc_items, tokens)
        .columns(2)
        .bordered(true)
        .mount();
    let main_col_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let main_card: NodeId = view! {
        column {
            style: main_col_style
            EuvSection {
                title: BLENDER_STUDIO_CARD_TITLE.to_string()
                subtitle: BLENDER_STUDIO_CARD_SUB.to_string()
                tokens: tokens
                column {
                    style: vp_box_col
                    row {
                        style: badge_row_style
                        EuvBadge {
                            label: BLENDER_BADGE_LATHE.to_string()
                            tone: EuvTone::Primary
                            tokens: tokens
                        }
                        EuvBadge {
                            label: BLENDER_BADGE_PBR.to_string()
                            tone: EuvTone::Success
                            tokens: tokens
                        }
                        EuvBadge {
                            label: BLENDER_BADGE_SDNA.to_string()
                            tone: EuvTone::Warning
                            tokens: tokens
                        }
                        EuvBadge {
                            label: BLENDER_BADGE_LOD.to_string()
                            tone: EuvTone::Neutral
                            tokens: tokens
                        }
                    }
                    column {
                        bind_style: vp_height_style
                        { viewport_node }
                    }
                    text {
                        bind_style: pick_text_style
                        { live_object_line }
                    }
                    text {
                        bind_style: mono_muted_style
                        { pick_readout }
                    }
                    text {
                        bind_style: mono_muted_style
                        { status_text }
                    }
                    text {
                        bind_style: mono_muted_style
                        { BLENDER_STUDIO_CONTROLS_HINT }
                    }
                }
            }
            EuvCard {
                title: BLENDER_SPEC_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: BLENDER_SPEC_CARD_SUB
                { spec_descriptions }
            }
        }
    };
    let preset_opts: Vec<String> = vec![
        BLENDER_PRESET_MUG.to_string(),
        BLENDER_PRESET_LAMP.to_string(),
        BLENDER_PRESET_VASE.to_string(),
    ];
    let dbg_opts: Vec<String> = vec![
        BLENDER_DBG_LIT.to_string(),
        BLENDER_DBG_MESHLETS.to_string(),
        BLENDER_DBG_LOD.to_string(),
        BLENDER_DBG_MIPS.to_string(),
    ];
    let cam_sig: Signal<EuvViewport3DCameraState> = signals.get_camera();
    let active_cam_sig: Signal<Option<usize>> = signals.get_active_camera();
    let anim_sig: Signal<EuvViewport3DAnimState> = signals.get_anim_state();
    let tint_sig: Signal<usize> = signals.get_mat_tint_idx();
    let world_cam_hero: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_hero = move |_: &Event| {
        apply_studio_camera_preset(
            cam_sig,
            active_cam_sig,
            &world_cam_hero,
            BlenderStudioCameraPreset::HeroThreeQuarter,
        );
    };
    let world_cam_close: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_close = move |_: &Event| {
        apply_studio_camera_preset(
            cam_sig,
            active_cam_sig,
            &world_cam_close,
            BlenderStudioCameraPreset::CloseUp,
        );
    };
    let world_cam_side: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_side = move |_: &Event| {
        apply_studio_camera_preset(
            cam_sig,
            active_cam_sig,
            &world_cam_side,
            BlenderStudioCameraPreset::SideProfile,
        );
    };
    let world_cam_top: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_top = move |_: &Event| {
        apply_studio_camera_preset(
            cam_sig,
            active_cam_sig,
            &world_cam_top,
            BlenderStudioCameraPreset::TopDown,
        );
    };
    let world_cam_reset: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_reset = move |_: &Event| {
        apply_studio_camera_preset(
            cam_sig,
            active_cam_sig,
            &world_cam_reset,
            BlenderStudioCameraPreset::HeroThreeQuarter,
        );
    };
    let on_play_pause = move |_: &Event| {
        if let Some(mut cur) = anim_sig.try_get_untracked() {
            let next: bool = !cur.get_playing();
            let _: &mut EuvViewport3DAnimState = cur.set_playing(next);
            let _: bool = anim_sig.set(cur);
        }
    };
    let runtime_rot_left: Rc<RefCell<Option<BlenderStudioRuntime>>> = Rc::clone(&runtime_cell);
    let on_rot_left = move |_: &Event| {
        if let Ok(mut slot) = runtime_rot_left.try_borrow_mut()
            && let Some(runtime) = slot.as_mut()
        {
            runtime.rotate_turntable(-BLENDER_TURNTABLE_STEP_RAD);
        }
        Context::notify_frame_needed();
    };
    let runtime_rot_right: Rc<RefCell<Option<BlenderStudioRuntime>>> = Rc::clone(&runtime_cell);
    let on_rot_right = move |_: &Event| {
        if let Ok(mut slot) = runtime_rot_right.try_borrow_mut()
            && let Some(runtime) = slot.as_mut()
        {
            runtime.rotate_turntable(BLENDER_TURNTABLE_STEP_RAD);
        }
        Context::notify_frame_needed();
    };
    let on_cycle_tint = move |_: &Event| {
        let next_idx: usize =
            tint_sig.get_untracked().wrapping_add(1) % BLENDER_BASE_COLOR_SWATCHES.len();
        let _: bool = tint_sig.set_if_changed(next_idx);
    };
    let tint_caption = move || -> String {
        let idx: usize = tint_sig.get() % BLENDER_BASE_COLOR_SWATCHES.len();
        let name: &str = BLENDER_BASE_COLOR_SWATCHES[idx].1;
        format!("Finish Swatch: {name}")
    };
    let turntable_caption = move || -> String {
        let cur: EuvViewport3DAnimState = anim_sig.get();
        let metrics: BlenderObjectMetrics = obj_metrics_sig.get();
        let state_str: &str = if cur.get_playing() {
            BLENDER_TURNTABLE_SPINNING
        } else {
            BLENDER_TURNTABLE_PAUSED
        };
        format!("{state_str} · {:.0} deg", metrics.get_turntable_deg())
    };
    let rail_col: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let inspector_card: NodeId = view! {
        EuvCard {
            title: BLENDER_INSPECTOR_TITLE.to_string()
            tokens: tokens
            subtitle: BLENDER_INSPECTOR_SUB
            column {
                style: rail_col
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_PRESET }
                }
                EuvSegmented {
                    options: preset_opts
                    selected: signals.get_preset_idx()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_TURNTABLE }
                }
                text {
                    bind_style: mono_muted_style
                    { turntable_caption }
                }
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_PLAY_PAUSE.to_string()
                        tokens: tokens
                        secondary()
                        small()
                        on_click: on_play_pause
                    }
                    EuvButton {
                        label: BLENDER_BTN_ROT_LEFT.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_rot_left
                    }
                    EuvButton {
                        label: BLENDER_BTN_ROT_RIGHT.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_rot_right
                    }
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_CAMERAS }
                }
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_CAM_HERO.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_hero
                    }
                    EuvButton {
                        label: BLENDER_BTN_CAM_CLOSEUP.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_close
                    }
                    EuvButton {
                        label: BLENDER_BTN_CAM_SIDE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_side
                    }
                    EuvButton {
                        label: BLENDER_BTN_CAM_TOP.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_top
                    }
                    EuvButton {
                        label: BLENDER_BTN_CAM_RESET.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_reset
                    }
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_DEBUG }
                }
                EuvSegmented {
                    options: dbg_opts
                    selected: signals.get_debug_view_idx()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_COLLECTIONS }
                }
                EuvSwitch {
                    checked: signals.get_col_hero_visible()
                    label: BLENDER_SWITCH_COL_HERO.to_string()
                    tokens: tokens
                }
                EuvSwitch {
                    checked: signals.get_col_props_visible()
                    label: BLENDER_SWITCH_COL_PROPS.to_string()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_MATERIAL }
                }
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_CYCLE_TINT.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cycle_tint
                    }
                }
                text {
                    bind_style: mono_muted_style
                    { tint_caption }
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_METALLIC }
                }
                EuvSlider {
                    value: signals.get_mat_metallic()
                    min: 0.0
                    max: 1.0
                    tokens: tokens
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_ROUGHNESS }
                }
                EuvSlider {
                    value: signals.get_mat_roughness()
                    min: 0.04
                    max: 1.0
                    tokens: tokens
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_CLEARCOAT }
                }
                EuvSlider {
                    value: signals.get_mat_clearcoat()
                    min: 0.0
                    max: 1.0
                    tokens: tokens
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_EMISSIVE }
                }
                EuvSlider {
                    value: signals.get_mat_emissive()
                    min: 0.0
                    max: 3.0
                    tokens: tokens
                }
            }
        }
    };
    let studio_layout: NodeId = mount_studio_layout(main_card, inspector_card);
    view! {
        column {
            bind_style: tab_style
            { studio_layout }
        }
    }
}

/// Mounts Tab 2 (`Sword-Vortex Stress Lab`) featuring the 256-entity sculpted floating spirit sword / jade talisman / monolith spire vortex viewport, controls, and live telemetry HUD.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning lazy Blender runtime & signals.
/// - `BlenderStudioSignals` - Materialized `/blender` reactive signals.
/// - `&BlenderViewportHandles` - Shared 256-entity stress world, upload belt, and PBR stats tap.
/// - `Viewport3DKeyCallback` - Keyboard shortcut callback for viewport-local controls.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Tab 2 container node handle.
fn mount_blender_stress_tab(
    state: &ShowcaseState,
    signals: BlenderStudioSignals,
    handles: &BlenderViewportHandles,
    on_key_input: Viewport3DKeyCallback,
    tokens: ThemeTokens,
) -> NodeId {
    let stress_world: Rc<RefCell<World3D>> = Rc::clone(handles.get_stress_world());
    let upload_belt: Rc<RefCell<GpuUploadBelt>> = Rc::clone(handles.get_upload_belt());
    let last_pbr_stats: Rc<Cell<GpuPbrCullStats>> = Rc::clone(handles.get_last_pbr_stats());
    let active_tab: Signal<usize> = signals.get_active_tab();
    let tab_style = move || -> Style {
        let display_mode: Display = if active_tab.get() == 1 {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display_mode)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        }
    };
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let vp_height_style = move || -> Style {
        let viewport_height: f32 =
            adaptive_viewport_height(vp_sig.get().get_height()).clamp(280.0, 460.0);
        style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(viewport_height))
        }
    };
    let tele_sig: Signal<BlenderStudioTelemetry> = signals.get_telemetry();
    let mono_muted_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let sec_lbl_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live.get_palette().get_foreground())
        }
    };
    let pak_summary_text = move || -> String {
        let tele: BlenderStudioTelemetry = tele_sig.get();
        let pak_kb: f32 = (tele.get_pak_byte_len() as f32) / 1024.0;
        let state_lbl: &str = if tele.get_burst_pending() > 0 {
            BLENDER_BADGE_STREAMING
        } else {
            BLENDER_BADGE_COMPLIANT
        };
        format!(
            "{state_lbl} · .euvpak: {} entries ({pak_kb:.1} KB) · Bursts: {} · Pending: {}",
            tele.get_pak_entry_count(),
            tele.get_burst_runs(),
            tele.get_burst_pending(),
        )
    };
    let stress_vp_fill_style: Style = style! {
        Height::Size(Length::Percent(100.0))
    };
    let stress_vp_node: NodeId = view! {
        EuvViewport3D {
            title: BLENDER_VP_STRESS_TITLE.to_string()
            camera: signals.get_stress_camera()
            fullscreen: signals.get_stress_fullscreen_open()
            debug_view: signals.get_debug_view()
            world: Some(stress_world)
            defer_host: Some(state.get_blender_host().clone())
            upload_belt: Some(upload_belt)
            last_pbr_stats: Some(last_pbr_stats)
            quality: guest_blender_viewport_quality()
            style: Some(stress_vp_fill_style)
            on_key_input: move |code: KeyCode, modifiers: Modifiers| {
                on_key_input(code, modifiers)
            }
            tokens: tokens
        }
    };
    let vp_col: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let stress_vp_card: NodeId = view! {
        EuvSection {
            title: BLENDER_STRESS_CARD_TITLE.to_string()
            subtitle: BLENDER_STRESS_CARD_SUB.to_string()
            tokens: tokens
            column {
                style: vp_col
                column {
                    bind_style: vp_height_style
                    { stress_vp_node }
                }
                text {
                    bind_style: mono_muted_style
                    { pak_summary_text }
                }
            }
        }
    };
    let state_burst: ShowcaseState = state.clone();
    let on_trigger_burst = move |_: &Event| {
        state_burst.trigger_blender_streaming_burst();
    };
    let vram_opts: Vec<String> = vec![
        BLENDER_VRAM_MOBILE.to_string(),
        BLENDER_VRAM_STANDARD.to_string(),
        BLENDER_VRAM_DESKTOP.to_string(),
    ];
    let dbg_opts: Vec<String> = vec![
        BLENDER_DBG_LIT.to_string(),
        BLENDER_DBG_MESHLETS.to_string(),
        BLENDER_DBG_LOD.to_string(),
        BLENDER_DBG_MIPS.to_string(),
    ];
    let ctrl_col: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let stress_ctrl_card: NodeId = view! {
        EuvCard {
            title: BLENDER_STRESS_CTRL_TITLE.to_string()
            tokens: tokens
            subtitle: BLENDER_STRESS_CTRL_SUB
            column {
                style: ctrl_col
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_TRIGGER_BURST.to_string()
                        tokens: tokens
                        fill: true
                        on_click: on_trigger_burst
                    }
                }
                EuvSwitch {
                    checked: signals.get_fly_through()
                    label: BLENDER_SWITCH_FLY.to_string()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_VRAM }
                }
                EuvSegmented {
                    options: vram_opts
                    selected: signals.get_vram_budget_idx()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_DEBUG }
                }
                EuvSegmented {
                    options: dbg_opts
                    selected: signals.get_debug_view_idx()
                    tokens: tokens
                }
            }
        }
    };
    let top_split: NodeId = mount_studio_layout(stress_vp_card, stress_ctrl_card);
    let stat_cards: Vec<NodeId> = vec![
        mount_live_telemetry_card(
            BLENDER_STAT_FPS,
            move || -> String { format!("{:.1} FPS", tele_sig.get().get_fps()) },
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "p50 {:.1} / p95 {:.1} / p99 {:.1} ms",
                    tele.get_p50_ms(),
                    tele.get_p95_ms(),
                    tele.get_p99_ms(),
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_UPLOAD,
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "{:.2} MB · {:.2} ms",
                    tele.get_upload_mb_per_frame(),
                    tele.get_upload_ms_per_frame(),
                )
            },
            move || -> String {
                let ok: bool = tele_sig.get().get_budget_compliant();
                let flag: &str = if ok {
                    BLENDER_CAP_PASS
                } else {
                    BLENDER_CAP_WARN
                };
                format!("{flag} cap <= 4.0 MB & <= 1.5 ms")
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_VRAM,
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                let used_mb: f32 = (tele.get_vram_used_bytes() as f32) / (1024.0 * 1024.0);
                let cap_mb: f32 = (tele.get_vram_budget_bytes().max(1) as f32) / (1024.0 * 1024.0);
                format!("{used_mb:.1} / {cap_mb:.0} MB")
            },
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                let pct: f32 = ((tele.get_vram_used_bytes() as f32)
                    / (tele.get_vram_budget_bytes().max(1) as f32))
                    * 100.0;
                format!(
                    "{pct:.1}% VRAM · {} evicts->tail",
                    tele.get_evictions_to_mip_tail()
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_RAM,
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                let used_mb: f32 = (tele.get_ram_used_bytes() as f32) / (1024.0 * 1024.0);
                let cap_mb: f32 = (tele.get_ram_budget_bytes().max(1) as f32) / (1024.0 * 1024.0);
                format!("{used_mb:.1} / {cap_mb:.0} MB")
            },
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                let pct: f32 = ((tele.get_ram_used_bytes() as f32)
                    / (tele.get_ram_budget_bytes().max(1) as f32))
                    * 100.0;
                format!("{pct:.1}% RAM decode pool")
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_MIPS,
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "{} / {} / {}",
                    tele.get_textures_mip_tail(),
                    tele.get_textures_mid_mip(),
                    tele.get_textures_full_res(),
                )
            },
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "Tail / Mid / Full · {} evict",
                    tele.get_evictions_to_mip_tail()
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_MESHLETS,
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                let cull_pct: f32 = if tele.get_meshlets_tested() > 0 {
                    ((tele.get_meshlets_culled() as f32) / (tele.get_meshlets_tested() as f32))
                        * 100.0
                } else {
                    0.0
                };
                format!("{cull_pct:.1}% culled · {} draws", tele.get_draw_calls())
            },
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "{} / {} meshlets culled",
                    tele.get_meshlets_culled(),
                    tele.get_meshlets_tested(),
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_LODS,
            move || -> String {
                let lod_counts: [u32; 4] = tele_sig.get().get_lod_counts();
                format!(
                    "L0:{} L1:{} L2:{} L3:{}",
                    lod_counts[0], lod_counts[1], lod_counts[2], lod_counts[3]
                )
            },
            move || -> String {
                let lod_counts: [u32; 4] = tele_sig.get().get_lod_counts();
                let vis: u32 = lod_counts[0] + lod_counts[1] + lod_counts[2] + lod_counts[3];
                format!(
                    "{vis} visible / {} sculpted",
                    BLENDER_ACTIVE_STRESS_MESH_COUNT
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_VFS,
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                format!("{} syscalls saved", tele.get_vfs_syscalls_saved())
            },
            move || -> String {
                let tele: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "Coalesced {} · Cancelled {}",
                    tele.get_coalesced_hits(),
                    tele.get_cancelled_jobs(),
                )
            },
            tokens,
        ),
    ];
    let vram_bar: NodeId = mount_live_budget_bar(
        BLENDER_BAR_VRAM_LABEL,
        move || -> String {
            let tele: BlenderStudioTelemetry = tele_sig.get();
            let used: f32 = (tele.get_vram_used_bytes() as f32) / (1024.0 * 1024.0);
            let cap: f32 = (tele.get_vram_budget_bytes().max(1) as f32) / (1024.0 * 1024.0);
            format!("{used:.1} / {cap:.0} MB")
        },
        move || -> f32 {
            let tele: BlenderStudioTelemetry = tele_sig.get();
            (tele.get_vram_used_bytes() as f32) / (tele.get_vram_budget_bytes().max(1) as f32)
        },
        tokens,
    );
    let ram_bar: NodeId = mount_live_budget_bar(
        BLENDER_BAR_RAM_LABEL,
        move || -> String {
            let tele: BlenderStudioTelemetry = tele_sig.get();
            let used: f32 = (tele.get_ram_used_bytes() as f32) / (1024.0 * 1024.0);
            let cap: f32 = (tele.get_ram_budget_bytes().max(1) as f32) / (1024.0 * 1024.0);
            format!("{used:.1} / {cap:.0} MB")
        },
        move || -> f32 {
            let tele: BlenderStudioTelemetry = tele_sig.get();
            (tele.get_ram_used_bytes() as f32) / (tele.get_ram_budget_bytes().max(1) as f32)
        },
        tokens,
    );
    let upload_bar: NodeId = mount_live_budget_bar(
        BLENDER_BAR_UPLOAD_LABEL,
        move || -> String {
            let tele: BlenderStudioTelemetry = tele_sig.get();
            format!(
                "{:.2} / 4.00 MB ({:.2} ms)",
                tele.get_upload_mb_per_frame(),
                tele.get_upload_ms_per_frame(),
            )
        },
        move || -> f32 { tele_sig.get().get_upload_mb_per_frame() / 4.0 },
        tokens,
    );
    let bars_col: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let hud_card: NodeId = view! {
        EuvSection {
            title: BLENDER_TELEMETRY_TITLE.to_string()
            tokens: tokens
            subtitle: BLENDER_TELEMETRY_SUB
            EuvStatGrid {
                ..stat_cards
            }
            column {
                style: bars_col
                { vram_bar }
                { ram_bar }
                { upload_bar }
            }
        }
    };
    view! {
        column {
            bind_style: tab_style
            { top_split }
            { hud_card }
        }
    }
}

/// Creates the reactive synchronization scope wiring `/blender` single-object presets, debug views, VRAM budget tiers, collection toggles, and Principled BSDF material overrides into `BlenderStudioRuntime`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning lazy Blender runtime.
/// - `BlenderStudioSignals` - Materialized `/blender` reactive signals.
/// - `Rc<RefCell<World3D>>` - Shared Tab 1 studio `World3D`.
///
/// # Returns
///
/// - `Scope` - Ownership scope attached to the `/blender` page root.
fn create_blender_sync_scope(
    state: &ShowcaseState,
    signals: BlenderStudioSignals,
    studio_world: Rc<RefCell<World3D>>,
) -> Scope {
    let state_preset: ShowcaseState = state.clone();
    let state_vram: ShowcaseState = state.clone();
    let state_tab: ShowcaseState = state.clone();
    let prev_preset: Rc<Cell<usize>> = Rc::new(Cell::new(signals.get_preset_idx().get_untracked()));
    let prev_vram: Rc<Cell<usize>> =
        Rc::new(Cell::new(signals.get_vram_budget_idx().get_untracked()));
    let mat_initialized: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let world_col: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let world_mat: Rc<RefCell<World3D>> = studio_world;
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let current_tab: usize = signals.get_active_tab().get();
            if current_tab == 1 {
                state_tab.ensure_blender_stress_lab_ready();
                Context::notify_frame_needed();
            }
        });
        let _: Effect = Effect::new(move || {
            let next_preset: usize = signals.get_preset_idx().get();
            if prev_preset.replace(next_preset) != next_preset {
                state_preset.switch_blender_preset(next_preset);
                Context::notify_frame_needed();
            }
        });
        let _: Effect = Effect::new(move || {
            let idx: usize = signals.get_debug_view_idx().get();
            let mode: EuvViewport3DDebugView = EuvViewport3DDebugView::from_index(idx);
            let _: bool = signals.get_debug_view().set_if_changed(mode);
            Context::notify_frame_needed();
        });
        let _: Effect = Effect::new(move || {
            let next_mode: usize = signals.get_vram_budget_idx().get();
            if prev_vram.replace(next_mode) != next_mode {
                state_vram.set_blender_vram_budget_mode(next_mode);
                Context::notify_frame_needed();
            }
        });
        let _: Effect = Effect::new(move || {
            let hero_vis: bool = signals.get_col_hero_visible().get();
            let props_vis: bool = signals.get_col_props_visible().get();
            if let Ok(mut guard) = world_col.try_borrow_mut() {
                let _: bool = guard.set_collection_visible(BLENDER_COL_HERO, hero_vis);
                let _: bool = guard.set_collection_visible(BLENDER_COL_PROPS, props_vis);
            }
            Context::notify_frame_needed();
        });
        Effect::new(move || {
            let tint_idx: usize =
                signals.get_mat_tint_idx().get() % BLENDER_BASE_COLOR_SWATCHES.len();
            let base_c: [f32; 4] = BLENDER_BASE_COLOR_SWATCHES[tint_idx].0;
            let metallic: f32 = signals.get_mat_metallic().get();
            let roughness: f32 = signals.get_mat_roughness().get();
            let clearcoat: f32 = signals.get_mat_clearcoat().get();
            let emissive: f32 = signals.get_mat_emissive().get();
            if !mat_initialized.replace(true) {
                return;
            }
            apply_studio_material_sliders(
                &world_mat,
                (base_c, metallic, roughness, clearcoat, emissive),
            );
            Context::notify_frame_needed();
        })
    });
    scope
}

/// Mounts the `/blender` Single-Object Modeling Studio & Streaming Stress Lab page with zero boot cost and responsive desktop/mobile layout.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `/blender` showcase page handle.
pub(crate) fn mount_blender_studio_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let handles: BlenderViewportHandles = state.get_blender_handles().clone();
    let signals: BlenderStudioSignals = state.blender_group();
    let (init_metrics, sdna_summary): (BlenderObjectMetrics, String) = {
        if let Ok(slot) = state.get_blender_runtime_cell().try_borrow()
            && let Some(rt) = slot.as_ref()
        {
            (
                rt.current_object_metrics(),
                rt.get_blend_sdna_summary().clone(),
            )
        } else {
            (
                BlenderObjectMetrics::default(),
                BLENDER_DEFAULT_STATUS.to_string(),
            )
        }
    };
    let obj_metrics_sig: Signal<BlenderObjectMetrics> = Signal::new(init_metrics);
    state
        .get_blender_obj_metrics_sig()
        .set(Some(obj_metrics_sig));
    if let Ok(mut slot) = state.get_blender_runtime_cell().try_borrow_mut()
        && let Some(rt) = slot.as_mut()
    {
        rt.attach_object_metrics_signal(obj_metrics_sig);
    }
    let mut init_anim: EuvViewport3DAnimState = signals.get_anim_state().get_untracked();
    let _: &mut EuvViewport3DAnimState = init_anim.set_playing(true);
    let _: bool = signals.get_anim_state().set(init_anim);
    apply_studio_camera_preset(
        signals.get_camera(),
        signals.get_active_camera(),
        handles.get_studio_world(),
        BlenderStudioCameraPreset::HeroThreeQuarter,
    );
    let tab_labels: Vec<String> = vec![
        BLENDER_TAB_STUDIO.to_string(),
        BLENDER_TAB_STRESS.to_string(),
    ];
    let on_tab_key: Viewport3DKeyCallback =
        Rc::new(move |code: KeyCode, _: Modifiers| match code {
            KeyCode::Character('1') => {
                let _: bool = signals.get_active_tab().set_if_changed(0);
            }
            KeyCode::Character('2') => {
                let _: bool = signals.get_active_tab().set_if_changed(1);
            }
            _ => {}
        });
    let studio_tab: NodeId = mount_blender_studio_tab(
        state,
        signals,
        obj_metrics_sig,
        &handles,
        on_tab_key.clone(),
        sdna_summary,
        tokens,
    );
    let stress_tab: NodeId = mount_blender_stress_tab(state, signals, &handles, on_tab_key, tokens);
    let sync_scope: Scope =
        create_blender_sync_scope(state, signals, Rc::clone(handles.get_studio_world()));
    let focus_state: ShowcaseState = state.clone();
    let focus_ctx: Context = Context::current();
    let (focus_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let active_tab: usize = signals.get_active_tab().get();
            let fullscreen_open: bool = if active_tab == 0 {
                signals.get_fullscreen_open().get()
            } else {
                signals.get_stress_fullscreen_open().get()
            };
            let _: bool = fullscreen_open;
            let label: &'static str = if active_tab == 0 {
                BLENDER_VP_STUDIO_TITLE
            } else {
                BLENDER_VP_STRESS_TITLE
            };
            Context::with(focus_ctx.clone(), || {
                if focus_state.record_visible_game_viewport(ROUTE_BLENDER, label) {
                    let _: bool = focus_state.focus_primary_game_viewport(ROUTE_BLENDER);
                }
                if let Some(viewport) = focus_state.primary_game_viewport(ROUTE_BLENDER) {
                    bind_node_input_focus_handler(&focus_state, viewport, false);
                }
            });
        })
    });
    let pump_style: Style = style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(Some(0.0), None, None, Some(0.0)))
        Width::Size(Length::Number(1.0))
        Height::Size(Length::Number(1.0))
        Interact::PointerEvents(PointerEvents::None)
    };
    let pump_node: NodeId = state.get_blender_host().mount_viewport(pump_style);
    let page: NodeId = view! {
        EuvPage {
            title: BLENDER_PAGE_TITLE.to_string()
            subtitle: BLENDER_PAGE_SUBTITLE.to_string()
            tokens: tokens
            { pump_node }
            EuvTabs {
                labels: tab_labels
                active: signals.get_active_tab()
                tokens: tokens
            }
            { studio_tab }
            { stress_tab }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(page, sync_scope);
            tree.attach_scope(page, focus_scope);
        },
        (),
    );
    page
}
